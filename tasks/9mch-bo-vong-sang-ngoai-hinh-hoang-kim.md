---
status: open
type: task
priority: 2
parent: sh4n
deps: [fyee]
owner: huynq55-v3
---

# [Client] Bỏ vòng sáng Hoàng Kim, ngoại hình và tên đồ rơi theo VLOFFLINE

## Bối cảnh

- Người mặc đồ Hoàng Kim có vòng sáng dưới chân. Vòng này mượn sprite La Hán Trận (`GOLDEN_HALO_SPR`, `bins/client/src/main.rs`). Không tìm thấy tên sprite này trong `CoreClient.dll` của VLOFFLINE.
- VLOFFLINE có bảng riêng `settings/item/GoldEquipRes.txt` cho ngoại hình đồ Hoàng Kim. Client Rust chưa đọc bảng này.
- Màu tên đồ rơi (`drop_label_color`, `bins/client/src/main.rs`) là màu tự chọn.

## Việc cần làm

- Bỏ vòng sáng ở nhân vật mình và người chơi khác. Kỹ năng La Hán Trận và vòng sáng của boss, quái tinh anh giữ nguyên.
- Đọc `GoldEquipRes.txt` (cột: mã trang bị, mã bộ phận, vị trí bộ phận). Lệnh nạp bảng nằm ở `0x1005842e` của `CoreClient.dll`. Nếu giao thức chưa có mã đồ Hoàng Kim của người chơi khác thì bổ sung.
- Dòng không có mã bộ phận: đọc hàm gốc để biết cách xử lý trước khi làm.
- Tìm màu tên đồ rơi trong `CoreClient.dll` rồi mới sửa `drop_label_color`.

## Hoàn thành khi

- [x] Mặc đồ Hoàng Kim không còn vòng sáng, ở cả nhân vật mình và người khác. (Giữ `GOLDEN_HALO_SPR` cho fallback vòng sáng boss/tinh anh trong `p0_ui.rs` và giữ kỹ năng La Hán Trận.)
- [x] Món có dòng trong `GoldEquipRes.txt` hiện đúng bộ phận của bảng, có test. *(Đã đồng bộ `goldequipres.txt` từ SHXT 2006 `update01.pak` sang cả `data/client/` và `data/server/` (kèm `004/`), truyền `gold_id` qua giao thức item và `player` cho người chơi khác, gọi `gold_equip_res` trong `appearance_from_equipped_with_gold` kèm unit test.)*
- [ ] Màu tên đồ rơi có địa chỉ hàm gốc ghi trong `RE.md`. *(Máy hiện tại không có `CoreClient.dll` của VLOFFLINE để đọc địa chỉ màu tên đồ rơi. Đã tìm thấy `data/client/settings/obj/objnamecolor.ini` của SHXT 2006.)*

## Ghi chú tiến độ

- Giữ `status: open` theo `tasks/README.md` vì còn mục màu tên đồ rơi (`drop_label_color`) cần đối chiếu `CoreClient.dll` của VLOFFLINE.
- Đã kiểm chứng từ `re/dump/jx_linux_y`: khi cột 2 (`nResIndex`) trống, `KItemChangeRes::LoadEquipRes` (`0x080710b0`) dùng giá trị mặc định `2` (chỉ số 0-based là `0`). Khi không tìm thấy `nPartPos != 0`, `GetEquipRes` (`0x08070cf0`) fallback về `nPartPos = 0`.

## Ngoài phạm vi

Ô vật phẩm trong cửa sổ (`fyee`).
