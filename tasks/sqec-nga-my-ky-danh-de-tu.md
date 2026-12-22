---
status: open
type: task
priority: 2
parent: ayuj
deps: []
owner:
github: 114
---

# [Nhiệm vụ] Nga My: ký danh đệ tử

## Bối cảnh

Nhiệm vụ cho người không ở Nga My. Trạng thái ở byte 1 của task 36. Task này không cần chờ phần kỹ năng. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

Các bước:

1. Cấp 10, không ở Nga My: qua thử thách của Diệp Băng Ngân (`emnpc02`), Tần Ỷ Phong (`emnpc03`) và `emnpc04`.
2. Gặp Tạ Vân La (`emnpc05`), byte thành 70.
3. Đánh Vũ Y Ni ở Toàn Thiên Pha lấy Bạch Ngọc Như Ý, item 17 (`emenemy01`, tỉ lệ 40%).
4. Trả cho Diệu Trần (`emnpc06`): byte thành 127, cộng danh vọng.

Script ở `script/西南北区/峨嵋派/峨嵋派/npc/`. Chạy hết chuỗi, sửa hàm Lua còn thiếu hoặc sai trong `bins/gameserver/src/lua_vm.rs`.

## Hoàn thành khi

- [ ] Đi hết bốn bước, byte 1 của task 36 = 127.
- [ ] Mất item 17 trước khi trả thì đánh lại được.
- [ ] Test chạy từ đầu đến thưởng bằng hàm `main` và `OnDeath` thật của script, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Chỉ dẫn F12, thuộc `ffvr`.
