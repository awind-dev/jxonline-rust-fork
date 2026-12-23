---
status: open
type: epic
priority: 1
parent: 0uix
deps: []
owner:
---

# [Kỹ năng] Thiên Nhẫn: kỹ năng đến 9x theo bản gốc

## Bối cảnh

Đối chiếu toàn bộ kỹ năng Thiên Nhẫn đến cấp 9x (phạm vi SHXT) với logic gốc trong `re/dump/jx_linux_y`. Dữ liệu bảng `skills.txt`, `missles.txt` và `tianren.lua` đã chuẩn, không mở task đối chiếu bảng riêng.

Danh sách kỹ năng Thiên Nhẫn thuộc phạm vi SHXT:

| Nhóm | ID | Tên | Ghi chú từ `skills.txt` |
|---|---|---|---|
| Bị động | `131` | Thiên Nhẫn Đao pháp | `SkillStyle=3`, `EqtLimit=-2` |
| Bị động | `132` | Thiên Nhẫn Mâu pháp | `SkillStyle=3`, `EqtLimit=3` (mâu) |
| Ngoại công | `135` | Tàn Dương Như Huyết | `IsPhysical=1`, `Child=54`, `EqtLimit=3`, `Rad=270` |
| Ngoại công | `141` | Liệt Hỏa Tình Thiên | `IsPhysical=1`, `Form=3`, `Child=56`, `Num=16`, `EqtLimit=3` |
| Ngoại công | `142` | Thâu Thiên Hoán Nhật | `IsPhysical=1`, `IsUseAR=1`, `Child=69`, `EqtLimit=3`, `Rad=60` |
| Ngoại công | `361` | Vân Long Kích | `IsPhysical=1`, `IsUseAR=1`, `Child=169`, `EqtLimit=3`, `Rad=60` |
| Nội công | `145` | Đơn Chỉ Liệt Diệm | `Form=1`, `Child=57`, `Rad=280` |
| Nội công | `138` | Thôi Sơn Điền Hải | `Form=0`, `Child=55`, `Num=10`, `Rad=400` |
| Nội công | `148` | Ma Diệm Thất Sát | `Form=6`, `Child=58`, `StartEvent=1:192`, `Rad=570` |
| Nội công | `362` | Thiên Ngoại Lưu Tinh | `Form=6`, `Child=171`, `VanishedEvent=1:363`, `Rad=420` |
| Skill con | `363` | Nghiệp Hỏa Phàn Thành | `Form=7`, `Child=170`, `Rad=570` (con của `362`) |
| Buff chủ động | `150` | Thiên Ma Giải Thể | `SkillStyle=2`, `MaxLevel=30` |
| Bùa chú | `136` | Hỏa Liên Phần Hoa | `Form=6`, `Child=20`, `Rad=440` |
| Bùa chú | `137` | Ảo Ảnh Phi Hồ | `Form=6`, `Child=20`, `Rad=440` |
| Bùa chú | `140` | Phi Hồng Vô Tích | `Form=6`, `Child=20`, `Rad=440` |
| Bùa chú | `364` | Bi Tô Thanh Phong | `Form=6`, `Child=20`, `Rad=440` |
| Bùa chú | `143` | Lịch Ma Đoạt Hồn | `Form=6`, `Child=20`, `Rad=440` |
| Bùa chú | `391` | Nhiếp Hồn Loạn Tâm | `Form=6`, `Child=20`, `Rad=440` |

## Quyết định phạm vi

- Giữ đúng era **SHXT**: bỏ kỹ năng sau SHXT (`715` — kỹ năng 120) khỏi danh sách môn phái.
- Các công thức dùng chung (hỏa sát nội công / `fireenhance_p` trong `CalcFireAttribDamage` `0x08092c10`) sửa cho **mọi phái** (Cái Bang, Thiên Nhẫn, Đường Môn hỏa).
- Bảng dữ liệu `skills.txt`, `missles.txt` và `tianren.lua` giữ nguyên.

## Hoàn thành khi

- [ ] Mọi task con (`u33b`, `rpek`, `gwc4`, `0ne4`, `o3fl`, `570r`, `l05g`, `fdtu`) đã `done`.
- [ ] `cargo test -p gameserver` và `cargo test -p client` đạt.

## Ngoài phạm vi

Skill `715`, `1075`, `1076`, `1110` và mọi kỹ năng/hệ thống sau SHXT.
