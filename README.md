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

## Kiểm thử

```bash
cargo test
```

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
