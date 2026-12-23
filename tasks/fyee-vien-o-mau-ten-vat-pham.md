---
status: done
type: task
priority: 2
parent: sh4n
deps: []
owner: hukadev
---

# [Client] Viền, nền ô và màu tên vật phẩm theo VLOFFLINE

## Bối cảnh

Ô vật phẩm trong hành trang, rương và cửa sổ nhân vật dùng viền và màu nền tự vẽ:

- Viền sáng của đồ Hoàng Kim quay theo góc quanh tâm, nên chạy không đều trên đồ cao. Ở ô trang bị, viền dừng khi trỏ chuột.
- Đồ trắng và xanh có khung màu, VLOFFLINE không có.
- Đồ hỏng có nền và khung đỏ, VLOFFLINE chỉ đổi màu tên.

## Việc cần làm

Địa chỉ dưới đây là của `Game.exe` và `CoreClient.dll` trong client VLOFFLINE.

### Viền chạy (`Game.exe` `0x405e30`, `0x406060`, `0x406270`)

Hàm được gọi cho cả ô trang bị (`0x40fbc0`) và lưới đồ (`0x40fdf0`). Chỉ vẽ cho trang bị (`genre = 0`) có loại lớn hơn 0. Không xét đồ hỏng và không xét trỏ chuột.

- Ô của món đồ trong lưới là `28 px` mỗi ô, thụt vào `UnitBorder = 2` ở mỗi cạnh. Gọi là hình chữ nhật R.
- Khung nền gồm hai đường 1 px: một đường ngay ngoài R, một đường là mép trong của R.
- Vệt sáng chạy theo chiều kim đồng hồ trên đường ngoài. Vệt dài bằng nửa chu vi, chia thành hai đuôi bằng nhau. Mỗi đuôi đi từ màu đầu đến màu cuối.
- Vệt đi 0,6 px mỗi khung hình, tức 36 px mỗi giây ở 60 khung hình. Bản Rust tính theo thời gian.
- Màu khung nền đổi qua lại giữa màu 1 và màu 1 + 1/8 quãng tới màu 2, mỗi 2 khung hình.

Bảng màu tại `0x4c0028`, mỗi loại 48 byte:

| Loại | Khung nền 1 | Khung nền 2 | Đầu đuôi | Cuối đuôi |
|---|---|---|---|---|
| 1, tím | 100,78,107 | 66,48,74 | 189,40,255 | 49,24,66 |
| 2, Hoàng Kim | 97,83,29 | 56,48,16 | 243,194,70 | 56,48,16 |

### Nền ô (`Game.exe` `0x40fbc0`, `0x40fdf0`, `CoreClient.dll` `0x10077c3c`)

`HaveBgColor` mặc định là 1. Màu lấy từ `[ObjContColor]` của `UiPubLicSetting.ini`:

1. Món đang trỏ chuột: `MouseOverColor`.
2. Trang bị không mặc được: `NotUseableColor`.
3. Trang bị mặc được: `NormalColor` (0,93,57).
4. Vật phẩm khác: không có nền.

Ô trang bị trống không có nền và không có khung.

### Màu tên (`CoreClient.dll` `0x10055640`, `0x10057750`)

| Vật phẩm | Màu |
|---|---|
| Trang bị hỏng (có độ bền tối đa, độ bền hiện tại bằng 0) | 255,0,66 |
| Trang bị trắng, vật phẩm khác | 255,255,255 |
| Trang bị xanh | 100,100,255 |
| Trang bị tím | 170,30,255 |
| Trang bị Hoàng Kim | 255,255,0 |

Đồ tím dùng `quality = 3` trong client. Server chưa gửi giá trị này cho tới khi xong `lfn4`.

## Hoàn thành khi

- [x] Vệt sáng chạy cùng tốc độ trên đồ 1x1, 2x3 và 1x3, có test.
- [x] Ô trang bị và hành trang có cùng viền, kể cả khi trỏ chuột, có test.
- [x] Đồ trắng và xanh không có khung.
- [x] Nền ô và màu tên đúng các bảng trên, có test.
- [x] Đã xem trên client đang chạy.
- [x] `RE.md` có các địa chỉ trên.

## Ngoài phạm vi

- Màu xem trước khi kéo thả đồ.
- Vòng sáng dưới chân, ngoại hình và tên đồ rơi (`9mch`).
- Viền Bạch Kim.
