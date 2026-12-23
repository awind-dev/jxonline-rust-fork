---
status: done
type: task
priority: 2
parent: c3t3
deps: [q32w]
owner: huynq55-v3
---

# [Sát thương] Chuẩn hóa giới hạn kháng, phản đòn và sát thương tối thiểu

## Bối cảnh

Sau `q32w`, phần giảm sát thương theo kháng và hiệu ứng hệ đã đi qua `mitigate_channel` và `apply_hit_element_effects` (`bins/gameserver/src/combat.rs`), nhưng vẫn giữ nguyên các tham số khác nhau giữa PvE và PvP để không đổi hành vi gameplay khi refactor:

- Giới hạn kháng sau khi cộng bùa chú đang là `-150..=cap` cho PvE và `-100..=90` cho PvP (`mitigate_channel`), cũng như fallback độc mặc định (`4/18` vs `1/10`) và choáng mặc định của hệ Lôi (`22` vs `0`).
- Độc của trang bị cần xác minh có bị trừ kháng 2 lần (lúc lưu ở `apply_equip_elem_effect` và lúc nhảy mỗi nhịp độc) hay không.
- Quái đánh người: phản đòn cận chiến đang tính một lần trên tổng sát thương, chưa tách theo từng kênh sát thương khác 0 nếu bản gốc làm vậy.
- Sát thương tối thiểu đang bị ép `>= 1`; cần đối chiếu `KNpc::ReceiveDamage` (`0x080a1dd0`) và `KNpc::CalcDamage` (`0x0809e790`) xem bản gốc có cho sát thương `0` và điều kiện chết chính xác là gì.

## Việc cần làm

- Decompile và đối chiếu `KNpc::ReceiveDamage` (`0x080a1dd0`) và `KNpc::CalcDamage` (`0x0809e790`) trong `re/dump/jx_linux_y` cho cả 4 mục trên.
- Thống nhất `min_res/max_res` (và các fallback độc/choáng) trong `mitigate_channel` / `apply_hit_element_effects` cho cả PvE lẫn PvP.
- Đảm bảo kháng độc trang bị chỉ trừ đúng 1 lần.
- Sửa phản đòn theo đúng từng kênh sát thương (nếu bản gốc khác hiện tại).
- Sửa sát thương tối thiểu / điều kiện chết theo đúng bản gốc.
- Cập nhật `RE.md`.

## Hoàn thành khi

- [x] Giới hạn kháng và fallback hiệu ứng thống nhất giữa PvE và PvP theo `re/dump/jx_linux_y`.
- [x] Kháng độc trang bị chỉ trừ 1 lần, có unit test.
- [x] Phản đòn quái đánh người và sát thương tối thiểu khớp bản gốc, có unit test.
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa `DoHurt` / icon hiệu ứng (`ecs8`) hoặc logic bùa chú (`6w37`).
