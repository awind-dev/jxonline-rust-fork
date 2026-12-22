# DATA.md — Danh sách dữ liệu Client & Server (`jxonline-rust`)

Tài liệu liệt kê toàn bộ nhóm dữ liệu cần thiết cho `client` và `gameserver`, nguồn gốc (`SHXT 2006` / `Server 6.0` / `Tự tạo`), và các nhóm dư thừa có thể dọn.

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
| `settings/SoundList.txt`, `music/MusicSet.txt` | Bảng mapping âm thanh & nhạc nền | `SHXT 2006` | |
| `settings/buysell.txt`, `goods.txt` | Bảng cửa hàng NPC & Kỳ Trân Các | `SHXT 2006` | |
| `settings/item/*.txt` | Trang bị (`meleeweapon`, `rangeweapon`, `armor`, `helm`, `boot`, `belt`, `cuff`, `ring`, `amulet`, `pendant`, `horse`), `potion`, `questkey`, `TownPortal`, `magicscript`, `goldequip`, `*Res.txt` | `SHXT 2006` | |
| `settings/npc/player/BaseValue.ini` | Chỉ số cơ bản nhân vật | `SHXT 2006` | |
| `settings/npcres/*` | Mapping sprite NPC/nhân vật (`人物类型.txt`, `状态图形对照表.txt`, `普通npc资源*.txt`, `主角动作*.txt`, ...) | `SHXT 2006` | Đã gộp `NpcRes/` → `npcres/` |
| `settings/obj/ObjData.txt` | Vật thể trên map | `SHXT 2006` | |
| `settings/武器物理攻击对照表.txt` | Bảng sát thương vật lý vũ khí | `SHXT 2006` | |
| `settings/vi_dict.tsv`, `settings/skill_names_vi.txt` | Từ điển Việt hóa tên NPC/item/skill/map | `Tự tạo/Repo` | |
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
| `settings/item/*.txt`, `AbradeRate.ini`, `004/goldequip.txt`, `004/magicattrib_ge.txt` | Bảng item, thuộc tính ma pháp, HKMP, độ bền | `SHXT 2006` / `Server 6.0` | |
| `settings/npc/NpcGoldTemplate.txt`, `PKRate.ini`, `player/*` | Quái Hoàng Kim, tỉ lệ PK, `BaseValue.ini`, `NewPlayerBaseAttribute.ini`, `PKPunish.txt`, `level_add.txt`, `level_exp.txt`, `level_lead_exp.txt` | `SHXT 2006` / `Server 6.0` | |
| `settings/npcres/人物类型.txt` | Loại hình nhân vật | `SHXT 2006` | |
| `settings/obj/MoneyObj.txt`, `ObjData.txt` | Vật thể tiền & obj trên map | `SHXT 2006` | |
| `settings/Weather/Weather.ini`, `tong/TongSet.ini`, `武器物理攻击对照表.txt` | Thời tiết, bang hội, bảng vũ khí | `SHXT 2006` / `Server 6.0` | |
| `maps/` (~309 MB) | `WorldSet.ini`, `*.wor`, `*_Region_S.dat` | `SHXT 2006` / `Server 6.0` | |
| `script/npclevelscript/*.lua` (~696 KB) | Công thức chỉ số quái 4 tham số (49 file) | `SHXT 2006` | Đồng bộ với client |
| `script/skill/*.lua` (~1.3 MB) | Công thức kỹ năng server (≤ 9x) | `SHXT 2006` | |
| `script/global/` (~700 KB) | Script dùng chung (thợ rèn, tạp hóa, rương, tiếp dẫn 10 phái, `faction_entry.lua`, ...) | `Server 6.0` / `SHXT 2006` | Đã gộp `Global/` → `global/` |
| `script/item/`, `script/lib/` | Vật phẩm dùng bằng Lua & thư viện helper | `Server 6.0` / `SHXT 2006` | |
| `script/missions/` (~280 KB) | Mission cốt lõi (tẩy tủy, Tống Kim...) | `Server 6.0` | |
| `script/task/newtask/` (~1.4 MB) | Chuỗi nhiệm vụ tân thủ / chính / phụ | `Server 6.0` | |
| `script/{两湖区,中原北区,中原南区,江南区,西北北区,西北南区,西南北区,西南南区}/` | Script NPC thoại, chiến đấu, `trap/`, `obj/` theo 8 khu vực bản đồ | `Server 6.0` | Không có trong client `.pak` SHXT 2006 |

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
