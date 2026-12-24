---
status: done
type: task
priority: 3
parent: oaq6
deps: []
owner: yaiba1997
---

# [Client] Bản đồ lớn theo client gốc

## Bối cảnh

Bản đồ lớn khi bấm `Tab` (`bins/client/src/minimap.rs`) hiện đang vẽ khung ở giữa màn hình thay vì dùng bố cục `Ui/ui3/小地图_浏览版.ini` (`UiMiniMapBig.ini`) của client SHXT 2006.

## Việc cần làm

- Đọc bố cục từ `Ui/ui3/小地图_浏览版.ini` (SHXT 2006: `370×314`, góc trên bên phải, các mục `[MiniMap]`, `[SceneName]`, `[Line]`, `[ScenePos]`, `[NameShadow]`, `[MapRect]`, `[SwitchBtn]`, `[CaveMapBtn]`, `[WorldMapBtn]`, `[BtnFlag]`, `[CityInfo1]`, `[CityInfo2]`).
- Giữ nguyên chức năng click bản đồ / nhập tọa độ để tự tìm đường, phím `Tab` để thu nhỏ/phóng to và `Esc` để thu nhỏ.

## Hoàn thành khi

- [x] Bản đồ lớn dùng kích thước, vị trí và sprite từ `小地图_浏览版.ini`.
- [x] Click tìm đường, nhập tọa độ và `Tab`/`Esc` hoạt động đúng. *(Đã kiểm tra trực tiếp trên client.)*
- [x] `cargo check -p client` và `cargo test -p client minimap` đạt.

## Ngoài phạm vi

- Không sửa bản đồ nhỏ (`pd9b`) và bản đồ thế giới (`e4xe`).
