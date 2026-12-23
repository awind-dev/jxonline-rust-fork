---
status: open
type: task
priority: 2
parent: sh4n
deps: [1r6q]
owner:
---

# [Client] Cửa sổ khảm nạm 5 thẻ

## Bối cảnh

VLOFFLINE có một cửa sổ khảm nạm với 5 thẻ. Client Rust chưa có cửa sổ này.

## Việc cần làm

- Khung và nút thẻ theo `UiEnchase.ini`: `UpgradeBtn`, `CompoundBtn`, `DistillBtn`, `ForgeBtn`, `EnchaseBtn`. Hình nằm trong thư mục `\Spr\Ui3\铸造装备`.
- Bố cục từng thẻ theo `UiCompoundItem_*.ini`. Trong đó `UiCompoundItem_Inout.ini` là thẻ Trích thuộc tính và `UiCompoundItem_Build.ini` là thẻ Tạo phôi. Đối chiếu các file còn lại với các lớp `KUiEnchase_*` trong `Game.exe`.
- Kéo thả nguyên liệu từ hành trang vào ô. Đóng cửa sổ hoặc hủy thì đồ về lại hành trang.
- Có nút xem tỉ lệ (`VTPurplePreview`), phần hướng dẫn và hiệu ứng `合成特效2.spr`.
- Ô vật phẩm dùng chung cách vẽ của `fyee`.
- Tìm cách mở cửa sổ này ở VLOFFLINE (NPC hoặc nút) và làm theo.

## Hoàn thành khi

- [ ] Dùng được cả 5 thao tác bằng cửa sổ.
- [ ] Khảm được một món từ 6 ô trống đến đủ 6 dòng.
- [ ] Vị trí các ô và nút khớp ini, có test.

## Ngoài phạm vi

Luật và tỉ lệ (`1r6q`).
