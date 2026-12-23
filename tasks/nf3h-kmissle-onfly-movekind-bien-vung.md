---
status: done
type: task
priority: 2
parent: uolr
deps: []
owner: huynq55-v3
---

# [KMissle] Đối chiếu OnFly, các MoveKind còn thiếu và CheckBeyondRegion

## Bối cảnh

`tick_missiles` tại `bins/gameserver/src/listen/combat_tick.rs` hiện hỗ trợ `MoveKind` `0` (đứng yên), `1` (thẳng), `3` (quay tròn), `5` (đuổi mục tiêu), `7` (bật ngược). Cần decompile toàn bộ `KMissle::OnFly` (`0x0808d8e0`) và `KMissle::CheckBeyondRegion` (`0x0808c1d0`) để bổ sung những `MoveKind` còn thiếu trong phạm vi SHXT và xử lý va chạm vật cản/biên map.

## Việc cần làm

- Decompile `KMissle::OnFly` (`0x0808d8e0`) và `KMissle::CheckBeyondRegion` (`0x0808c1d0`) trong `re/dump/jx_linux_y`.
- Liệt kê các `MoveKind` dùng bởi các skill SHXT trong `data/server/settings/missles.txt` chưa có hoặc lệch so với `OnFly`.
- Bổ sung logic còn thiếu trong `tick_missiles` (bao gồm xuyên/dừng khi gặp vật cản theo `IsRangeDamage`/obstacle nếu bản gốc có, và xóa đạn sạch khi rời biên map).
- Cập nhật `RE.md`.

## Hoàn thành khi

- [x] Mọi `MoveKind` thuộc phạm vi SHXT khớp `KMissle::OnFly` (`0x0808d8e0`) và `KMissle::StepFly` (`0x0808cbd0`) — đã bổ sung `MoveKind=4` (`Helix`).
- [x] Đạn vượt biên map / hết `LifeTime` được xử lý đúng như `CheckBeyondRegion` (`0x0808c1d0`).
- [x] Có unit test (`check_beyond_region_drops_out_of_bounds_missiles_nf3h`), `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa va chạm NPC (`oqhc`) hay khung sự kiện vòng đời (`woee`).
