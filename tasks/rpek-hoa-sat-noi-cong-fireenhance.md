---
status: open
type: task
priority: 2
parent: yveq
deps: []
owner:
---

# [Kỹ năng] Công thức hỏa sát nội công và fireenhance_p theo bản gốc (mọi phái)

## Bối cảnh

Cần rà soát lại đường tính hỏa sát dùng chung cho mọi phái (Thiên Nhẫn, Cái Bang, Đường Môn hỏa) để khớp hoàn toàn `re/dump/jx_linux_y`.

## Việc cần làm

- Đối chiếu hàm gốc `KNpc::CalcFireAttribDamage` (`0x08092c10`) và `KNpc::GetEngergyDamage` (`0x080927e0`) với `bins/gameserver/src/player.rs`:
  - Nội công (`bIsPhysical == 0`): chỉ cộng `addfiremagic_v` + `GetEngergyDamage()` khi skill có `firedamage_v` > 0; áp `synergy_pct` đúng thứ tự.
  - Ngoại công (`bIsPhysical != 0`): chỉ cộng `addfiredamage_v`, không cộng `addfiremagic_v` hoặc Nội công.
  - Kiểm tra `fireenhance_p` từ trang bị, bị động và vòng sáng được áp đúng cho cả hỏa sát kỹ năng lẫn hỏa sát trang bị.
- Kiểm tra cả trên quái (`listen/combat_tick.rs`) và PK (`pk.rs`).
- Cập nhật `RE.md` nếu bổ sung hàm gốc mới.

## Hoàn thành khi

- [ ] Hỏa sát nội công và ngoại công khớp `CalcFireAttribDamage` (`0x08092c10`) trên cả quái và PK.
- [ ] Có test ở cấp 1, 10, 20 cho ít nhất một chiêu nội công (`145`/`138`) và một chiêu ngoại công (`135`/`361`).
- [ ] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa sát thương băng (`hn78`, `7hc7`) hay độc.
