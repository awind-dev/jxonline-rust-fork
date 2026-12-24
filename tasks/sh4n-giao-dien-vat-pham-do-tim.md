---
status: done
type: epic
priority: 2
parent: 0uix
deps: []
owner: hukadev
---

# [Epic] Giao diện vật phẩm, đồ tím và khảm nạm theo client VLOFFLINE

## Bối cảnh

Ô vật phẩm trong client Rust có khung, màu nền và vòng sáng tự vẽ, client VLOFFLINE không có. Game cũng chưa có đồ tím, khảm nạm và cửa sổ giao dịch.

Chủ dự án đã chốt: vật phẩm trắng, xanh, tím và Hoàng Kim nhìn và hoạt động giống client VLOFFLINE.

- **Giao diện:** lấy theo `Game.exe`, `CoreClient.dll` và các file ini trong `Ui/Ui3` của VLOFFLINE.
- **Luật khảm nạm:** lấy theo server 6.0 Bạch Kim (`script/item/compound/` và `re/dump/jx_linux_y`).
- **Ngoại lệ phạm vi:** đồ tím và khảm nạm được phép làm, dù thuộc hệ thống sau SHXT. Đã ghi trong `AGENTS.md`.

## Việc cần làm

| Thứ tự | Task | Nội dung |
|---|---|---|
| 1 | `fyee` | Viền, nền ô và màu tên vật phẩm. File task nằm trong PR của chính task đó. |
| 2 | `9mch` | Bỏ vòng sáng dưới chân, ngoại hình Hoàng Kim, màu tên đồ rơi |
| 3 | `lfn4` | Đồ tím trên server và thẻ quản trị |
| 4 | `1r6q` | Luật 5 thao tác khảm nạm trên server |
| 5 | `9hqy` | Cửa sổ khảm nạm 5 thẻ |
| 6 | `tozz` | Bố cục hành trang, rương, nhân vật và cửa hàng |
| 7 | `yaia` | Cửa sổ giao dịch |

## Hoàn thành khi

- [x] Vật phẩm trắng, xanh, tím và Hoàng Kim hiển thị giống VLOFFLINE ở mọi cửa sổ có vật phẩm.
- [x] Người chơi khảm được một món tím từ ô trống đến đủ 6 dòng.
- [x] Mọi task con đã `done`.

## Ngoài phạm vi

- Đồ Bạch Kim và nâng cấp Bạch Kim.
- Quái rơi đồ tím.
- Kỳ Trân Các (`yfwc`) và các cửa sổ vẽ tay khác (`oaq6`).
- Vòng sáng dưới chân boss và quái tinh anh.
