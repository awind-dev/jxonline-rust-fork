---
status: open
type: task
priority: 2
parent: ayuj
deps: []
owner:
github: 113
---

# [Nhiệm vụ] Nga My: nhập môn chỉ cho 85 và 80, và GetLastFactionNumber sau xuất sư

## Bối cảnh

- Script gốc của tiếp dẫn đệ tử (`script/global/各派接引弟子/峨嵋接引弟子.lua`) gọi `add_em(GetLevel())`, nên người vào phái ở cấp cao được sẵn nhiều skill.
- `GetLastFactionNumber` (`bins/gameserver/src/lua_vm.rs:2638`) chỉ đọc phái hiện tại, nên trả -1 sau xuất sư.

Task này không cần chờ phần kỹ năng. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

**Nhập môn.** Đổi thành `add_em(10)`: chỉ 85 và 80, đúng như câu thông báo khi vào phái. Đã chốt ngày 2026-12-22. PR #129 đổi nhập môn của Thúy Yên cùng cách.

**GetLastFactionNumber.** Khi nhân vật không có phái, trả 4 nếu task 1 từ 70*256 trở lên và khác 75*256. Đây là quy tắc của `check_faction` trong `skills_table.lua`, và không cần sửa nhân vật đã lưu.

## Hoàn thành khi

- [ ] Vào phái ở cấp 10, 60, 90 đều chỉ có 85 và 80.
- [ ] Sau xuất sư, hàm trả 4.
- [ ] Chín phái khác không đổi.
- [ ] Có test cho các điểm trên, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Lịch sử môn phái của mọi phái, thuộc epic `zz06`.
