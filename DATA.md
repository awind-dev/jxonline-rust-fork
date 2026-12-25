# DATA.md — Danh sách dữ liệu Client & Server (`jxonline-rust`)

Tài liệu liệt kê toàn bộ nhóm dữ liệu cần thiết cho `client` và `gameserver`, nguồn gốc (`SHXT 2006` / `Server 6.0` / `Tự tạo`), và các nhóm dư thừa có thể dọn.

## Đồng bộ nền nhiệm vụ Đường Môn (#255)

`scripts/tangmen_data_manifest.json` liệt kê 78 script và 18 map: Giang Tân (20),
Thanh Thành Sơn/Bạch Vân Động/Hưởng Thủy Động (21/22/24), Đường Môn và các phòng
(25–36), phòng Thiên Nhẫn liên quan (49), chiến đấu Tế Tổ Sảnh (229).
Map 229 được tham chiếu trực tiếp bằng `NewWorld` trong tmnpc08, có trong MapList
client SHXT; không mở các map khác theo dữ liệu đời sau.

```sh
python3 scripts/sync_tangmen.py CLIENT_SHXT SERVER_60 --output data --check --report /tmp/tangmen-sources.json
python3 scripts/sync_tangmen.py CLIENT_SHXT SERVER_60 --output data --report /tmp/tangmen-sources.json
python3 -m unittest discover -s scripts -p test_sync_quest_data.py
python3 -m unittest discover -s scripts -p test_sync_tangmen.py
cargo test -p gameserver tangmen_manifest_maps_producers_and_two_way_traps
```

Đầu vào là cây **đã giải nén** bằng pak-export, có các đường dẫn `maps/`, `script/`.
Đích cần runtime cơ bản với `server/settings/maplist.ini`, `server/maps/worldset.ini`
và các thư viện Lua dùng chung. ID/thư mục map phải khớp manifest trước khi ghi.
Phần giao dịch file/kiểm tra nguồn dùng module `scripts/sync_quest_data.py`;
wrapper Đường Môn và Thiếu Lâm (`sync_shaolin.py`, manifest từ PR #349) chỉ chọn
manifest, cùng gọi module này để các bản sửa encoding/kiểm tra không bị lặp.

Ưu tiên `.wor`, geometry và script từ client SHXT. Client thiếu các script NPC,
chiến đấu, obj/trap trong manifest nên chỉ những file thiếu mới lấy từ server 6.0;
vùng `_Region_S.dat` cũng chỉ lấy server khi client thiếu. Thiếu vùng server thì
báo lỗi và yêu cầu giải nén `maps.pak`; chỉ map có ID trong `client_only_maps`
của manifest mới được dùng geometry client mà không có NPC/trap. Manifest Đường
Môn không có ngoại lệ này. Phải thông báo người dùng
tên file trước khi dựa vào nguồn server theo AGENTS.md. JSON báo cáo ghi từng tên,
nguồn được chọn và SHA-256; `giữ nguyên đích` không được xem là chứng minh bản gốc.

Manifest có đủ sáu producer Bạch Vân Động/Hưởng Thủy Động; các tmenemy07, tmnpc11,
tmnpc13/14, ba tầng Trúc Tơ Động và `trnpc08.lua` của Thiên Nhẫn. Script dùng chung
với Thiên Nhẫn/Võ Đang, `skills_table.lua` và các bản dịch/bản vá hiện có không bị
ghi đè. Các Include ngoài manifest cần có sẵn trong runtime chuẩn bị trước;
công cụ kiểm tra Include tĩnh cả trong hàm/cùng dòng với lệnh khác, bỏ qua chuỗi
và chú thích, hỗ trợ literal có/không có ngoặc và chuỗi dài Lua. Đường dẫn động
hoặc dạng đối số chưa hỗ trợ bị từ chối trước khi ghi; dependency tĩnh bị thiếu
cũng bị từ chối. Công cụ chỉ tìm nguồn server khi thật sự cần, không chép cả
thư mục sự kiện/skill đời sau để lấp dependency. Chưa chứng minh closure đệ quy
của mọi Include hoặc đầy đủ callback bằng một lần kiểm kê tĩnh.

Riêng `script/西南北区/唐门/祭祖厅/npc/tmnpc08/tmnpc08.lua` và
`script/中原北区/天忍教/天忍教室内3/npc/trnpc08/trnpc08.lua` phải dùng bản đã sửa
trong repo dữ liệu. Bản server 6.0 còn Include `script/task/150skilltask/g_task.lua`
đời sau; không bổ sung thư viện skill 150 để làm kiểm kê đạt. Chuẩn bị hai bản
đã sửa tại đích trước khi chạy công cụ; công cụ giữ nguyên file đích.

Công cụ kiểm tra WorldSet theo section và ID không trùng; `.wor` ở cạnh thư mục
vùng; header/bounds của container Region_C/Region_S; encoding UTF-8/BOM/GBK/TCVN3
(dùng `convert_data_utf8.py`), `.wor` có BOM; đường
dẫn hoa/thường. Kiểm tra xong toàn bộ mới ghi, rollback file mới khi lỗi có thể
bắt được, giữ quyền WorldSet và phát hiện thay đổi đồng thời. Không chạy cùng lúc
với người sửa runtime; dừng tiến trình đột ngột không phải giao dịch nguyên tử
cho toàn bộ cây. `--check` không sửa runtime, báo cáo phải nằm ngoài cây dữ liệu.

Kiểm chứng runtime ban đầu: 7.727 file, không có file cần bổ sung. Test Rust nạp
18 map, kiểm tra NPC/obj producer tại map 22/24 và trnpc08 tại 49, cùng trap được
đặt thật theo 13 cặp lối đi hai chiều (21↔22/24, 25↔26/29–36, 26↔27, 27↔28).
Đây là kiểm tra dữ liệu/loader và kết nối trap, không phải thử đi toàn chuỗi trong
client hoặc chứng minh mọi producer/callback đã chạy. Nội dung task 51/123/124,
lọc menu/hook và phần thưởng thuộc các issue triển khai; không chuyển logic Lua
sang Rust hoặc thay dữ liệu phái khác trong PR nền.

## Hồi quy nhập môn Ngũ Độc và phòng môn phái (#394)

Test `sect_entry_advances_uworld1000_to_260_and_unlocks_long_wu_next_step` chạy
NPC Ngũ Độc và Long Ngũ hiện tại qua Lua VM. Khi có data/server, thiếu script
bắt buộc phải lỗi; chỉ bỏ qua bằng `no_server_data` khi không có cây dữ liệu.
Bước người đã nhập phái chạy tiếp bằng callback do `main` trả về, kiểm tra
task 1000 đi 240→250→260; không đổi luật nhập môn hoặc dựng helper thay Lua.

`scripts/sect_room_manifest.json` ghi tám phòng 63/64/88/89/107/108/156/157.
`scripts/sync_sect_rooms.py` dùng hạ tầng kiểm tra/rollback của `sync_quest_data.py`
để bổ sung map, đăng ký WorldSet không trùng và sửa đúng hai ô tên trong cả
`client/settings/item/questkey.txt` và `server/settings/item/questkey.txt`:
loại 4, mã 429 là `"Vũ”`, mã 432 là `"Tư”`. Các cột khác, BOM và CRLF giữ nguyên;
tên hiện tại khác cả bản lỗi đã đối chiếu lẫn bản đã sửa thì báo lỗi thay vì
ghi đè tùy ý. Có thể chạy trên checkout đầy đủ của `jxonline-data` hoặc runtime.
Bảng phải có header UTF-8 chín cột đã đối chiếu; hai dòng đích phải đủ số cột.
Header sai hoặc dòng bị cắt cũng dừng trước khi ghi bất kỳ phòng/vật phẩm nào.

```sh
python3 scripts/sync_sect_rooms.py CLIENT_SHXT SERVER_60 --output DATA_ROOT --check --report /tmp/sect-rooms.json
python3 scripts/sync_sect_rooms.py CLIENT_SHXT SERVER_60 --output DATA_ROOT --report /tmp/sect-rooms.json
python3 -m unittest discover -s scripts -p test_sync_sect_rooms.py
cargo test -p gameserver sect_entry_advances_uworld1000_to_260_and_unlocks_long_wu_next_step
cargo test -p gameserver sect_room_tests
```

Nguồn được tìm trong client SHXT trước. Đã có nguồn cho bốn phòng:
`中原北区/少林派/弟子房1`, `弟子房2` và
`西南南区/翠烟门/弟子房1`, `弟子房2` (đường dẫn dưới `maps/`).
`.wor` và 25 Region_C lấy từ snapshot cây client đã giải nén; 23 Region_S lấy
từ snapshot cây server 6.0 đã giải nén vì client không có vùng NPC/trap server.
Đây là các file đã đối chiếu định dạng và chạy loader, không phải xác nhận lại
archive gốc. Công cụ ghi nguồn được chọn và SHA-256 theo từng file trong report;
các file đích đã có, gồm `.wor` client, được giữ nguyên. Không dùng sparse checkout
che khuất file đã theo dõi ở đích khi chạy công cụ, vì file vắng trên đĩa sẽ
được coi là thiếu nguồn/đích như đối với cây dữ liệu thường.

**Còn thiếu nguồn 63/64/88/89:** `两湖区/天王帮/帮众家1`, `帮众家2`,
`中原南区/武当派/雅室1`, `雅室2`. Mặc định công cụ yêu cầu đủ tám phòng và từ chối
ghi nếu thiếu. Chỉ khi chủ động chọn tập đã có nguồn mới chạy từng phần:

```sh
python3 scripts/sync_sect_rooms.py CLIENT_SHXT SERVER_60 --output DATA_ROOT --maps 107 108 156 157 --report /tmp/sect-rooms-known.json
```

Report luôn ghi cả `maps` đã chọn và `unselected_maps`; đồng bộ bốn phòng không
có nghĩa đã hoàn tất cả tám. Hai lần áp dụng tập bốn phòng trên nhánh dữ liệu
cho thấy lần hai không cần ghi thêm; WorldSet tăng 497→501, giữ các map cũ.
Test dữ liệu thật nạp bốn phòng cùng map cha 103/154, kiểm tra hash trap được
đặt thực và chạy Lua `main` vào/ra đúng map; ItemCatalog đọc đúng hai tên mới.
Test đặt người chơi tại ô trap và kiểm tra tọa độ đích nằm trong vùng đã nạp.
Chưa thử di chuyển qua trap trong client, chưa có nguồn bốn phòng còn lại và
chưa coi issue #394 hoàn tất.

## Nền nhiệm vụ Cái Bang (#242)

`scripts/gaibang_data_manifest.json` liệt kê **62 script bắt buộc**, gồm tiếp dẫn,
NPC/trap/obj Cái Bang và năm tầng địa đạo, ba NPC Dương Châu, lính Kim Thục Cương
Sơn, Ngự Hoa Viên/địa đạo, sát thủ Long Cung Động và đủ mười sát thủ cùng Giới Vô
Tà ở Trường Giang Nguyên Đầu. Công cụ chỉ đồng bộ ba map **177/178/180** theo
manifest, không đăng ký lại map 9 của #112, không mở map 10 và không thay `add_gb`.

Nguồn ưu tiên: cây client SHXT 2006 đã giải nén, sau đó cây server 6.0 đã giải
nén khi client thiếu. Snapshot client được kiểm kê không có cả 62 script này;
61 file server đã được đọc để kiểm tra encoding/Include tĩnh, không chỉ liệt kê
tên. Tất cả đường dẫn chính xác nằm trong manifest; JSON kiểm kê ghi đường dẫn,
nguồn được chọn, SHA-256 của bytes gốc và mức kiểm tra. Việc giữ file đích không
chứng minh file ấy còn nguyên bản; kiểm kê không đồng nghĩa đã chạy callback.

**Nguồn còn thiếu:** `script/江南区/临安/御花园/npc/路人_曹公公.lua`.
File cùng tên ở `script/江南区/临安/御花园山洞/npc/路人_曹公公.lua` có tồn tại,
nhưng không phải bằng chứng cho script ở Ngự Hoa Viên: không sao chép thay thế,
đổi đường dẫn NPC hoặc tạo stub. Tìm nguồn client SHXT trước, sau đó server hợp
lệ; khi chưa có, công cụ trả mã lỗi và issue phải giữ mở.

Snapshot `script/中原南区/丐帮/丐帮/npc/路人_何人我.lua` còn Include
`script/task/lv120skill/head.lua` và `script/misc/daiyitoushi/toushi_function.lua`.
Các đường dẫn này và `150skilltask`/`global/pgaming` bị chặn trước khi ghi, kể cả
khi thư viện đã có ở đích. Phần sửa lựa chọn/hook nhiệm vụ SHXT thuộc task con;
PR nền không tự xóa luật Lua để khiến kiểm kê đạt, không chép thư viện đời sau.
Các Include ngoài manifest khác chỉ kiểm tra sự hiện diện ở runtime, không
được đồng bộ cả thư mục; closure đệ quy và callback vẫn chưa được chứng minh.
Đường dẫn Include được chuẩn hóa cả thành phần `./` trước khi đối chiếu bộ lọc;
đường dẫn rỗng, lùi thư mục hoặc escape chưa hỗ trợ bị từ chối. `.wor` phải có
đúng một `rect` hợp lệ trong section `MAIN`, không lấy `rect` của section khác.

```sh
# Hai cây nguồn phải được giải nén, giữ đường dẫn maps/ và script/.
python3 scripts/sync_gaibang.py CLIENT_SHXT SERVER_60 --output data --inventory --report /tmp/gaibang-inventory.json
python3 scripts/sync_gaibang.py CLIENT_SHXT SERVER_60 --output data --check --report /tmp/gaibang-check.json
# Chỉ thực hiện sau khi đã giải quyết mọi nguồn thiếu/Include bị chặn:
python3 scripts/sync_gaibang.py CLIENT_SHXT SERVER_60 --output data --report /tmp/gaibang-sync.json
python3 -m unittest discover -s scripts -p 'test_sync_*.py'
cargo test -p gameserver gaibang_maps_load_server_producers_and_garden_round_trip
```

`--inventory` chỉ đọc script và ghi báo cáo ngoài cây nguồn/đích; có blocker thì
trả 1. Nó không kiểm tra map và không phải một cách bỏ qua điều kiện đồng bộ.
Đích đồng bộ cần có `server/settings/maplist.ini`, `server/maps/worldset.ini`
và thư viện Lua cơ bản. Phần đồng bộ dùng `scripts/sync_quest_data.py` dùng chung
với nền Đường Môn/Thiếu Lâm, không phụ thuộc vào branch PR khác. Nó giữ file đã
dịch/vá, xử lý hoa/thường, UTF-8/BOM/GBK/TCVN3 qua `convert_data_utf8.py`, kiểm tra
`.wor` nằm cạnh thư mục vùng, bounds Region_S/Region_C, WorldSet Count/index và
đăng ký không trùng. Thiếu vùng server thì báo lỗi, không dùng geometry client
để coi như đã có NPC/trap. Kiểm tra xong mới ghi; lỗi có thể bắt được rollback
file mới. Không chạy đồng thời với người sửa runtime; không cam kết giao dịch
nguyên tử khi tiến trình bị dừng đột ngột.

Nếu cần giải nén map bằng công cụ hiện có (vùng NPC/trap không có ở client):

```sh
JX_OUT_ROOT="$PWD/data" JX_GAME_ROOT=CLIENT_SHXT JX_SERVER_ROOT=SERVER_60 \
  cargo run -p pak-export -- map 177 178 180
```

Lệnh pak-export riêng này ghi trực tiếp runtime, không được bao trong giao dịch
của sync_gaibang; chỉ chạy khi đã xác nhận nguồn cần giải nén và sao lưu bản vá.
Trước khi đọc/dùng nguồn server phải thông báo tên file theo AGENTS.md.

Kiểm chứng snapshot: map 177/178/180 đã đăng ký, có lần lượt 48/81/202 file vùng
server. Test loader kiểm tra vùng thật, trap, NPC Cao Công Công/Hoàng Cung Vệ Sĩ
ở 178, sát thủ ở 180 và tọa độ nằm trong vùng đã nạp; cặp trap 177↔178 được đặt
thật và trỏ đúng map. Chưa kiểm chứng toàn bộ đường ra/vào 180, callback của
script còn thiếu hoặc đi thử trong client, nên không coi chuỗi đã chơi được.

Fixture độc lập kiểm tra đồng bộ đủ manifest hai lần không đổi thêm, bảo toàn
`skills_table.lua`/phái khác/map 9 và từ chối nguồn thiếu/Include hậu SHXT trước
khi ghi. Hai lần chạy đồng bộ trên snapshot thực đều bị chặn đúng; đối chiếu
SHA-256 của 742 file trong phạm vi nguồn/đích cho thấy không đổi. Đây không phải
bằng chứng đã đồng bộ thành công trên runtime thiếu nguồn.

## Giới hạn kỹ năng sáu phái theo SHXT (#321)

Sau khi đồng bộ dữ liệu, chạy trước khi khởi động GameServer:

```bash
python3 scripts/sync_six_sects_shxt.py data/server
python3 scripts/sync_six_sects_shxt.py data/server --check
```

Công cụ chỉ sửa `script/global/skills_table.lua`: bỏ skill 120/150 trong
`add_sl`, `add_tw`, `add_tm`, `add_wu`, `add_gb`, `add_kl` và hàng cấp 9x tương
ứng trong `tbAllSkill` (bảng này được `HoTroSkill` dùng để cấp skill). Skill
630 của Côn Lôn vẫn được giữ. Client SHXT gốc không có `tbAllSkill` và đã sạch,
nên chạy trên bản đó không đổi file. Bản mở rộng server có bảng này nên cần vá
riêng, không thay toàn bộ file bằng bản client.

Công cụ kiểm tra đủ sáu phái trước khi ghi, từ chối dạng Lua hoặc danh sách
skill chưa nhận diện; giữ BOM, xuống dòng và quyền file. Chạy lại không đổi
thêm. Không sửa nhân vật đã lưu hay dữ liệu bốn phái ngoài phạm vi. Dữ liệu
runtime không nằm trong PR code: mỗi máy cần chạy hai lệnh trên sau khi cập nhật.

## Quy ước chung

- **Đường dẫn trên đĩa luôn viết chữ thường** (`spr/`, `sound/`, `music/`, `ui/`, `font/`, `settings/npcres/`, `script/global/`, `trap/`), dù file `.ini`/`.txt`/`.lua` gốc có thể ghi lẫn hoa/thường.
  - Client (`bins/client/src/files.rs`): chuẩn hóa lookup qua `.to_lowercase()`, chỉ quét `ALLOWED_DIRS = ["spr", "ui", "settings", "script", "font", "music", "sound"]`.
  - Server (`crates/jx-data/src/vfs.rs`): tìm file không phân biệt hoa/thường (`eq_ignore_ascii_case`).
  - Tool export (`bins/pak-export/src/main.rs`): `write_side` tự động `.to_ascii_lowercase()` toàn bộ đường dẫn xuất ra đĩa.
- **Ưu tiên nguồn dữ liệu (theo `AGENTS.md`):**
  - **`SHXT 2006`**: unpack từ `~/SHXT 2006/data/*.pak` (ưu tiên `update01.pak` → `update.pak` → các pak gốc).
  - **`Server 6.0`**: chỉ dùng khi client SHXT 2006 không có, lấy từ `~/jxser_6_bachkim/server1/`.
  - **`Tự tạo/Repo`**: file dịch/cấu hình do repo tự duy trì.

---

## 1. Dữ liệu Client (`data/client/`)

| Đường dẫn | Vai trò | Nguồn | Ghi chú |
|---|---|---|---|
| `settings/MapList.ini`, `NativePlaceList.ini` | Danh sách map, thôn tân thủ | `SHXT 2006` | |
| `settings/Skills.txt`, `Missles.txt`, `NpcS.txt` | Bảng kỹ năng, đường đạn, quái/NPC (SHXT ≤ 9x) | `SHXT 2006` | `Skills.txt` 715 dòng, `Missles.txt` 272 dòng |
| `settings/GameSetting.ini` (`536x`) | Chữ lưu phái `[SkillAttrib]` và vũ khí `[WeaponLimit]` của bảng gợi ý kỹ năng | `SHXT 2006` | Lấy từ `update01.pak`, đổi TCVN3 sang UTF-8. Chú thích gốc là GBK |
| `settings/SoundList.txt`, `music/MusicSet.txt` | Bảng mapping âm thanh & nhạc nền | `SHXT 2006` | |
| `settings/buysell.txt`, `goods.txt` | Bảng cửa hàng NPC & Kỳ Trân Các | `SHXT 2006` | |
| `settings/item/*.txt` | Trang bị (`meleeweapon`, `rangeweapon`, `armor`, `helm`, `boot`, `belt`, `cuff`, `ring`, `amulet`, `pendant`, `horse`), `potion`, `questkey`, `TownPortal`, `magicscript`, `goldequip`, `*Res.txt` | `SHXT 2006`; riêng dòng Phiên Vũ trong `horse.txt` lấy từ Server 6.0 | Client SHXT thiếu dòng `detail=10, particular=7, level=10`; đồng bộ vào repo dữ liệu `huynq55-v3/jxonline-data` |
| `settings/item/GoldEquipRes.txt` | Bộ phận ngoại hình của đồ Hoàng Kim (`9mch`) | `Client VLOFFLINE` | Chủ dự án chọn bản VLOFFLINE. Bản SHXT 2006 mới nhất (`update01.pak`, 204 dòng) cho ngoại hình khác ở 12 mũ và áo. Bản 6.0 khác ở vài dòng. Thiếu file thì dùng bộ phận theo loại và cấp |
| `Ui/ui3/{UiShop,UiTradeConfirmWnd,UiItem,UiStatus}.ini` | Bố cục cửa hàng, hộp mua, hành trang và nhân vật (`tozz`) | `Client VLOFFLINE` | Chủ dự án chọn giao diện VLOFFLINE. `UiItem.ini` và `UiStatus.ini` chỉ dùng trong test |
| `Spr/Ui3/vltk_vi/{npcshop,confirm}_*.spr` | Hình cửa hàng và hộp mua (`tozz`) | `SHXT 2006` | Lấy từ pak của client, giống hình trong VLOFFLINE. Đặt ở `vltk_vi` vì thư mục gốc có hình khác cùng tên |
| `Ui/ui3/UiTrade.ini` | Bố cục cửa sổ giao dịch (`yaia`) | `Client VLOFFLINE` | Chủ dự án chọn giao diện VLOFFLINE. Chỉ dùng trong test |
| `Spr/Ui3/vltk_vi/trade_*.spr` | Hình cửa sổ giao dịch (`yaia`) | `SHXT 2006` | Lấy từ pak của client, giống hình trong VLOFFLINE |
| `Ui/ui3/{UiSuperShop,UiShopPing}.ini`, `Spr/Ui3/vltk_vi/{ktc,cart}_*.spr` | Cửa sổ Kỳ Trân Các và hộp mua (`yfwc`) | `Client VLOFFLINE` | Client SHXT 2006 không có cửa sổ này. File ini chỉ dùng trong test |
| `Spr/item/{obj_item_heart,obj_item_mantle}.spr`, `Spr/item/magic/icon_item_baozhu.spr`, `Spr/item/medecine/baijuwan.spr`, `Spr/item/questkey/obj_item_lection.spr` | Hình 33 món hàng của Kỳ Trân Các (`yfwc`) | `SHXT 2006` | Lấy từ pak của client |
| `Ui/ui3/UiEnchase.ini`, `Ui/ui3/分页{合成,提取,打造,镶嵌,图谱}.ini`, `Spr/Ui3/铸造装备/*.spr` | Cửa sổ khảm nạm: vị trí, hướng dẫn, thông báo, hình (`9hqy`) | `Client VLOFFLINE` | Client SHXT 2006 không có cửa sổ này |
| `Spr/item/script/item_*.spr` (7 file) | Hình Huyền Tinh và khoáng thạch (`9hqy`) | `Client VLOFFLINE` | Client SHXT 2006 không có |
| `Spr/item/medecine/fuyuanlu_*.spr`, `Spr/item/christmas/perfect.spr` | Hình Phúc Duyên Lộ và Thần bí khoáng thạch (`9hqy`) | `SHXT 2006` | Lấy từ pak của client |
| `settings/npc/player/BaseValue.ini` | Chỉ số cơ bản nhân vật | `SHXT 2006` | |
| `settings/npcres/*` | Mapping sprite NPC/nhân vật (`人物类型.txt`, `状态图形对照表.txt`, `普通npc资源*.txt`, `主角动作*.txt`, ...) | `SHXT 2006` | Đã gộp `NpcRes/` → `npcres/` |
| `settings/obj/ObjData.txt` | Vật thể trên map | `SHXT 2006` | |
| `settings/武器物理攻击对照表.txt` | Bảng sát thương vật lý vũ khí | `SHXT 2006` | |
| `settings/vi_dict.tsv` | Từ điển Việt hóa duy nhất (`skill`, `skill_desc`, `npc`, `item`, `map`) | `Tự tạo/Repo` | Đã gộp `skill_names_vi.txt` vào `vi_dict.tsv` (PR #124) |
| `ui/五行.ini`, `ui/杂烩.ini`, `ui/ui3/*.ini` | Bố cục UI gốc (`npc买卖界面.ini`, `买卖确认.ini`, `UiPubLicSetting.ini`, `UiOptions.ini`, ...) | `SHXT 2006` | Đã đổi `Ui/` → `ui/` |
| `font/` | 5 file bitmap font (`gbk_fs12/14/16.fnt`, `vt_readable17/18.fnt`) + `NotoSansSC-Regular.otf` | `SHXT 2006` + `Tự tạo/Repo` | Đã gộp `Font/` + `fonts/` → `font/` khớp `ALLOWED_DIRS` & `UiPubLicSetting.ini` |
| `cursors/*.cur` | 8 con trỏ (`normal`, `attack`, `talk`, `pickup`, `use`, `buy`, `sell`, `repair`) | `SHXT 2006` | `repair.cur` unpack từ `update01.pak` |
| `spr/` (~1.2 GB) | Toàn bộ sprite: `npcres/` (~941M), `skill/` (~142M), `ui3/` (~30M), `obj/` (~22M), `item/` (~3.2M), `ui/` (~1.6M) | `SHXT 2006` | Đã gộp `Spr/` + `spr/Ui/` → `spr/` |
| `游戏资源/` (~284 MB) | Tile/animation bản đồ | `SHXT 2006` | |
| `maps/` (~433 MB) | Bản đồ client (`*.wor`, `*_Region_C.dat`) | `SHXT 2006` | |
| `music/` (~45 MB), `sound/` (~24 MB) | Nhạc nền MP3 & hiệu ứng WAV | `SHXT 2006` | Đã gộp `Music/` → `music/`, `Sound/` → `sound/` |
| `script/npclevelscript/*.lua` | Công thức chỉ số quái 4 tham số (49 file) | `SHXT 2006` | Đồng bộ với server |
| `script/skill/*.lua` | Công thức kỹ năng phía client | `SHXT 2006` | |
| `skill_binds/` | Dữ liệu runtime người chơi | *(runtime)* | **Không commit** (đã trong `.gitignore`) |

---

## 2. Dữ liệu Server (`data/server/`)

| Đường dẫn | Vai trò | Nguồn | Ghi chú |
|---|---|---|---|
| `settings/MapList.ini`, `RevivePos.ini` | Danh sách map & điểm hồi sinh | `SHXT 2006` | |
| `settings/Skills.txt`, `Missles.txt`, `NpcS.txt` | Bảng kỹ năng, đường đạn, quái/NPC | `SHXT 2006` | Đồng bộ với client |
| `settings/TimerTask.txt`, `task/missions.txt` | Lịch timer & mission | `SHXT 2006` / `Server 6.0` | |
| `settings/Station*.txt`, `WayPoint*.txt`, `Wharf*.txt` | Xa phu, điểm truyền tống, thuyền phu | `SHXT 2006` / `Server 6.0` | |
| `settings/buysell.txt`, `goods.txt` | Dữ liệu shop NPC & KTC | `SHXT 2006` | |
| `settings/droprate/*.ini`, `settings/item/npcdroprate.ini`, `armydroprate.ini` | Tỉ lệ rơi đồ/tiền | `SHXT 2006` / `Server 6.0` | |
| `settings/faction/门派设定.ini` | Thiết lập 10 môn phái | `SHXT 2006` | |
| `settings/item/*.txt`, `AbradeRate.ini`, `004/goldequip.txt`, `004/magicattrib_ge.txt`, `004/magicattriblevel.txt` (đồ tím; client SHXT 2006 không có, chép từ `settings/item/004/` của server 6.0) | Bảng item, thuộc tính ma pháp, HKMP, độ bền | `SHXT 2006` / `Server 6.0` | |
| `settings/item/compoundscript.txt`, `itemvaluescript.txt`, `foundryresdemand.ini`, `004/magicattriblevel_index.txt`, `004/itemvalue/*.txt` | Khảm nạm: script của từng thao tác, script giá trị, nguyên liệu của từng ô, bảng giá trị | `Server 6.0` | Client SHXT 2006 không có |
| `script/item/compound/*.lua`, `script/item/itemvalue/*.lua`, `script/item/{prop_ore,primitive_ore,xuanjing_kuangshi}.lua` | Luật khảm nạm, giá trị vật phẩm, mô tả Huyền Tinh và khoáng thạch | `Server 6.0` | Client SHXT 2006 không có |
| `settings/npc/NpcGoldTemplate.txt`, `PKRate.ini`, `player/*` | Quái Hoàng Kim, tỉ lệ PK, `BaseValue.ini`, `NewPlayerBaseAttribute.ini`, `PKPunish.txt`, `level_add.txt`, `level_exp.txt`, `level_lead_exp.txt` | `SHXT 2006` / `Server 6.0` | |
| `settings/npcres/人物类型.txt` | Loại hình nhân vật | `SHXT 2006` | |
| `settings/obj/MoneyObj.txt`, `ObjData.txt` | Vật thể tiền & obj trên map | `SHXT 2006` | |
| `settings/Weather/Weather.ini`, `tong/TongSet.ini`, `武器物理攻击对照表.txt` | Thời tiết, bang hội, bảng vũ khí | `SHXT 2006` / `Server 6.0` | |
| `maps/` (~309 MB) | `WorldSet.ini`, `*.wor`, `*_Region_S.dat` | `SHXT 2006` / `Server 6.0` | |
| `script/npclevelscript/*.lua` (~696 KB) | Công thức chỉ số quái 4 tham số (49 file) | `SHXT 2006` | Đồng bộ với client |
| `script/skill/*.lua` (~1.3 MB) | Công thức kỹ năng server (≤ 9x) | `SHXT 2006` | |
| `script/global/` (~700 KB) | Script dùng chung (thợ rèn, tạp hóa, rương, tiếp dẫn 10 phái, ...) | `Server 6.0` / `SHXT 2006` | Đã gộp `Global/` → `global/` |
| `script/item/`, `script/lib/` | Vật phẩm dùng bằng Lua & thư viện helper | `Server 6.0` / `SHXT 2006` | |
| `script/missions/` (~280 KB) | Mission cốt lõi (tẩy tủy, Tống Kim...) | `Server 6.0` | |
| `script/task/newtask/` (~1.4 MB) | Chuỗi nhiệm vụ tân thủ / chính / phụ | `Server 6.0` | |
| `script/{两湖区,中原北区,中原南区,江南区,西北北区,西北南区,西南北区,西南南区}/` | Script NPC thoại, chiến đấu, `trap/`, `obj/` theo 8 khu vực bản đồ | `Server 6.0` | Không có trong client `.pak` SHXT 2006 |

Sau khi đồng bộ dữ liệu, chạy `python3 scripts/sync_tianren_shxt.py data/server`
để bỏ kỹ năng Thiên Nhẫn 120 (`715`) khỏi các đường cấp kỹ năng trong script.
Kiểm tra mà không ghi: `python3 scripts/sync_tianren_shxt.py data/server --check`.
Công cụ giữ nguyên `settings/`, dữ liệu NPC/vật phẩm có cùng mã `715`, và các phái khác.
Chi tiết đường cấp và kiểm chứng nằm trong task `u33b`.

Sau khi đồng bộ dữ liệu, chạy `python3 scripts/sync_emei_shxt.py data/server`
để bỏ `712`, `1061`, `1062`, `1114` khỏi `add_em` và bỏ `712` khỏi danh sách
hỗ trợ cấp 9 của Nga My trong `script/global/skills_table.lua` (task `vuwa`).
Dùng `--check` để kiểm tra mà không ghi. Công cụ giữ nguyên các phái khác,
BOM/CRLF, bảng `settings/` và role đã lưu; từ chối dạng dữ liệu chưa được nhận diện.

---

## 3. Nhóm script / dữ liệu dư thừa có thể cân nhắc dọn (ngoài phạm vi SHXT)

| Đường dẫn | Kích thước | Lý do có thể dọn |
|---|---|---|
| `data/server/script/vng_event/` | ~552 KB | Sự kiện riêng của VNG đời sau |
| `data/server/script/event/` | ~656 KB | Sự kiện theo mùa/lễ đời sau |
| `data/server/script/activitysys/` | ~68 KB | Hệ thống hoạt động đời sau (6.0) |
| `data/server/script/updateconfig/`, `update_feature/` | ~128 KB | Cấu hình update đời sau |
| `data/client/skill_binds/` | ~12 KB | Dữ liệu runtime cá nhân |

---

## 4. Ghi chú về `re/dump/server_6_0/` (không dùng trực tiếp khi chạy)

- Các file gốc (chưa đổi mã UTF-8) lấy từ `~/jxser_6_bachkim/server1/` để phục vụ đối chiếu/RE được giữ riêng trên nhánh `chore/dump-emei-scripts-99` (issue #99), **không** ghi đè vào `data/server/`.

---

## 5. Toàn bộ file trong `data/server/` KHÔNG có trong `~/SHXT 2006/data/*.pak`

> Kết quả quét hash `g_FileName2Id` (GBK, signed char) đối chiếu với **98.312 ID** trong toàn bộ `~/SHXT 2006/data/*.pak`.

### 5.1 Nhóm `settings/` (chỉ thiếu 36 file — hầu hết settings khác đều có trong SHXT 2006)
- **Có đủ 100% trong SHXT 2006:** `buysell.txt`, `goods.txt`, `maplist.ini`, `missles.txt`, `skills.txt`, `npcs.txt`, `revivepos.ini`, `station*.txt`, `waypoint*.txt`, `wharf*.txt`, `timertask.txt`, `faction/`, `npc/` (8/8), `npcres/` (1/1), `obj/` (2/2), `tong/` (1/1), `weather/` (1/1), `武器物理攻击对照表.txt`, và **36/36** file `settings/item/` *(lưu ý: `goldequip.txt`, `magicattrib_ge.txt`, `magicscript.txt` nằm trong thư mục con `settings/item/004/` bên trong `update.pak`/`update01.pak`)*.
- **Không có trong SHXT 2006 (36 file):**
  - `settings/vi_dict.tsv` *(tự tạo/repo)*
  - `settings/task/` (5): `killmostert.txt`, `partner_task_def.txt`, `player_task_def.txt`, `player_tmp_task_def.txt`, `world_task_def.txt`
  - `settings/droprate/` (30):
    - `boss/` (18): `baiyingyingdroprate.ini`, `bosstask_lev20..90.ini` (8 file), `damahudroprate.ini`, `hanmengdroprate.ini`, `qingxiaoshitaidroprate.ini`, `shansinandroprate.ini`, `tangburandroprate.ini`, `wangzuodroprate.ini`, `xuanjizidroprate.ini`, `xuanjuedashidroprate.ini`, `yanxiaoqiandroprate.ini`
    - `citydefence/` (5): `duizhang.ini`, `xianfeng.ini`, `xiaoxiao.ini`, `zhujiang.ini`, `zhushuai.ini`
    - `goldennpc/` (2): `boatboss_droprate.ini`, `duobaozei_droprate.ini`
    - Gốc (5): `npcdroprate_boatthief.ini`, `npcdroprate_changgemenarea.ini`, `npcdroprate_changgemenareaboss.ini`, `npcdroprate_fenglindubei.ini`, `npcdroprate_fenglindunan.ini`

### 5.2 Nhóm `maps/` (tổng hợp theo khu vực — file server `*_region_s.dat` & `worldset.ini`)
- `maps/worldset.ini` (1 file, chỉ server)
- `maps/两湖区` (5.193 thiếu / 22 có) · `maps/中原北区` (4.936 / 2.512) · `maps/中原南区` (6.451 / 1.334) · `maps/江南区` (7.888 / 5.712) · `maps/特殊用地` (517 / 618) · `maps/西北北区` (0 / 1.171) · `maps/西北南区` (1.935 / 4) · `maps/西南北区` (4.504 / 3.587) · `maps/西南南区` (3.894 / 1.473).

### 5.3 Nhóm `script/` có đủ 100% trong SHXT 2006
- `script/npclevelscript/` (49/49)
- `script/skill/` (194/194)
- `script/class/` (3/3)
- `script/gmscript.lua` (1/1)

### 5.4 Nhóm `script/` cốt lõi chỉ có ở server (cần giữ cho SHXT)
- **8 khu vực bản đồ** (script NPC thoại, chiến đấu, `trap/`, `obj/` — tổng **1.654** file không có trong pak client):
  - `东北区` (1), `两湖区` (249), `中原北区` (255), `中原南区` (341), `江南区` (218), `西北北区` (54), `西北南区` (118), `西南北区` (288), `西南南区` (124).
- `script/serverscript.lua` (1)
- `script/global/` (các file còn thiếu theo kiểm kê cũ): `equip_system.lua`, `global_tiejiang.lua`, `global_zahuodian.lua`, `head_qianzhuang.lua`, `itemset.lua`, `judgeoffline_special.lua`, `recoin_goldenequip.lua`, `systemconfig.lua`, `各派接引弟子/sect_common.lua`, `特殊用地/宋金报名点/obj/jin_box.lua`, `song_box.lua`, `紫色及黄金装备铸造.lua`, `路人_易容术士.lua`, `路人_衙门卫兵.lua`
- `script/item/` (2/11 thiếu): `battles/songjinskill.lua`, `class/virtualitem.lua`
- `script/lib/` (16/24 thiếu): `awardtemplet.lua`, `baseclass.lua`, `composeclass.lua`, `composeex.lua`, `compose_jinnang.lua`, `composelistclass.lua`, `coordinate.lua`, `droptemplet.lua`, `file.lua`, `log.lua`, `objbuffer_head.lua`, `pay.lua`, `pfunction.lua`, `progressbar.lua`, `sharedata.lua`, `timerlist.lua`
- `script/missions/` (13/29 thiếu): `basemission/lib.lua`, `boss/bigboss.lua`, `bw/{bwhead,bwmanager_chengdu,bwmanager}.lua`, `championship/obj/box.lua`, `citywar_global/{citywar_function,infocenter_head,ladder}.lua`, `freshman_match/{freshman_data,freshman_info,head,obj/box}.lua`
- `script/task/newtask/` (2): `branch/extent_prize.lua`, `master/extent_prize.lua`
- `script/task/` khác (SHXT): `killmonster/killmonster.lua`, `task_award_extend.lua`, `tollgate/*` (8 file)

### 5.5 Nhóm `script/` đời sau / VNG chỉ có ở server (ngoài phạm vi SHXT — có thể dọn)
- `script/activitysys/` (9), `script/baoruongthanbi/` (5), `script/battles/` (4), `script/bonus_onlinetime/` (2), `script/bonusvlmc/` (6), `script/dailogsys/` (3)
- `script/event/` (55 file — gồm cả `leize_upplatina/` đồ Bạch Kim, `birthday_jieri/200905/`, `jiefang_jieri/200804..201004/`, `zhongqiu*`, `springfestival08/`, `tongwar/`, ...)
- `script/misc/` (8), `script/tong/` (5), `script/traogiaithdnb/` (2), `script/update_feature/` (2), `script/updateconfig/` (2), `script/vlkh/` (2), `script/vonghoa/` (2)
- `script/task/150skilltask/` (3 — skill 150), `script/task/metempsychosis/` (1 — trùng sinh), `script/task/partner/` (12 — bạn đồng hành)
- `script/vng_event/` (42), `script/vng_feature/` (2), `script/vng_lib/` (8)

---

## 6. Cây nạp dữ liệu phía Server (`gameserver` Loading Tree)

> Quét tĩnh toàn bộ `bins/gameserver/src/*.rs` (loại trừ `#[cfg(test)]`), sau đó lần đệ quy theo các bảng `settings/*.txt|ini` (`Skills.txt`, `NpcS.txt`, `MapList.ini`, `TimerTask.txt`, `missions.txt`, `magicscript.txt`) và mọi lệnh Lua `Include` / `dofile` / `LoadScript` / `OpenTabFile` / chuỗi đường dẫn tĩnh (`\script\...`, `\settings\...`).

### 6.1 Tổng quan thống kê (BFS từ Rust roots)

- **Tổng file gốc gọi trực tiếp từ Rust:** **178** file (`depth 0`)
- **Tổng file chạm tới qua đệ quy bảng + Lua:** **591** file
  - `maps/`: **1** file gốc (`worldset.ini`) + **129** file `.wor` + **35.843** file `*_region_s.dat` (nạp động theo map đang bật)
  - `settings/`: **130** file
  - `script/`: **460** file (chưa tính script NPC/obj/trap nhúng bên trong từng `*_region_s.dat`)
- **Phân bố theo độ sâu (`depth`):** `0`: 178 · `1`: 356 · `2`: 29 · `3`: 12 · `4`: 8 · `5`: 3 · `6`: 4 · `7`: 1

### 6.2 Cây nạp cấp 0 → cấp 1 từ từng module Rust (`bins/gameserver/src/`)

```text
gameserver (bins/gameserver/src/)
├── boot.rs (kiểm tra & nạp khởi động — 55 file)
│   ├── settings/skills.txt                ──► 194 file script/skill/*.lua
│   ├── settings/missles.txt
│   ├── settings/npcs.txt                  ──► 46 file script/npclevelscript/*.lua
│   │                                      ──► 49 file settings/droprate/*.ini
│   │                                      ──► 9 file settings/item/*droprate.ini
│   ├── settings/npcres/人物类型.txt
│   ├── settings/武器物理攻击对照表.txt
│   ├── settings/item/                     ──► meleeweapon, rangeweapon, armor, helm, boot, belt,
│   │                                          amulet, ring, cuff, pendant, horse, potion, questkey,
│   │                                          townportal, magicattrib, meleeres, rangeres, armorres,
│   │                                          helmres, horseres, abraderate.ini
│   ├── settings/npc/                      ──► npcgoldtemplate.txt, pkrate.ini
│   │   └── player/                        ──► level_exp, level_add, level_lead_exp, pkpunish.txt,
│   │                                          basevalue.ini, newplayerbaseattribute.ini
│   ├── settings/tong/tongset.ini
│   ├── settings/buysell.txt, goods.txt
│   ├── settings/faction/门派设定.ini
│   ├── settings/obj/                      ──► objdata.txt, moneyobj.txt
│   ├── settings/maplist.ini               ──► 22 file settings/droprate/*.ini (NormalDropRate)
│   ├── settings/revivepos.ini
│   ├── settings/weather/weather.ini
│   ├── settings/timertask.txt             ──► 8 script hẹn giờ (xem mục 6.3)
│   ├── settings/task/missions.txt         ──► 2 script mission (xem mục 6.3)
│   ├── settings/station.txt, stationprice.txt, waypoint.txt, waypointprice.txt, wharf.txt, wharfprice.txt
│   ├── maps/worldset.ini                  ──► 167 map ID (129 .wor có trên đĩa)
│   ├── script/serverscript.lua            ──► script/gmscript.lua
│   ├── script/gmscript.lua
│   └── script/npclevelscript/npclevelscript.lua (+ 48 file cùng thư mục)
├── world.rs & region.rs (nạp bản đồ động)
│   ├── maps/worldset.ini
│   ├── settings/maplist.ini
│   └── maps/<folder>.wor                  ──► 35.843 file *_region_s.dat
│                                              └── (runtime) script NPC / obj / trap nhúng trong region
├── item.rs (vật phẩm, shop, drop rate)
│   ├── settings/item/004/goldequip.txt, 004/magicattrib_ge.txt, 004/magicattriblevel.txt
│   ├── settings/item/{compoundscript,itemvaluescript}.txt, foundryresdemand.ini, 004/itemvalue/*.txt (khảm nạm, qua lua_vm)
│   ├── settings/item/magicscript.txt      ──► 5 file script/item/*.lua hiện có trên đĩa
│   ├── settings/item/npcdroprate.ini, armydroprate.ini
│   └── (dùng chung các bảng item/*, buysell.txt, goods.txt, npcs.txt, maplist.ini, objdata.txt)
├── combat.rs
│   ├── settings/npc/npcgoldtemplate.txt, settings/npcs.txt
│   └── settings/vi_dict.tsv
├── listen.rs
│   └── settings/obj/objdata.txt, settings/revivepos.ini
└── map_spawns.rs (hardcode vị trí/script nhiệm vụ & NPC môn phái — 52+ file)
    ├── script/global/路人_武林盟传人.lua   ──► kéo theo chuỗi Include sâu nhất (depth 7, xem mục 6.3)
    ├── script/task/newtask/branch/{zhengpai,xiepai,zhongli}/enemy_*.lua
    └── script/{两湖区,中原北区,中原南区,江南区,西北北区,西北南区,西南北区,西南南区}/.../*.lua
```

### 6.3 Cây đệ quy Lua `Include` / `dofile` / `OpenTabFile` (từ các script gốc)

```text
script/global/路人_武林盟传人.lua                          [từ map_spawns.rs]
├── script/event/mid_autumn/autumn_portal.lua
├── script/event/nanfangjiefangri/event.lua
├── script/event/tongwar/head.lua
│   ├── script/dailogsys/dailogsay.lua
│   │   └── script/task/system/task_string.lua
│   │       └── script/lib/string.lua
│   ├── script/event/tongwar/headinfo.lua
│   ├── script/event/tongwar/tongwar_signup.lua
│   ├── script/lib/awardtemplet.lua
│   ├── script/task/random/treasure_head.lua
│   │   ├── script/class/ktabex.lua
│   │   │   └── script/class/ktabfile.lua
│   │   │       ├── script/class/lerror.lua
│   │   │       └── script/lib/mem.lua
│   │   ├── script/lib/gb_taskfuncs.lua
│   │   ├── script/task/system/task_debug.lua
│   │   └── script/task/system/task_string.lua (đã liệt kê)
│   └── script/tong/tong_header.lua
├── script/event/wulinling/wulinling.lua
│   └── script/event/wulinling/head.lua
├── script/global/fuyuan.lua
├── script/task/newtask/education/jiaoyutasknpc.lua
│   ├── script/task/newtask/education_setnpcpos.lua
│   │   └── script/task/newtask/newtask_head.lua
│   ├── script/task/newtask/master/master_head.lua
│   └── script/task/newtask/newtask_head.lua (đã liệt kê)
├── script/task/newtask/newtask_head.lua (đã liệt kê)
├── script/task/system/task_string.lua (đã liệt kê)
└── script/vng_event/vip_account_2011/npc/volamtruyennhan.lua   ◄── kéo VNG + activitysys + dailogsys
    ├── script/vng_event/vip_account_2011/npc/head.lua
    │   ├── script/dailogsys/g_dialog.lua
    │   │   ├── script/dailogsys/dailog.lua
    │   │   │   ├── script/activitysys/functionlib.lua
    │   │   │   │   └── script/lib/string.lua (đã liệt kê)
    │   │   │   ├── script/activitysys/ladderfunlib.lua
    │   │   │   │   ├── script/activitysys/functionlib.lua (đã liệt kê)
    │   │   │   │   ├── script/lib/common.lua
    │   │   │   │   └── script/lib/string.lua (đã liệt kê)
    │   │   │   └── script/dailogsys/dailogsay.lua (đã liệt kê)
    │   │   ├── script/dailogsys/dailogsay.lua (đã liệt kê)
    │   │   └── script/lib/baseclass.lua
    │   ├── script/lib/awardtemplet.lua (đã liệt kê)
    │   └── script/vng_lib/extpoint.lua
    │       ├── script/lib/log.lua
    │       └── script/vng_lib/extpoint_head.lua
    └── script/vng_lib/bittask_lib.lua
        └── script/activitysys/functionlib.lua (đã liệt kê)

script/serverscript.lua                                    [từ boot.rs]
└── script/gmscript.lua

script/npclevelscript/npclevelscript.lua                   [từ boot.rs / settings/npcs.txt]
└── (+ 48 file script/npclevelscript/*.lua cùng thư mục)

settings/timertask.txt                                     [từ boot.rs]
├── script/missions/clearskill/timer.lua
│   └── script/missions/clearskill/testhole.lua
│       └── script/missions/clearskill/head.lua
├── script/missions/宋金战场pk战/宋金战场消息触发器.lua
├── script/missions/宋金战场pk战/赛程总时间触发器.lua
├── script/两湖区/巴陵县/npc/tw_ontime.lua
├── script/中原南区/武当派/十方殿/npc/wd_ontime.lua
├── script/中原南区/稻香村/npc/稻香村_合药记时器.lua
├── script/江南区/龙泉村/npc/修刀任务记时器.lua
└── script/西南南区/翠烟门/守玉厅/npc/cy20_ontimer.lua
    └── script/global/timerhead.lua

settings/task/missions.txt                                 [từ boot.rs]
├── script/missions/clearskill/mission.lua
│   └── script/missions/clearskill/testhole.lua (đã liệt kê)
└── script/missions/宋金战场pk战/宋金战场pk大战.lua
```

### 6.4 Lưu ý quan trọng khi dọn dữ liệu

- Cây nạp trên giải thích chính xác vì sao **`vng_event/`**, **`vng_lib/`**, **`dailogsys/`**, **`activitysys/`**, **`tong/`** vẫn còn bị kéo vào: chuỗi gốc xuất phát từ **`script/global/路人_武林盟传人.lua`** (được tham chiếu bởi `map_spawns.rs`).
- Ngoài **591** file tĩnh ở mục 6.1, server còn nạp động script NPC / `obj` / `trap` được nhúng bên trong **35.843** file `*_region_s.dat` của 129 bản đồ đang bật trong `maps/worldset.ini`.

---

## Dữ liệu cho nhiệm vụ Thúy Yên (14 map, 60 script)

`data/` không nằm trong git, nên mỗi máy phải tự thêm phần này. Thiếu phần này server và client vẫn chạy, chỉ không vào được các map của nhiệm vụ. Chạy một lệnh, với đường dẫn đến client `SHXT 2006` và server 6.0:

```bash
python3 scripts/sync_thuy_yen.py "$HOME/SHXT 2006" $HOME/jxser_6_bachkim/server1
```

Lệnh này cần `data/client` và `data/server` có sẵn, và chạy lại nhiều lần vẫn an toàn. Nó làm các việc sau:

- **Map** 160, 161, 163-173 và 230. Địa hình và sprite lấy từ `SHXT 2006`. File `*_region_s.dat` (NPC, vật thể, trap) lấy từ Server 6.0, vì client không có:

  ```bash
  JX_OUT_ROOT=$PWD/data JX_GAME_ROOT="$HOME/SHXT 2006" JX_SERVER_ROOT=$HOME/jxser_6_bachkim/server1 \
    cargo run -p pak-export -- map 160 161 163 164 165 166 167 168 169 170 171 172 173 230
  ```

- **`maps/WorldSet.ini`**: thêm 160, 161, 163, 165, 166, 168-173, 230 (164 và 167 đã có) và tăng `Count` từ 167 lên 179.
- **Script** lấy từ Server 6.0, đổi sang UTF-8 BOM. Client không có script khu vực (mục 5.4). Tất cả nằm trong `script/西南南区/`:
  - `大理府/`: `大理府/{trap,obj}`, `恶霸家地道/`, `千寻塔一层/`, `千寻塔二层/`, `千寻塔三层/`, `大理街景/`.
  - `点苍山/`: `点苍山/{trap,obj}`, `土匪迷宫/`, `龙眼洞迷宫/`, `凤眼洞迷宫/`, `点苍山洞一层/`, `点苍山洞二层/`, `点苍山洞三层/`.
- **Script sửa tay**, theo bản 6.0:
  - `script/Global/各派接引弟子/翠烟接引弟子.lua`: gọi `add_cy(10)` thay cho `add_cy(GetLevel())`.
  - `script/Global/skills_table.lua`, `add_cy(90)`: 336 và 337 ở cấp 1, bỏ 713, 1063, 1065.

---

## Dữ liệu cho nhiệm vụ Võ Đang (3 map mới, 2 map cập nhật NPC, 61 script)

Cũng như phần Thúy Yên, mỗi máy tự thêm phần này bằng một lệnh. Chạy lại nhiều lần vẫn an toàn:

```bash
python3 scripts/sync_vo_dang.py "$HOME/SHXT 2006" $HOME/jxser_6_bachkim/server1
```

- **Map mới** 41 (Phục Ngưu Sơn Tây), 42 (Thiên Tâm Động), 232 (chỗ ở của Chu Vân Tuyền). Địa hình và sprite lấy từ `SHXT 2006`, `*_region_s.dat` lấy từ Server 6.0.
- **NPC của map 81 và 85**: thay `*_region_s.dat` bằng bản Server 6.0. Bản cũ thiếu Lý Thiên Mục (người giao nhiệm vụ 90) và Từ Trung Nguyên.
- **`maps/WorldSet.ini`**: thêm 42 và 232 (41 đã có tên nhưng thiếu file).
- **Script** lấy từ Server 6.0, vì client không có script khu vực. Các script này **ghi đè** bản cũ trong `data/`, vì bản cũ dùng số bước đời trước (24, 32, 62) và tên vật phẩm chữ Hán, nên không nối được với script trong Võ Đang phái:
  - `script/中原南区/伏牛山/`, `script/中原北区/伏牛山/`, `script/中原南区/襄阳/襄阳城衙门秘道/`.
  - `script/中原南区/襄阳/襄阳/`: Đặng gia tẩu, hai vệ binh nha môn, `obj/wdobj09-11`, và ba chủ tiệm (tạp hóa, dược điếm, thợ rèn). Ba chủ tiệm lấy từ `script/global/pgaming/npc/*/thanhthi/tuongduong.lua`, bỏ phần cấu hình riêng của máy chủ đó.
- **Script sửa tay**:
  - `武当接引弟子.lua`: gọi `add_wd(10)` thay cho `add_wd(GetLevel())`, theo bản 6.0.
  - `skills_table.lua`, `add_wd(90)`: 365 và 368 ở cấp 1, bỏ 716, 1078, 1079 (sau SHXT).
  - `wdnpc06.lua`: bỏ lựa chọn "Nhiệm vụ kỹ năng cấp 150".

## Xác nhận cửa hàng và người chơi gần đó (#68)

- Hộp bán/sửa dùng bố cục `ui/ui3/买卖确认.ini` của client SHXT 2006,
  các phần `SaleImg`, `RepairImg`, `BuyNumber`, `Price`, `OkBtn`, `CancelBtn`.
  Khung và các nút mua sẵn có giữ bộ hình `vltk_vi` mà cửa hàng hiện tại dùng.
- Danh sách gần đó lấy bố cục và hình từ `ui/ui3/选择附近玩家.ini`:
  Main 433×300, ba cột, danh sách tại (19,24), cỡ 381×176. Sprite chính cao
  314 và nút cuối đến y=310, nên vùng nhận chuột chứa cả hàng nút cuối.
- Tin danh sách vẫn là `team_nearby`. Những hành động đã có trong server
  (giao dịch, mời đội, cừu sát) dùng lệnh hiện hành; các hành động chưa có để khóa.
- Theo quyết định tách phần server sang #475, hộp bán cho chọn số lượng nhưng
  chỉ gửi `sell <uid> <qty>` khi `shop_open <id> sell_qty=1` được quảng bá.
  Máy chủ chưa quảng bá vẫn dùng `sell <uid>` cho nguyên chồng; bán ít hơn
  bị khóa xác nhận và hiện thông báo. Giá xem trước dùng cách tính client
  hiện tại; #475 phối hợp #353 để thống nhất giá khi triển khai bán một phần.
- Test với dữ liệu cần cả bộ UI của `huynq55-v3/jxonline-data`, gồm layout
  VLOFFLINE và hình `spr/ui3/vltk_vi/`. Bản giải nén SHXT cũ thiếu các file này
  sẽ làm các test cửa hàng/túi/Kỳ Trân Các có sẵn trên main thất bại.
