---
status: open
type: task
priority: 2
parent: ayuj
deps: [vuwa, 4cl1, sqec, cv8v]
owner:
github: 120
---

# [Nhiệm vụ] Nga My cấp 90: Vô Tự Thiên Thư

## Bối cảnh

Trạng thái ở task 125. Điều kiện: cấp 90, đã ký danh (byte 1 của task 36 = 127), danh vọng cấp 5, không ở Nga My. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

Các bước: Tiêu Bà Bà ở Thành Đô (10) -> tìm Vô Tự Thiên Thư ở vùng Thanh Thành, item 388 (15) -> Tiêu Bà Bà (20) -> Thanh Hiểu Sư Thái, đổi lấy lệnh tiễn, item 389 (30) -> Tiêu Bà Bà (40) -> Thanh Hiểu Sư Thái, nhận thưởng.

Chỉ cho skill khi task 1 từ 70*256 trở lên và khác 75*256. Người khác chỉ được danh vọng. Người đã trùng phản phải hạ sơn trước.

Nối script `青城山/神仙洞迷宫/npc/战斗_夜叉.lua` (quái Dạ Xoa, map 23), lấy ở nhánh `chore/dump-emei-scripts-99`, thư mục `re/dump/server_6_0/`. Khi quái bị hạ và task 125 là 10 hoặc 15, script gốc đặt task 125 = 15 và cho item 388, không có tỉ lệ.

## Hoàn thành khi

- [ ] Đi hết nhiệm vụ, nhận 328 và 380 cấp 1, 332 cấp 0, task 125 = 255.
- [ ] Người chưa từng xuất sư Nga My chỉ nhận danh vọng.
- [ ] Mất item 388 hoặc 389 thì lấy lại được ở các bước mà script gốc cho phép.
- [ ] Không có 712, 1061, 1062, 1114.
- [ ] Test chạy từ đầu đến thưởng bằng hàm `main` và `OnDeath` thật của script, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Chỉ dẫn F12, thuộc `ffvr`.
