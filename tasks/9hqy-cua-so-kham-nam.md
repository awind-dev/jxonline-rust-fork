---
status: done
type: task
priority: 2
parent: sh4n
deps: [1r6q]
owner: hukadev
---

# [Client] Cửa sổ khảm nạm 5 thẻ

## Bối cảnh

VLOFFLINE có một cửa sổ khảm nạm với 5 thẻ. Client Rust chưa có cửa sổ này.

## Việc cần làm

- Khung và nút thẻ theo `UiEnchase.ini`: `UpgradeBtn`, `CompoundBtn`, `DistillBtn`, `ForgeBtn`, `EnchaseBtn`. Hình nằm trong thư mục `\Spr\Ui3\铸造装备`.
- Bố cục từng thẻ theo `分页{图谱,合成,提取,打造,镶嵌}.ini`. `Game.exe` không dùng `UiCompoundItem_*.ini`.
- Kéo thả nguyên liệu từ hành trang vào ô. Đóng cửa sổ hoặc hủy thì đồ về lại hành trang.
- Có nút xem tỉ lệ (`VTPurplePreview`), phần hướng dẫn và hiệu ứng `合成特效2.spr`.
- Ô vật phẩm dùng chung cách vẽ của `fyee`.
- Tìm cách mở cửa sổ này ở VLOFFLINE (NPC hoặc nút) và làm theo.

## Hoàn thành khi

- [x] Dùng được cả 5 thao tác bằng cửa sổ.
- [x] Khảm được một món từ 6 ô trống đến đủ 6 dòng.
- [x] Vị trí các ô và nút khớp ini, có test.

## Ngoài phạm vi

Luật và tỉ lệ (`1r6q`).

## Kết quả

- Mở cửa sổ ở thợ rèn, mục "Vật phẩm đúc".
- Thẻ "Nâng cấp" của VLOFFLINE nâng cấp trang bị (đời sau). Ở đây thẻ này nâng 3 Huyền Tinh hoặc 3 khoáng thạch.
- Kết quả và tỉ lệ hiện ở khung chat, như VLOFFLINE.
