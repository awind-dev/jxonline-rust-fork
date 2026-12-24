---
status: done
type: task
priority: 2
parent: sh4n
deps: [lfn4]
owner: hukadev
---

# [Server] Luật 5 thao tác khảm nạm

## Bối cảnh

Server 6.0 chạy khảm nạm bằng Lua trong `script/item/compound/` (`compound_header.lua`, `xuanjing_compound.lua`, `equip_compound.lua`, `equip_enchase.lua` và các file cùng thư mục), giá trị vật phẩm trong `script/item/itemvalue/`. Phía C++ là `KItemEnchaser` (`0x08150c50` trở đi), `KProtocolProcess::EnchaserItem` (`0x080f34c0`) và hàm Lua `EnchaseItem` (`0x081283e0`).

## Việc cần làm

Chạy script gốc qua máy ảo Lua, không chép luật vào Rust. Bổ sung các hàm Lua API còn thiếu.

Bảng dưới đã đối chiếu với script và luật nguyên liệu của server 6.0.

| Thao tác | Nguyên liệu chính | Kết quả |
|---|---|---|
| Nâng cấp | 3 Huyền Tinh hoặc 3 khoáng thạch cùng loại, cùng cấp, cấp 1-9 | 1 viên cao hơn 1 cấp |
| Tinh luyện | 1 nhẫn, 1 dây chuyền, 1 ngọc bội thường (`detail` 3, 4, 9) | Huyền Tinh, cấp theo tổng giá trị nguyên liệu |
| Trích thuộc tính | 1 trang bị thường có dòng ma pháp, 1 Huyền Tinh, 1 khoáng thạch trống | khoáng thạch mang dòng đó, cấp 1-10 |
| Tạo phôi | 1 trang bị thường, 1 Huyền Tinh | đồ tím có ô trống, số ô theo giá trị nguyên liệu |
| Khảm nạm | 1 phôi tím, 1 Huyền Tinh, 1 khoáng thạch đúng vị trí ô | thêm dòng vào ô trống đầu tiên |

"Trang bị thường" là đồ trắng hoặc xanh, không phải tím hay Hoàng Kim.

- Mã vật phẩm (`genre = 6`): Huyền Tinh `147`, khoáng thạch trống `149-154`, khoáng thạch có thuộc tính `200-205` (ứng với ô 1-6).
- Khảm nạm không cho hai dòng cùng thuộc tính trên một món.
- Khảm nạm thất bại: giữ phôi, mất nguyên liệu còn lại.
- Tinh luyện lên tới cấp 10. VLOFFLINE giới hạn cấp 3 là cấu hình riêng, không theo.
- Trừ nguyên liệu và trao kết quả trong một bước. Hành trang đầy hoặc gói tin gửi lặp không làm mất hay nhân đôi đồ.
- Thẻ quản trị có mục nhận Huyền Tinh và khoáng thạch để kiểm tra.

## Hoàn thành khi

- [x] Mỗi thao tác có test cho trường hợp thành công, thất bại và sai nguyên liệu. Tinh luyện và trích thuộc tính không có trường hợp thất bại trong script gốc.
- [x] Tỉ lệ và phí khớp script 6.0, có test so với giá trị tính từ script.
- [x] Có test chống nhân đôi vật phẩm khi gói tin gửi lặp.
- [x] `RE.md` có địa chỉ các hàm đã đọc.

## Ngoài phạm vi

Cửa sổ khảm nạm (`9hqy`). Nâng cấp Bạch Kim.
