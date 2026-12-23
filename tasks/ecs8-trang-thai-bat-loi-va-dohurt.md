---
status: done
type: task
priority: 2
parent: c3t3
deps: [q32w]
owner: huynq55-v3
---

# [Hiệu ứng] Trạng thái bất lợi đầy đủ (DoHurt người chơi, thiêu đốt, hiển thị icon)

## Bối cảnh

Sau `ly24` (choáng và băng sát) và `q32w` (dùng chung `CombatStatus` cho cả PvE và PvP), vẫn còn các trạng thái bất lợi chưa hoàn chỉnh:

- Người chơi chưa có trạng thái thọ thương / khựng đòn (`DoHurt`, `0x08099270`); hiện mới có cho quái (`try_do_hurt` trong `bins/gameserver/src/combat.rs`).
- Chưa đối chiếu/bổ sung trạng thái thiêu đốt (`burn`) theo `re/dump/jx_linux_y`.
- Phía client mới nối icon/tint cho choáng (State ID `50`) và băng sát; cần rà soát toàn bộ các hiệu ứng bất lợi & bùa chú còn thiếu trong `settings/npcres/状态图形对照表.txt`.

## Việc cần làm

- Decompile và đối chiếu `KNpc::DoHurt` (`0x08099270`) và `KNpc::ProcessState` (`0x0809f6f0`) trong `re/dump/jx_linux_y` cho người chơi (tỉ lệ 50% khi `HitRecover < 100`, thời gian khựng `max(1, HurtFrame * (100 - HitRecover) / 100)`).
- Kiểm chứng xem `jx_linux_y` có trạng thái thiêu đốt (`m_BurnState`) thực sự hoạt động hay chỉ là stub; ghi rõ kết quả vào `RE.md` và cài đặt nếu có.
- Rà soát các trạng thái bất lợi (độc, choáng, băng sát, thọ thương, đẩy lùi, bùa chú) giữa `active_visual_state_ids` phía server và `StateGraphicCatalog` phía client theo `状态图形对照表.txt`, bổ sung những icon/sprite còn thiếu.
- Cập nhật `RE.md`.

## Hoàn thành khi

- [x] `DoHurt` hoạt động cho cả người chơi lẫn quái theo đúng `0x08099270` và có unit test.
- [x] Trạng thái thiêu đốt được xác minh với `re/dump/jx_linux_y` (sửa hoặc ghi rõ là stub trong `RE.md`).
- [x] Các trạng thái bất lợi & bùa chú có trong `状态图形对照表.txt` hiển thị đúng phía client cho NPC, nhân vật mình và người chơi khác.
- [x] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Không sửa công thức làm chậm băng (`7hc7`), cơ chế bùa chú (`6w37`) hay giới hạn kháng/phản đòn (`5ufx`).
