---
status: open
type: task
priority: 2
parent:
deps: []
owner:
---

# [Vật phẩm] Thuộc tính ngựa Phiên Vũ, bỏ bộ Định Quốc 6 món khỏi thẻ quản trị

## Bối cảnh

- Thẻ quản trị có hai bộ Định Quốc. Bộ 6 món (mã bộ 32, dòng 153-158 của `goldequip.txt`) không có thuộc tính nào trong bảng gốc, ở cả client SHXT 2006 và server 6.0. Bộ 5 món (mã bộ 33, dòng 159-163) có đủ thuộc tính.
- Ngựa Phiên Vũ (`detail = 10`, `particular = 7`) không có dòng trong `settings/item/horse.txt` đang dùng, nên không tạo được. `HorseRes.txt` đã có ngoại hình của nó.
- Phiên Vũ đã lưu từ trước có thể có danh sách thuộc tính rỗng. `ItemCatalog::hydrate_item` không bù lại khi nạp nhân vật.
- Bảng gợi ý của client coi mọi dòng thứ hai là dòng ẩn, kể cả với ngựa. Server thì luôn tính đủ các dòng của ngựa (`compute_equip_bonuses`).

Chủ dự án duyệt Phiên Vũ là ngoại lệ của phạm vi SHXT, dù ngựa yêu cầu cấp 150.

## Việc cần làm

### Thẻ quản trị (`bins/gameserver/src/admin_card.rs`)

- Bỏ `("Định Quốc (6 món)", 32)` khỏi `GOLD_SETS`. Giữ `("Định Quốc (5 món)", 33)`.
- Không xóa dòng 153-158 trong bảng, vì mã đồ Hoàng Kim là số thứ tự dòng.

### Dữ liệu ngựa

Thêm một dòng Phiên Vũ, cấp 10, vào `settings/item/horse.txt` của cả client và server. Nguồn là `settings/item/horse.txt` của server 6.0, vì client SHXT 2006 không có dòng này.

| Cột | Giá trị |
|---|---|
| Tên | Phiên Vũ |
| Loại, chi tiết, kiểu | 0, 10, 7 |
| Hình | `\spr\item\equip\horse\horse012.spr` |
| Mã vật thể, rộng, cao | 40, 2, 3 |
| Mô tả | Một trong tám con danh câu của Chu Mục Vương |
| Ngũ hành, giá, cấp, xếp chồng | 5, 250000, 10, 0 |
| Yêu cầu | 36 (cấp nhân vật): 150 |

| Thuộc tính | Giá trị |
|---|---|
| 111, tốc độ di chuyển | 100% |
| 93, thể lực tối đa | 1000 |
| 85, sinh lực tối đa | 500 |
| 150, né tránh | 500 |
| 114, kháng tất cả | 10 |

- Bản 6.0 còn có thuộc tính 233 và 241. Đó là thuộc tính đời sau: không đưa vào dòng này. `ItemCatalog::load` cũng đã bỏ qua hai mã đó.
- Bản 6.0 có 10 dòng giống nhau cho cấp 1-10. Chỉ thêm dòng cấp 10, để danh sách ngựa của thẻ quản trị không bị lặp.
- `data/` không nằm trong git. Đưa hai file đã sửa lên repo dữ liệu `huynq55-v3/jxonline-data`, và ghi nguồn vào `DATA.md`.

### Ngựa đã lưu (`hydrate_item`, `bins/gameserver/src/item.rs`)

Khi `detail = 10` và danh sách thuộc tính rỗng, lấy thuộc tính từ dòng có đúng `particular` và `level`. Không đổi ngựa đã có thuộc tính. Không tìm thấy dòng đúng thì giữ nguyên.

### Bảng gợi ý (`item_lines`, `bins/client/src/item_hover.rs`)

Với ngựa (`detail = 10`), mọi dòng thuộc tính là dòng hiện, và không có dòng "Kích ẩn". Vật phẩm khác giữ nguyên.

## Hoàn thành khi

- [ ] Thẻ quản trị chỉ còn bộ Định Quốc 5 món, và cả 5 món nhận được đều có thuộc tính, có test.
- [ ] Phiên Vũ tạo mới có đúng 5 thuộc tính trên và yêu cầu cấp 150, có test.
- [ ] Phiên Vũ đã lưu với danh sách rỗng có lại 5 thuộc tính sau khi nạp nhân vật, có test.
- [ ] Các thuộc tính có tác dụng khi cưỡi và mất tác dụng khi xuống ngựa, có test.
- [ ] Bảng gợi ý của ngựa hiện cả 5 dòng cùng màu và không có dòng "Kích ẩn", có test.
- [ ] `DATA.md` ghi nguồn của dòng Phiên Vũ, và repo dữ liệu đã có dòng này.
- [ ] Đã xem trên client đang chạy.

## Ngoài phạm vi

- Thêm thuộc tính cho bộ Định Quốc 6 món, và các món mà người chơi đã có.
- Thuộc tính 233, 241 và các ngựa khác của bản 6.0.
- Các phần khác của bảng gợi ý vật phẩm.
