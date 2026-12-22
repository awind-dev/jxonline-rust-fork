---
status: open
type: epic
priority: 2
parent: 0uix
deps: []
owner:
github: 62
---

# [Epic] Điều kiện mặc đồ, độ bền và chỉ số cơ bản

## Bối cảnh

Quy tắc mặc trang bị, hỏng đồ, sát thương cơ bản, hồi phục tự nhiên và lên cấp theo đúng bản gốc.

Epic này chưa có task con. Người nhận lập kế hoạch: đọc lại hàm gốc, chốt các điểm lệch, rồi tạo các task con.

Các điểm lệch dưới đây được tìm bằng cách so với bản C++ cũ, không còn trong repo. Mã Rust đã được kiểm tra lại trên `main` tại `ab29b3694`. **Hành vi gốc phải đối chiếu lại với `re/dump/jx_linux_y` trước khi sửa.**

Trang bị (`bins/gameserver/src/item.rs`, `player.rs`):

- Trang bị thường được tạo với `req_str: 0`, `req_dex: 0`, `req_faction: None` (`item.rs:1685`), nên không kiểm tra sức mạnh, thân pháp và môn phái. Dữ liệu có yêu cầu thật: 60 dòng `meleeweapon.txt` và 236 dòng `armor.txt` yêu cầu sức mạnh; `armor.txt` có 40 dòng yêu cầu ngũ hành (37) và 36 dòng yêu cầu môn phái (39).
- `equip_from_bag_slot` (`player.rs:2902`) và `equip_from_store_box` (`player.rs:3011`) thiếu kiểm tra thể chất (34), nội công (35) và ngũ hành (37).
- `ACTIVATED_BY[10]` của ngựa là `[3, 9]` (`item.rs:109`). Bản cũ là `[10, 10]`.

Độ bền (`abrade_equipped`, `player.rs:2475`):

- Tỷ lệ mòn viết cứng, không đọc `settings/item/abraderate.ini`. Dữ liệu `[Defend]` là 1/320 cho mũ, áo, đai, bao tay và 0 cho giày. Mã dùng 1/64 cho cả năm món.
- Không mòn khi di chuyển. Dữ liệu `[Move]`: giày 1/2560, ngựa 1/5120.
- Đồ có độ bền 0 vẫn được giữ. Bản cũ xóa món đồ. Nơi gọi khi bị quái đánh (`combat.rs:1595`) không gọi `recalc_equip_bonuses`.

Chỉ số (`player.rs`):

- `damage_min` và `damage_max` (`:2154`, `:2166`) cộng thêm 1 vô điều kiện, cộng sức mạnh / 5 cả khi tay không, và nhân phần trăm vào cả sát thương cộng thẳng.
- `tick_update` (`:3370`) và `tick_regen` (`:3398`): tắt hồi máu khi chiến đấu, cộng cứng 1 máu và mana, và dùng số thể lực tự đặt.
- `attack_interval_ms` (`:3692`) không có tốc độ cơ bản. Bản cũ: tốc độ đánh 20, tốc độ thi triển 20, hồi phục khi trúng đòn 6.
- `resistances` (`:2413`) cộng đủ kháng của hệ ở mọi cấp. Bản cũ: giá trị hệ x cấp / 100.
- `attack_rating` (`:2299`) nhân phần trăm cả phần chính xác cộng thẳng.
- `add_exp` (`:3443`) giữ kinh nghiệm dư và lên nhiều cấp liền. Bản cũ đặt kinh nghiệm về 0 khi lên cấp.

## Việc cần làm

Chia task con theo ba nhóm trên: trang bị, độ bền, chỉ số. Với mỗi điểm, đối chiếu hàm gốc rồi sửa.

Hàm gốc: `KItemList::EnoughAttrib` `0x080775d0`, `KItem::Abrade` `0x08070380`, `KPlayer::SetNpcPhysicsDamage` `0x080c38a0`, `KPlayer::SetBaseSpeedAndRadius` `0x080bf6a0`, `KNpc::ProcessState` `0x0809f6f0`. Mã giả ở `re/dump/src/KItemList.c`, `KItem.c` và `KPlayer_exp.c`.

## Hoàn thành khi

- [ ] Kiểm tra đủ điều kiện mặc đồ mà dữ liệu có: sức mạnh, thân pháp, thể chất, nội công, cấp, ngũ hành, giới tính, môn phái.
- [ ] Tỷ lệ mòn đọc từ `abraderate.ini`.
- [ ] Mỗi điểm lệch được sửa kèm test, hoặc được ghi là đúng bản gốc trong `RE.md`.
- [ ] Mọi task con đã `done`.

## Ngoài phạm vi

Sát thương của kỹ năng, thuộc epic `i4jf`.
