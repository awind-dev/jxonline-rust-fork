---
status: open
type: task
priority: 2
parent: ayuj
deps: [4cl1, 8qvh]
owner:
github: 117
---

# [Nhiệm vụ] Nga My cấp 40: Khúc phổ và cao nhân Thần Tiên Động

## Bối cảnh

Hai script ở Thần Tiên Động chưa có trong dữ liệu. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

Các bước: Tô Từ Hinh (`左偏殿/npc/emnpc10`, 40*256+10) -> cao nhân ở Thần Tiên Động, map 23 -> hạ Linh thú (+20) -> cao nhân (+40) -> tiêu cục Thành Đô (+50) -> ba nhiệm vụ con, theo ba byte của task 29: Tiết Tiểu Muội (item 166), Từ Vân pháp sư (item 167), Tân viên ngoại (item 168) -> tiêu cục (item 21, +60) -> cao nhân (lấy item 21, cho item 22, +80) -> Tô Từ Hinh, nhận 86.

Nối hai script trong `青城山/神仙洞迷宫/npc/`, lấy ở nhánh `chore/dump-emei-scripts-99`, thư mục `re/dump/server_6_0/`:

- `emenemy04/emenemy04.lua`, Linh thú: +10 thành +20 khi bị hạ, không có tỉ lệ.
- `emnpc12/emnpc12.lua`, cao nhân: +20 thành +40; +60 với item 21 thành +80, đổi lấy item 22; ở +80 mà mất item 22 thì cho lại. Bỏ dòng `Include` của `springfestival08` và phần `allbrother_0801_*`: đó là sự kiện đời sau.

## Hoàn thành khi

- [ ] Đi hết nhiệm vụ, nhận 86, task 1 = 50*256.
- [ ] Ba nhiệm vụ con làm theo thứ tự nào cũng xong.
- [ ] Mất item 21, 22, 166, 167 hoặc 168 thì lấy lại được ở các bước mà script gốc cho phép.
- [ ] Test chạy từ đầu đến thưởng bằng hàm `main` và `OnDeath` thật của script, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Chỉ dẫn F12, thuộc `pc78`.
