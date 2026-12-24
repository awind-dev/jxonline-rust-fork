---
status: open
type: task
priority: 3
parent: oaq6
deps: []
owner:
---

# [Client] Cửa sổ Nhiệm vụ theo client gốc

## Bối cảnh

Cửa sổ Nhiệm vụ (`bins/client/src/quest_ui.rs`) hiện đang vẽ tay với bề rộng `540 px` thay vì dùng bố cục và sprite từ `Ui/ui3/任务记事.ini` (`UiTaskNote.ini`) của client SHXT 2006.

## Việc cần làm

- Đọc bố cục từ `Ui/ui3/任务记事.ini` (SHXT 2006: `433×300`, nền `\Spr\Ui3\任务记事\任务记事.spr`, các mục `[Main]`, `[CloseBtn]`, `[BulletinBtn]`, `[SystemBtn]`, `[PersonalBtn]`) và các file trang con `任务记事-个人记事分页.ini`, `任务记事-系统任务分页.ini` (`397×255`, nền `\Spr\Ui3\任务记事\任务记事－分页.spr`).
- Lưu ý: SHXT 2006 có 2 trang chính (Hệ thống và Cá nhân) kèm nút Tin tức (`[BulletinBtn]`); giữ nguyên nội dung chỉ dẫn và theo dõi nhiệm vụ hiện có trong `quest_ui.rs`.

## Hoàn thành khi

- [ ] Cửa sổ Nhiệm vụ dùng đúng sprite và tọa độ từ `任务记事.ini` và các trang con.
- [ ] Chuyển thẻ và hiển thị nội dung nhiệm vụ hoạt động đúng, không tràn khung.
- [ ] `cargo check -p client` và `cargo test -p client quest_ui` đạt.

## Ngoài phạm vi

- Không sửa logic nhiệm vụ hay `quest_guide.rs` phía `gameserver`.
