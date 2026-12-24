---
status: open
type: epic
priority: 3
parent: 0uix
deps: []
owner:
github: 78
---

# [Epic] Các cửa sổ vẽ tay theo client gốc

## Bối cảnh

Các cửa sổ đang vẽ tay trong client Rust dùng đúng hình ảnh và bố cục của client gốc.

Đã đối chiếu với client SHXT 2006 (`Ui/ui3/`) và chia thành 7 task con:

| Cửa sổ | Bản Rust (`bins/client/src/`) | Bố cục đối chiếu | Task con |
|---|---|---|---|
| Bản đồ nhỏ | khung vẽ tay (`minimap.rs`) | SHXT 2006 `小地图_小.ini`, `130×144` | `pd9b` |
| Bản đồ lớn | khung vẽ tay ở giữa màn hình (`minimap.rs`) | SHXT 2006 `小地图_浏览版.ini`, `370×314`, góc trên bên phải | `ngaj` |
| Bản đồ thế giới | ô chữ vẽ tay, `960×560` (`jx_features.rs`) | SHXT 2006 `小地图_世界地图版.ini`, `754×578`, `剑侠大地图2.spr` | `e4xe` |
| Nhiệm vụ | khung vẽ tay, rộng `540` (`quest_ui.rs`) | SHXT 2006 `任务记事.ini`, `433×300`, 2 trang (`个人`/`系统`) + `BulletinBtn` | `ahro` |
| Dã Tẩu | khung vẽ tay, rộng `430` (`p0_ui.rs`) | Không có trong SHXT 2006; dùng `UiDaTau.ini`, `400×400` (đời sau) | `69wj` |
| Cài đặt Auto | khung vẽ tay, rộng `370` (`p0_ui.rs`) | Không có trong SHXT 2006; dùng `UiAutoPlay.ini`, `320×444` (đời sau) | `705i` |
| Tách vật phẩm | khung vẽ tay, rộng `310` (`p0_ui.rs`) | Không có trong SHXT 2006; dùng `UiBreakItem.ini`, `180×111` (đời sau) | `yhke` |

## Việc cần làm

- Triển khai lần lượt 7 task con: `pd9b`, `ngaj`, `e4xe`, `ahro`, `69wj`, `705i`, `yhke`.
- Bản đồ thế giới (`e4xe`) giữ chức năng nhấp vào địa danh để dịch chuyển, và có mũi tên vị trí.
- Khi cả 7 task con đã `done`, kiểm tra lại các điều kiện và đặt epic `oaq6` thành `done`.

## Hoàn thành khi

- [ ] Mỗi cửa sổ trong bảng dùng bố cục gốc, hoặc có ghi lý do giữ nguyên.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Cửa sổ giao dịch: chuyển sang task `yaia`.
