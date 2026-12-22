---
status: open
type: task
priority: 2
parent: ayuj
deps: [8qvh]
owner:
github: 116
---

# [Nhiệm vụ] Nga My cấp 20 và 30: Phục hổ, Hỏa Hồ

## Bối cảnh

Script ở `script/西南北区/峨嵋派/`. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

**Cấp 20:** Diệu Như (`讲经堂/npc/emnpc08`) -> hạ Hổ Vương 3 lần ở Mãnh Hổ Động, map 14 (`emenemy02`) -> Diệu Như, nhận 93.

**Cấp 30:** Mục Vân Từ (`emnpc09`) -> mua đùi gà ở tạp hóa Thành Đô (item 119) -> đánh Thằn lằn chúa ở Ngạc Ngư hồ, bắt Hỏa Hồ (`emenemy03`, item 120, tỉ lệ 50%, mất đùi gà) -> Mục Vân Từ, nhận 385, 82, 89.

Lựa chọn skill 120, 150 trong hộp thoại của Diệu Như và Mục Vân Từ không được hiện.

## Hoàn thành khi

- [ ] Cấp 20 nhận 93, task 1 = 30*256.
- [ ] Cấp 30 nhận 385, 82, 89, task 1 = 40*256.
- [ ] Không có lựa chọn 120, 150.
- [ ] Test chạy từ đầu đến thưởng bằng hàm `main` và `OnDeath` thật của script, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Chỉ dẫn F12, thuộc `pc78`.
