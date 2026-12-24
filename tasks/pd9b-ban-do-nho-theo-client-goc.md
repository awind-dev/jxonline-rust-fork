---
status: done
type: task
priority: 3
parent: oaq6
deps: []
owner: yaiba1997
---

# [Client] Bản đồ nhỏ theo client gốc

## Bối cảnh

Khung bản đồ nhỏ ở góc trên bên phải (`bins/client/src/minimap.rs`) hiện đang vẽ tay bằng node màu và viền cứng thay vì đọc bố cục và sprite từ `Ui/ui3/小地图_小.ini` (`UiMiniMapSmall.ini`) của client SHXT 2006.

## Việc cần làm

- Đọc bố cục từ `Ui/ui3/小地图_小.ini` (SHXT 2006: `130×144`, các mục `[MiniMap]`, `[SceneName]`, `[ScenePos]`, `[MapPosInput]`, `[NameShadow]`, `[MapRect]`, `[Line]`, `[SwitchBtn]`, `[CaveMapBtn]`, `[WorldMapBtn]`, `[BtnFlag]`).
- Giữ nguyên chức năng hiển thị ảnh `*24.jpg`, chấm người chơi/NPC/mục tiêu, mở bản đồ thế giới và chuyển sang bản đồ lớn (`Tab`).
- Kiểm tra không chồng lấn với thanh sinh lực trên cùng và dock bên phải theo `ui_manager::compute_layout`.

## Hoàn thành khi

- [x] Bản đồ nhỏ đọc kích thước, vị trí nút và sprite từ `小地图_小.ini`.
- [x] Các chức năng mở rộng (`Tab`), mở bản đồ thế giới, hiện tên map và tọa độ hoạt động đúng. *(Đã kiểm tra trực tiếp trên client.)*
- [x] `cargo check -p client` và `cargo test -p client minimap` đạt.

## Ngoài phạm vi

- Không đổi logic pathfinding và bản đồ lớn (`ngaj`).
