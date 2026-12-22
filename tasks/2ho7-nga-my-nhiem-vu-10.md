---
status: open
type: task
priority: 2
parent: ayuj
deps: [8qvh]
owner:
github: 115
---

# [Nhiệm vụ] Nga My cấp 10: Gương đồng và mỏ Lượng Ngân Khoáng

## Bối cảnh

Script của mỏ quặng chưa có trong dữ liệu, nên nhiệm vụ dừng ở bước 10*256+40. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

Các bước: Diệu Ẩn (`emnpc07`, item 18) -> chồng của Diệu Ẩn (`emnpc11`, item 19) -> thợ rèn Thành Đô (10*256+40) -> lấy Lượng Ngân Khoáng, item 118 -> thợ rèn (item 20, 10*256+60) -> Diệu Ẩn (+70) -> chồng (+80) -> Diệu Ẩn, nhận 77 và 79.

Nối script `成都/成都/地图Obj/emobj01.lua`, lấy ở nhánh `chore/dump-emei-scripts-99`, thư mục `re/dump/server_6_0/`. Dữ liệu map Thành Đô đặt 7 vật thể dùng nó. Script gốc cho item 118 mỗi lần nhặt, không kiểm tra giá trị task, và chỉ ghi nhật ký khi task 1 nằm giữa 10*256 và 20*256. Nó gọi `SetPropState`, hiện là hàm rỗng, nên mỏ không biến mất sau khi nhặt.

## Hoàn thành khi

- [ ] Đi hết nhiệm vụ, nhận 77 và 79, task 1 = 20*256.
- [ ] Mất item 18 hoặc 20 thì lấy lại được ở các bước mà script gốc cho phép.
- [ ] Test chạy từ đầu đến thưởng bằng hàm `main` và `OnDeath` thật của script, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Chỉ dẫn F12, thuộc `pc78`. `SetPropState`, thuộc epic `e1y6`.
