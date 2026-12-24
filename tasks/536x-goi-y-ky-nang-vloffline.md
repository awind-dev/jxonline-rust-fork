---
status: done
type: task
priority: 2
parent:
deps: []
owner: hukadev
---

# [Client] Bảng gợi ý kỹ năng theo VLOFFLINE ở ô kỹ năng, danh sách và cửa sổ

## Bối cảnh

- Bảng gợi ý kỹ năng chỉ hiện khi cửa sổ kỹ năng đang mở, vì `sync_skill_tooltip` (`bins/client/src/skill_tooltip.rs`) đòi `skills_open`.
- Trỏ chuột vào ô kỹ năng trái, phải ở thanh dưới thì không có gì hiện ra. Danh sách kỹ năng mở từ hai ô đó đã ghi `hovered_skill`, nhưng bảng gợi ý vẫn ẩn.
- Bảng hiện tại là khung tự vẽ: viền vàng, bo góc, chữ căn trái. Chủ dự án chọn kiểu VLOFFLINE.

## Việc cần làm

### Nơi hiện

Cùng một bảng gợi ý ở ba nơi:

1. Ô kỹ năng trái và phải ở thanh dưới. Ô trống không hiện gì.
2. Danh sách kỹ năng mở từ hai ô đó.
3. Cửa sổ kỹ năng.

Không hiện khi có hội thoại, khi nhân vật chết, hoặc khi một cửa sổ khác che ô đó (`UiPointerState::allows`).

Phím tắt F2-F8 (`hud_ui::update_ui_input`) đọc `hovered_skill`. Trỏ vào ô ở thanh dưới không được làm đổi cách gán phím tắt.

### Khung

Dùng lại khung của bảng gợi ý vật phẩm (`bins/client/src/item_hover.rs`): `popup_layout`, `popup_position`, dải viền trên dưới, nền 0,30,19 với độ mờ 0,7, chữ cỡ 12 căn giữa. Tách phần vẽ khung thành hàm chung, không chép lại. Bỏ khung cũ.

Trước khi làm, đọc hàm vẽ khung trong `Game.exe` để biết bảng gợi ý kỹ năng có hình kỹ năng ở bên trái hay không. Làm theo kết quả đó và ghi vào `RE.md`.

### Nội dung

Theo hàm ghép chữ `0x1000b1d0` của `CoreClient.dll` trong client VLOFFLINE. Nơi gọi là `0x10076fa9`. Phần chỉ số theo cấp là `0x1000c0b0`. Thứ tự các dòng:

| # | Dòng | Màu | Khi nào hiện |
|---|---|---|---|
| 1 | Tên, kèm `(hệ Kim)`, `(hệ Mộc)`, `(hệ Thủy)`, `(hệ Hỏa)` hoặc `(hệ Thổ)` | 255,255,0 | Luôn hiện. Phần hệ chỉ có khi kỹ năng thuộc một hệ (0-4) |
| 2 | `Đẳng cấp yêu cầu: %d` | 255,255,255 | Cấp nhân vật thấp hơn cấp yêu cầu |
| 3 | Mô tả của kỹ năng | 255,255,255 | Có mô tả |
| 4 | Lưu phái, lấy từ `[SkillAttrib]` theo cột `Attrib` của `Skills.txt` | Theo thẻ màu trong file | Có dòng cho mã đó |
| 5 | `Đẳng cấp hiện thời: %d (%d+%d)`: tổng, cấp gốc, cấp cộng thêm | 100,100,255 | Có cấp cộng thêm |
| 5 | `Đẳng cấp hiện thời: %d` | 255,255,255 | Không có cấp cộng thêm |
| 6 | `Hỗ trợ từ các kỹ năng khác: %d%%` | 255,255,255 | Tổng khác 0 |
| 7 | Chỉ số của cấp hiện tại | 255,255,255 | Cấp lớn hơn 0 |
| 8 | Vũ khí, lấy từ `[WeaponLimit]` | Theo thẻ màu trong file | `EqtLimit` khác -2 |
| 9 | `Trong lúc cưỡi ngựa không thể thi triển` | 255,255,255 | `HorseLimit` là 1 |
| 9 | `Trong lúc cưỡi ngựa có thể thi triển` | 255,255,255 | `HorseLimit` là 2 |
| 10 | `Đẳng cấp kế tiếp`, rồi chỉ số của cấp đó | 255,0,0 | Cấp hiện tại dưới 63 |

Thứ tự trong phần chỉ số (dòng 7 và 10):

1. `Bỏ qua né tránh: %d%%`, `Ngũ hành tương khắc: %d%%`.
2. `Tiêu hao nội lực: %d`, `Tiêu hao thể lực: %d` hoặc `Tiêu hao sinh lực: %d`, theo loại tiêu hao.
3. `Phạm vi hiệu quả: %d`.
4. Các dòng thuộc tính theo `MagicDesc.Ini`.
5. Kỹ năng con: `Tầng %d:` màu 100,100,255, tên màu 255,255,0, rồi chỉ số của nó. Kỹ năng con lồng bên trong ghi `Tầng phụ %d:`.
6. `Kỹ năng %s: +%d%%` cho mỗi kỹ năng được hỗ trợ.

Nguồn chữ:

- `[SkillAttrib]` và `[WeaponLimit]` nằm trong `\settings\GameSetting.ini`, có trong `update.pak` và `update01.pak` của client SHXT 2006. Đưa file này vào dữ liệu client, repo dữ liệu `huynq55-v3/jxonline-data` và `DATA.md`.
- Trong `[WeaponLimit]`, khóa `F1` là tay không (`EqtLimit = -1`). Các khóa khác trùng với `EqtLimit`.
- `[HorseLimit]` không có trong bản SHXT 2006. Dùng hai câu ở bảng trên, lấy từ bản VLOFFLINE.

### Dòng bị bỏ

VLOFFLINE không có các dòng này, nên bỏ:

- Phím tắt sau tên, dòng loại chiêu tự đặt, dấu "✓", "(chưa trang bị)" và gợi ý phím [M].
- "Cấp hiện tại: a/b", "(Chưa cộng điểm)" và "Đã đạt cấp tối đa".
- Danh sách từng kỹ năng đang hỗ trợ. Chỉ giữ tổng ở dòng 6.
- "Thời gian giãn cách", "Số chiêu thức" và "Thời gian duy trì". Đã tìm, `CoreClient.dll` không có các dòng này.

VLOFFLINE có thêm `Mức độ luyện` và `Trang bị gồm có`. Client Rust chưa nhận hai giá trị này, nên không làm ở đây.

## Hoàn thành khi

- [x] Bảng gợi ý hiện ở ô trái, ô phải, danh sách và cửa sổ kỹ năng, có test cho từng nơi.
- [x] Ô trống, hội thoại, nhân vật chết và cửa sổ che thì không hiện, có test.
- [x] Gán phím tắt F2-F8 vẫn như trước, có test.
- [x] Thứ tự, chữ và màu đúng bảng trên, có test cho: kỹ năng cấp 0, kỹ năng có cấp cộng thêm, kỹ năng cấp tối đa, kỹ năng có kỹ năng con.
- [x] Khung dùng chung mã với bảng gợi ý vật phẩm, và bảng gợi ý vật phẩm không đổi.
- [x] Đã xem trên client đang chạy ở cả ba nơi.
- [ ] So với hình chụp của VLOFFLINE. Chưa làm: chưa chạy client gốc, chỉ đối chiếu với mã máy.
- [x] `RE.md` có các địa chỉ trên và kết quả đọc hàm vẽ khung.

## Kết quả đọc mã gốc

- Bảng gợi ý kỹ năng không có hình.
- "Đẳng cấp kế tiếp" hiện đến cấp 63, kể cả khi đã đạt cấp cao nhất có thể cộng điểm.
- Client cần cấp cộng thêm từ trang bị. Server gửi thêm dòng `skill_bonus` cùng hành trang và khi lên, xuống ngựa.
- Tên kỹ năng lấy từ `vi_dict.tsv`, giống cửa sổ kỹ năng.

## Ngoài phạm vi

- Hình kỹ năng, bố cục cửa sổ kỹ năng và sát thương.
- `Mức độ luyện`, `Trang bị gồm có`, và gợi ý của kỹ năng sống.
- Nội dung bảng gợi ý vật phẩm.
