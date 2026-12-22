---
status: open
type: task
priority: 2
parent: ayuj
deps: [4cl1, sqec, 2ho7, cfl6, znjw, 55st]
owner:
github: 119
---

# [Nhiệm vụ] Nga My: xuất sư và trùng phản sư môn

## Bối cảnh

Script của Thanh Hòa chưa có trong dữ liệu. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

**Xuất sư:** Thanh Hiểu Sư Thái (60*256+50) -> hạ Thanh Hòa ở Trường Giang Nguyên Đầu, map 9, lấy Yên Ngọc Chỉ Hoàn (item 24) -> Thanh Hiểu Sư Thái. Kết quả: task 1 = 70*256, phe 4, danh vọng.

**Trùng phản:** đã xuất sư, cấp 60, phe 4 -> Thanh Hiểu Sư Thái (70*256+20) -> nộp 50.000 lượng. Kết quả: task 1 = 80*256, nhận 88, 91, 252, 282.

Nối script `长江源头/长江源头/npc/emenemy06/emenemy06.lua`, lấy ở nhánh `chore/dump-emei-scripts-99`, thư mục `re/dump/server_6_0/`. Script gốc cho item 24 với tỉ lệ 20%, khi task 1 = 60*256+50 và người chơi chưa có item 24.

Các nhiệm vụ ký danh và 10-50 phải xong trước, vì task này thêm test chạy liền một nhân vật từ nhập môn đến 60*256.

## Hoàn thành khi

- [ ] Một test chạy liền một nhân vật từ nhập môn đến 60*256, không sửa task bằng tay.
- [ ] Xuất sư: task 1 = 70*256, phe 4.
- [ ] Trùng phản: trừ 50.000 lượng, nhận 88, 91, 252, 282. Thiếu tiền thì không đổi gì.
- [ ] Test chạy từ đầu đến thưởng bằng hàm `main` và `OnDeath` thật của script, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Chỉ dẫn F12, thuộc `ffvr`.
