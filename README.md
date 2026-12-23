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

2. Khởi động client. Nếu build báo thiếu `data/client/cursors/*.cur`, chạy lệnh đầu một lần để lấy con trỏ từ client SHXT 2006:

```bash
JX_OUT_ROOT=$PWD/data JX_GAME_ROOT="$HOME/SHXT 2006" cargo run -p pak-export -- cursors
cargo run -p client -- data/client
```

## Kiểm thử

```bash
cargo test
```

## Cộng đồng & Giấy phép

- **Discord:** https://discord.gg/ycahSAPd66
- **License:** MIT
