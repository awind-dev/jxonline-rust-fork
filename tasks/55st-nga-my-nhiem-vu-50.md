---
status: open
type: task
priority: 2
parent: ayuj
deps: [4cl1, 8qvh]
owner:
github: 118
---

# [Nhiệm vụ] Nga My cấp 50: Tín Tướng tự và Phản tăng đầu mục

## Bối cảnh

Script của Phản tăng đầu mục chưa có trong dữ liệu. Không script nào khác đặt 50*256+80, nên thiếu nó thì nhiệm vụ kẹt. Trạng thái nhiệm vụ chính ở task 1, dạng `cấp * 256 + bước`. Quy tắc chung ở epic `ayuj`.

## Việc cần làm

Các bước: Thanh Hiểu Sư Thái (`正殿/npc/emnpc01`, cho Kim Cang Kinh, item 23, 50*256+50) -> Từ Vân ở Tín Tướng tự, Thành Đô (+60) -> địa đạo hậu viện, map 12, hạ Phản tăng đầu mục, cứu Từ Hải đại sư và giao Kim Cang Kinh (+80) -> Thanh Hiểu Sư Thái, nhận 92.

Lựa chọn skill 120 của Thanh Hiểu Sư Thái không được hiện. Script ở `script/西南北区/峨嵋派/`.

Thêm script `成都/信相寺后院地道/npc/emenemy05/emenemy05.lua`. File này có trong server 6.0 nhưng không có trên nhánh dump. Nội dung của bản 6.0:

```lua
function OnDeath()
	UTask_em = GetTask(1);
	if (UTask_em == 50*256+60) and (HaveItem(23) == 1) and (random(0,99) < 30) then
		Msg2Player(...)
		DelItem(23)
		SetTask(1, 50*256+80)
		AddNote(...)
	end
end;
```

Câu của `Msg2Player` và `AddNote` giống nhau: "Đánh bại tên Phản Tăng đầu mục, cứu thoát phương trượng Từ Hải, giao Kim tuyến tú tượng Kim Cang kinh cho ông ta." File gốc lỗi font, nên câu này được đọc lại từ file đó.

## Hoàn thành khi

- [ ] Đi hết nhiệm vụ, nhận 92, task 1 = 60*256.
- [ ] Mất item 23 trước khi giao thì lấy lại được từ Thanh Hiểu Sư Thái.
- [ ] Test chạy từ đầu đến thưởng bằng hàm `main` và `OnDeath` thật của script, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Chỉ dẫn F12, thuộc `pc78`.
