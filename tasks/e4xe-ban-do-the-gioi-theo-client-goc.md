---
status: done
type: task
priority: 3
parent: oaq6
deps: []
owner: yaiba1997
---

# [Client] Bản đồ thế giới theo client gốc

## Bối cảnh

Bản đồ thế giới (`bins/client/src/jx_features.rs`) hiện đang dựng khung chữ `960×560` vẽ tay thay vì dùng hình nền và bố cục gốc `Ui/ui3/小地图_世界地图版.ini` (`UiWorldMap.ini`) của client SHXT 2006.

## Việc cần làm

- Đọc bố cục từ `Ui/ui3/小地图_世界地图版.ini` (SHXT 2006: `754×578`, nền `\Spr\Ui3\小地图\剑侠大地图2.spr`, các mục `[WorldMap]`, `[Sign]`, `[City]`, `[Capital]`, `[Cave]`, `[Battlefield]`, `[Field]`, `[Others]`, `[Country]`, `[Tong]`, `[CloseBtn]`, `[PureTextBtn]`, và tọa độ các thành thị).
- Giữ nguyên chức năng nhấp vào địa danh để dịch chuyển (`warp`) và hiển thị mũi tên/dấu vị trí hiện tại trên bản đồ thế giới.

## Hoàn thành khi

- [x] Bản đồ thế giới hiển thị đúng nền `剑侠大地图2.spr` và bố cục từ `小地图_世界地图版.ini`. *(Đã kiểm tra trực tiếp trên client.)*
- [x] Giữ được chức năng nhấp địa danh để dịch chuyển và mũi tên vị trí. *(Đã kiểm tra trực tiếp trên client.)*
- [x] `cargo check -p client` và `cargo test -p client` đạt. *(`cargo test -p client -- jx_features`: 4/4 pass.)*

## Ngoài phạm vi

- Không sửa logic `warp` phía `gameserver`.
