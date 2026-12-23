---
status: open
type: task
priority: 2
parent: yveq
deps: []
owner:
---

# [Kỹ năng] Thiên Nhẫn: buff 150 Thiên Ma Giải Thể và 6 bùa chú

## Bối cảnh

Thiên Nhẫn có 1 buff chủ động và 6 bùa chú (`Form=6`, `Child=20`, `is_curse()`):
- Buff chủ động: `150` Thiên Ma Giải Thể (`SkillStyle=2`, `MaxLevel=30`).
- Bùa chú: `136` Hỏa Liên Phần Hoa, `137` Ảo Ảnh Phi Hồ, `140` Phi Hồng Vô Tích, `364` Bi Tô Thanh Phong, `143` Lịch Ma Đoạt Hồn, `391` Nhiếp Hồn Loạn Tâm.

## Việc cần làm

- Đối chiếu `re/dump/jx_linux_y` cho toàn bộ thuộc tính tăng/giảm của `150` Thiên Ma Giải Thể (và cơ chế bật/tắt/hết giờ, lưu lại khi đổi map/chết).
- Kiểm tra cả 6 bùa chú (`136`, `137`, `140`, `364`, `143`, `391`) ở cấp 1, 10, 20:
  - Không gây sát thương trực tiếp hoặc hưởng nhầm dòng sát thương từ bị động (`is_curse()`).
  - Áp đúng chỉ số giảm (kháng, né, phòng thủ, chính xác, tốc độ, v.v.), thời gian tồn tại và cơ chế ghi đè/xóa bùa trên cả quái và PK.
- Cập nhật `RE.md` với hàm gốc vừa RE.

## Hoàn thành khi

- [ ] `150` Thiên Ma Giải Thể áp đủ hiệu ứng tăng/giảm và hết hạn đúng.
- [ ] Cả 6 bùa chú áp đúng chỉ số và thời gian trên cả quái lẫn PK.
- [ ] Có unit test, `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa bùa chú của Ngũ Độc hoặc Côn Lôn.
