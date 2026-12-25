# jxonline-rust

Bản viết lại **Võ Lâm Truyền Kỳ (JX Online)** bằng Rust (gồm `goddess`, `bishop`, `gameserver` và Bevy `client`).

## Nguồn đối chiếu & dữ liệu

- **Server core (RE):** dịch ngược từ binary **`re/dump/jx_linux_y`** (bản **6.0 Bạch Kim**). Phạm vi gameplay giới hạn ở **SHXT (Sơn Hà Xã Tắc)** — kỹ năng tối đa 9x và đồ Hoàng Kim Môn Phái (HKMP).
- **Dữ liệu & script client:** unpack từ client **SHXT 2006** (`data/client/`).
- **Tiến độ & ghi chú RE:** xem [RE.md](RE.md).
- **Thư mục code RE:** `re/dump/`
  - `re/dump/jx_linux_y` — binary server 32-bit đầy đủ DWARF `debug_info`
  - `re/dump/src/` — pseudocode C đã decompile
  - `re/dump/core_functions.txt` — danh sách 8.054 hàm C++ gốc
  - `re/dump/lua_functions.txt` — danh sách 1.244 hàm Lua API gốc

## Chạy nhanh

1. Khởi động cụm server (`goddess` + `bishop` + `gameserver`):

```bash
JX_ADMIN_CARD_ACCOUNTS=ten_account_admin ./start.sh
```

2. Khởi động client:

```bash
cargo run -p client -- data/client
```

## Chạy server bằng Podman hoặc Docker

Cần Podman kèm compose provider (`podman-compose` hoặc Docker Compose), hoặc
Docker kèm Compose. Không cần cài Rust/Lua trên host để chạy server. Chuẩn bị
`data/server` theo [DATA.md](DATA.md), rồi chạy tại thư mục repo:

```bash
mkdir -p data/roledb
podman compose up --build -d
podman compose logs -f
podman compose down
```

Với Docker, thay `podman compose` bằng `docker compose` trong các lệnh trên.
Build image riêng: `podman build -f Containerfile -t jxonline-server .` hoặc
`docker build -f Containerfile -t jxonline-server .`. Image chỉ có ba server
release và Lua 5.4; không build/đóng gói Bevy client hoặc đưa dữ liệu game vào
image. `.containerignore` và `.dockerignore` cùng loại bỏ data/target/RE/log.

Compose chạy `goddess`, `bishop`, `gameserver` trong một container, dừng cả cụm
khi một dịch vụ thoát và gửi log ra stdout/stderr. Chỉ publish Bishop 5622 và
GameServer 6666 lên `127.0.0.1` của host; Goddess 5001 và liên kết Bishop 5632
ở trong container. Token nội bộ được tự sinh lúc khởi động, dùng chung cho cả
ba dịch vụ, hoặc truyền bằng `JX_INTERNAL_TOKEN`. Token không được ghi ra log.

`./data/server` được mount chỉ đọc; tài khoản/nhân vật lưu tại `./data/roledb`
và được giữ khi restart hay `compose down`. Mount dữ liệu server dùng nhãn
SELinux chia sẻ `z`, RoleDB dùng nhãn riêng `Z`. Không dùng chung RoleDB đang
được một cụm khác ghi. Có thể đổi nguồn mount bằng `JX_SERVER_DATA_PATH` và
`JX_ROLEDB_PATH` (đường dẫn host); `JX_GODDESS_DIR` là đường dẫn tuyệt đối bên
trong container, mặc định `/app/data/roledb`.

Các biến `JX_GODDESS_PORT`, `JX_BISHOP_CLIENT_PORT`, `JX_BISHOP_GS_PORT`,
`JX_GS_PORT`, `JX_BIND_HOST`, `JX_GS_LISTEN_HOST`, `JX_GS_LINK_HOST` có cùng ý
nghĩa với `start.sh`. Mặc định trong container Bishop/GameServer lắng nghe
`0.0.0.0` để nhận kết nối qua cổng publish; liên kết GS vẫn ở loopback.
`JX_GS_TIMEOUT` mặc định 180 giây kể từ lần log nạp map tiến triển cuối cùng,
giống cách gia hạn thời gian chờ của `start.sh`. Dữ liệu thiếu làm launcher
báo lỗi; xem trạng thái bằng `podman compose ps` và log bằng lệnh trên.
Launcher yêu cầu `maps/WorldSet.ini` và `settings/MapList.ini` không rỗng
(tên file không phân biệt hoa/thường), trước khi tạo RoleDB hay chạy dịch vụ.
Healthcheck kiểm tra các cổng và yêu cầu Bishop xác nhận đã có GameServer đăng
ký; chỉ mở cổng TCP chưa đủ để được báo healthy.
Nếu ổ đĩa chia sẻ của Podman Machine/Docker Desktop chậm và bước lập chỉ mục
sau khi nạp map im lặng lâu, tăng giới hạn, ví dụ
`JX_GS_TIMEOUT=900 podman compose up -d`. Healthcheck cũng nhận thời gian khởi
động này; các cổng chưa mở thì cụm chưa sẵn sàng cho client.

Ví dụ đặt IP mà client sẽ nhận và tài khoản cấp Thẻ Admin:

```bash
JX_PUBLIC_HOST=127.0.0.1 JX_ADMIN_CARD_ACCOUNTS=ten_account_admin podman compose up -d
cargo run -p client -- data/client 127.0.0.1:5622
```

Client vẫn chạy native trên host. Khi chơi qua LAN, đặt `JX_PUBLISH_HOST` thành
IP host cần lắng nghe, `JX_PUBLIC_HOST` thành IP client truy cập được và trỏ
client tới IP đó ở cổng Bishop. Nếu cổng đã được sử dụng, đổi
`JX_BISHOP_CLIENT_PORT`/`JX_GS_PORT`; Compose đổi cả cổng publish và cổng dịch vụ.

Kiểm tra giao thức trên một RoleDB riêng dành cho test (Python 3 trên host):

```bash
python3 scripts/smoke_container.py --state /tmp/jx-container-smoke.json --create
podman compose restart
# Chờ healthcheck healthy rồi kiểm tra lại đúng tài khoản/nhân vật đã tạo:
python3 scripts/smoke_container.py --state /tmp/jx-container-smoke.json
```

File state giữ thông tin đăng nhập kiểm thử với quyền chỉ chủ sở hữu đọc/ghi,
không commit file này. Phép thử xác nhận login/create/select/handoff/save qua
giao thức thật; cần kiểm tra thêm giao diện đăng nhập và hội thoại bằng client
native. Hướng dẫn compose provider nằm trong [tài liệu Podman](https://docs.podman.io/en/stable/markdown/podman-compose.1.html).

## Kiểm thử

```bash
cargo test
python3 -m unittest discover -s scripts -p 'test_container_*.py'
```

### Scenario test harness (headless PvE & PvP/PK)

`gameserver` có sẵn harness chạy kịch bản không cần mở client đồ họa tại `bins/gameserver/src/listen/tests/scenario/mod.rs` (chỉ spawn đúng vùng 3×3 trống, nhân vật và quái dummy cần test):

- **Chạy các kịch bản mẫu và xem bảng báo cáo Markdown:**

```bash
cargo test -p gameserver -- scenario_pve_tianren_outer_skills_500 scenario_pvp_pk_modes_500 --nocapture
```

- **Các thành phần chính:**
  - `ScenarioWorld::from_server_data(world_id)`: dựng `World` tối thiểu với lưới 3×3 region walkable, không nạp map/NPC thừa.
  - `spawn_player(PlayerCfg)`: tạo người chơi với môn phái, hệ, `camp`, `pk_mode` (`0` Luyện công / `1` Chiến đấu / `2` Đồ sát), `pk_value`, `team_id`, `fight_state`, HP/MP, vũ khí và danh sách kỹ năng.
  - `spawn_dummy(DummyCfg)`: tạo quái đứng yên tại `(x, y)` với HP, phòng thủ và kháng cố định.
  - `exec(acct, cmd)`: gửi lệnh protocol thật của server (`move`, `cast`, `attack <target_hash> <skill_id>`, `pk <0|1|2>`, ...).
  - `tick(frames)`: tiến vòng tick `pending_casts`, `pending_melee`, `projectiles`, `missiles` và `pk::tick`.
  - `ScenarioReport`: ghi nhận từng bước (`kỳ vọng`, `thực tế`, `PASS`/`FAIL`, log protocol khi fail) và in bảng Markdown qua `assert_all_passed()`.

- **Viết kịch bản mới:**
  - Thêm hàm `#[test]` vào module theo phái trong `bins/gameserver/src/listen/tests/scenario/` (ví dụ `wudang.rs`); đăng ký module ở `mod.rs`.
  - Gắn `#[cfg_attr(no_server_data, ignore = "cần data/server")]` cho mọi test cần đọc `data/server` để CI không dữ liệu vẫn chạy xanh.
  - Ví dụ kiểm thử nhanh: `cargo test -p gameserver -- <ten_ham_test> --nocapture`.

> Harness chỉ kiểm chứng logic server (PvE, PvP, PK, đạn/va chạm, sát thương, trạng thái). Phần hiển thị VFX/UI vẫn cần kiểm tra trên Bevy client.

## Đóng góp

Công việc nằm ở [GitHub Issues](https://github.com/huynq55-v3/jxonline-rust/issues). Xem việc nào còn trống và ai đang làm gì trên [bảng công việc](https://github.com/users/hukadev/projects/2).

Fork và clone repo, đăng nhập `gh auth login`, mở agent trong thư mục repo rồi gửi một trong các câu:

- `Làm issue này: <link issue>`
- `Làm một task đang mở`
- `Làm cùng PR này: <link PR>`, khi chủ PR cho phép nhiều người cùng làm, ví dụ [#161](https://github.com/huynq55-v3/jxonline-rust/pull/161)

Agent đọc [AGENTS.md](AGENTS.md) để tự nhận issue, làm và mở PR. Nếu tự làm không dùng agent: bình luận `/claim` trên issue để nhận, ghi `Closes #<số issue>` trong mô tả PR, và bình luận `/unclaim` nếu dừng làm.

## Cộng đồng & Giấy phép

- **Discord:** https://discord.gg/ycahSAPd66
- **License:** MIT
