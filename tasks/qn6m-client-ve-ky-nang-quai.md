---
status: done
type: task
priority: 2
parent: yztn
deps: [k71u]
owner: huynq55-v3
---

# [Client] Vẽ kỹ năng tầm xa và hiệu ứng chiêu của quái

## Bối cảnh

Sau khi server cho phép quái tung `Skill1..4` (task `k71u`), client cần nhận sự kiện và hiển thị đúng hoạt ảnh cast, đường bay đạn và hiệu ứng trúng đòn của quái.

## Việc cần làm

- Nhận gói sự kiện cast/missile từ NPC (cùng định dạng hoặc tái dùng `spawn_skill_visuals` trong `bins/client/src/jx_features.rs`).
- Đảm bảo hướng đạn, tốc độ (`Speed`), `WaitTime` và hiệu ứng nổ khớp với vị trí thật của đạn trên server.
- Dọn sạch entity hiệu ứng khi kết thúc, không rò rỉ sprite.

## Hoàn thành khi

- [x] Quái đánh kỹ năng tầm xa hiển thị đúng đạn bay và hiệu ứng nổ trên client.
- [x] `cargo test -p client` đạt.

## Ngoài phạm vi

Không sửa logic AI phía server (`47l4`, `k71u`).
