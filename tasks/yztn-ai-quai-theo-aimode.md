---
status: done
type: epic
priority: 2
parent: 0uix
deps: []
owner:
github: 42
---

# [Epic] AI quái theo AIMode và kỹ năng của quái

## Bối cảnh

Quái hành động theo đúng 6 kiểu AI của bản gốc. PK và quan hệ phe mà epic này cần đã có trên `main`.

Epic đã được chia thành 4 task con: `hb2r` (đọc tham số AI & `Skill1..4`), `47l4` (6 kiểu `ProcessAIType01..06`), `k71u` (quái dùng skill tầm xa & chọn mục tiêu theo phe), và `qn6m` (client vẽ kỹ năng quái).

Hiện trạng trên `main` tại `ab29b3694`:

- `tick_npcs` (`bins/gameserver/src/combat.rs:1306`) dùng một cách xử lý chung cho mọi quái.
- `AIMode` 1 đến 3 chỉ dùng để xác định quái chủ động (`combat.rs:648`).
- Quái chỉ đánh gần, tầm 112 (`combat.rs:1520`), theo nhịp cố định. Không chọn kỹ năng, không hồi máu, không bỏ chạy.

## Việc cần làm

- Đọc tham số AI và danh sách kỹ năng của quái từ `settings/npcs.txt`.
- 6 kiểu AI, gồm hồi máu và bỏ chạy khi máu thấp.
- Quái dùng kỹ năng, gồm kỹ năng tầm xa, và client vẽ đúng.
- Chọn mục tiêu theo quan hệ phe. Quái chọn bot làm mục tiêu như người chơi.

Nguồn: `re/dump/src/KNpcAI.c`, từ `KNpcAI::ProcessAIType01` `0x080a8e70` đến `ProcessAIType06`.

## Hoàn thành khi

- [ ] Mỗi kiểu AI có test theo hàm gốc của nó.
- [ ] Quái có kỹ năng tầm xa đánh được từ xa, và client vẽ đúng.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

AI của bot.
