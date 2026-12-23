---
status: done
type: task
priority: 2
parent: yztn
deps: [hb2r]
owner: huynq55-v3
---

# [AI quái] Cài đặt 6 kiểu AI ProcessAIType01..06 theo bản gốc

## Bối cảnh

`tick_npcs` trong `bins/gameserver/src/combat.rs` hiện dùng chung một nhánh xử lý đơn giản cho mọi quái (`AIMode` 1..3 chỉ dùng để bật chủ động). Cần cài đặt đúng 6 kiểu AI gốc từ `re/dump/jx_linux_y`.

## Việc cần làm

- Decompile và đối chiếu 6 hàm gốc:
  - `KNpcAI::ProcessAIType01` (`0x080a8e70`)
  - `KNpcAI::ProcessAIType02` (`0x080a8b40`)
  - `KNpcAI::ProcessAIType03` (`0x080a88a0`)
  - `KNpcAI::ProcessAIType04` (`0x080a8170`)
  - `KNpcAI::ProcessAIType05` (`0x080a7f00`)
  - `KNpcAI::ProcessAIType06` (`0x080a7d10`)
- Bao gồm các hành vi chính: đứng yên/đi tuần, truy đuổi, giữ khoảng cách, hồi máu, và bỏ chạy khi máu thấp (`Flee`).
- Ghi nhận các hàm vừa RE vào `RE.md`.

## Hoàn thành khi

- [x] Mỗi kiểu AI (`1..=6`) có unit test đối chiếu trực tiếp hành vi với hàm gốc.
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không xử lý `Kind = 4` (chim/bướm trang trí môi trường `critter*`) hoặc AI của bot.
