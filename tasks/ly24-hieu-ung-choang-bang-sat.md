---
status: done
type: task
priority: 2
parent: c3t3
deps: []
owner: huynq55-v3
---

# [Client/Server] Hiệu ứng choáng (vòng trên đầu + đứng yên) và kiểm tra màu băng sát

## Bối cảnh

Server (`bins/gameserver/src/listen/mod.rs`, `role_status_flags`) đã gửi đủ 3 bit trạng thái cho NPC và người chơi:
- Bit `1`: trúng độc (`poison_ticks > 0`)
- Bit `2`: dính băng sát / làm chậm (`now < slow_until`)
- Bit `4`: choáng (`now < stun_until`)

Tuy nhiên phía client (`bins/client/src/main.rs`) hiện chỉ đổi màu cho bit `1` (độc xanh đậm `0.18, 0.24, 0.18`) và bit `2` (băng xanh dương `0.65, 0.85, 1.0`), **bỏ qua hoàn toàn bit `4` (choáng)** — chưa vẽ vòng choáng xoay trên đầu và chưa khóa chuyển động/hoạt ảnh khi choáng.

## Kết quả RE từ `jx_linux_y` (6.0 Bạch Kim)

- `KNpc::ProcessState` (`0x0809f6f0`):
  - **Băng sát (`m_FreezeState.nTime`):** mỗi frame giảm 1; ở các frame lẻ trả `nRet = 1` (bỏ qua xử lý hành động frame đó → giảm tốc độ chạy/đánh còn 1/2).
  - **Choáng (`m_StunState.nTime`):** mỗi frame giảm 1; luôn trả `nRet = 1` (dừng hoàn toàn di chuyển, xuất chiêu và hành động cho tới khi hết thời gian).
- **Sprite hiệu ứng choáng gốc:** trong `settings/npcres/状态图形对照表.txt` của SHXT 2006 đã có sẵn:
  - `Status50`: `\spr\skill\补充\mag_spe_眩晕.spr` (vị trí `Head`, `Loop`, 10 frame, tốc độ 10 fps).
- **Tổng hợp toàn bộ hiệu ứng trạng thái / khống chế lõi (`KNpc`):**
  1. **Trúng độc** (`m_PoisonState`, `0x0809f6f0` / `0x08091c10` / `0x08092a90`, `Status2`): đã có DoT + bit `1` + tint xanh đậm.
  2. **Băng sát / làm chậm** (`m_FreezeState`, `0x0809f6f0`, `Status3`): đã có bit `2` + tint xanh dương; cần kiểm tra màu gốc và giảm đúng 1/2 tốc độ.
  3. **Choáng** (`m_StunState`, `0x0809f6f0`, `Status1`/`Status50`): server đã gửi bit `4`, client chưa vẽ vòng đầu và chưa khóa chuyển động.
  4. **Thọ thương / khựng** (`DoHurt` `0x08099270`, `OnHurt` `0x0809b590`): quái đã có, người chơi chưa có (theo dõi trong epic `c3t3`).
  5. **Đẩy lùi** (`DoKnockBack` `0x08099b80`, `OnKnockBack` `0x0809a430`): chưa có đầy đủ.
  6. **Ẩn thân / tàng hình** (`SetHide` `0x08099860`, `ClearHideState` `0x080947d0`, `IsHide4Npc` `0x080908e0`): client có mờ sprite, server chưa đồng bộ ẩn.
  7. **Đốt cháy** (`Status4`) & **Hỗn loạn** (`Status5`): chưa có (trong `ProcessState` không thấy `m_BurnState`).
  8. **Hồi máu / mana theo thời gian** (`m_LifeState`, `m_ManaState`, `0x0809f6f0`): đã có cơ bản.
  9. **Biến hình / cải trang** (`ChangeFeature_Disguise` `0x08096670`): chưa có.
  10. **Vòng sáng & bùa/buff môn phái** (`m_StateSkillList`, `Status6`–`Status64`, `0x080a11b0` / `0x08093140` / `0x0809cdd0`): đã có `active_visual_state_ids`.

## Việc cần làm

1. **Choáng (bit `4` — `stun_until`):**
   - Client vẽ sprite `Status50` (`\spr\skill\补充\mag_spe_眩晕.spr`) lặp vòng trên đầu nhân vật mình, người chơi khác và NPC khi `(status_flags & 4) != 0`.
   - Khi đang choáng, đứng yên hoạt ảnh (`Stand`), không gửi lệnh di chuyển/tấn công từ client; server xác nhận chặn di chuyển/đánh trong lúc `now < stun_until` (đối chiếu `KNpc::ProcessState` `0x0809f6f0`).
2. **Băng sát (bit `2` — `slow_until`):**
   - Kiểm tra lại màu tint băng sát trên client (hiện đang là xanh dương `0.65, 0.85, 1.0` ở 3 nơi: NPC, nhân vật mình, người chơi khác). Đối chiếu với client gốc VNG/SHXT nếu màu gốc là xanh hay vàng để thống nhất 1 màu duy nhất.
   - Đảm bảo khi dính băng sát, tốc độ di chuyển/hoạt ảnh giảm đúng 1/2 theo `KNpc::ProcessState` (`m_FreezeState`).
3. Ghi lại `KNpc::ProcessState` (`0x0809f6f0`) vào `RE.md` nếu chưa có.

## Hoàn thành khi

- [x] NPC, nhân vật mình và người chơi khác khi bị choáng (bit `4`) hiện vòng `\spr\skill\补充\mag_spe_眩晕.spr` trên đầu và đứng yên cho tới khi hết choáng.
- [x] Bị choáng thì không thể di chuyển hoặc xuất chiêu (cả phía server lẫn client), có test phía server.
- [x] Băng sát (bit `2`) thống nhất màu tint và giảm đúng 1/2 tốc độ hành động theo `KNpc::ProcessState` (`0x0809f6f0`). *(Hiện thống nhất xanh dương `0.65, 0.85, 1.0` ở cả NPC, nhân vật mình và người chơi khác.)*
- [x] `RE.md` có ghi chú `KNpc::ProcessState` (`0x0809f6f0`).

## Ngoài phạm vi

- Công thức tính thời gian làm chậm băng sát (`7hc7`).
- Phản đòn / bùa / `DoHurt` (`c3t3`).
