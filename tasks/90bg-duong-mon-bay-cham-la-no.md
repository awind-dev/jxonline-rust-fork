---
status: done
type: task
priority: 1
parent: 7a4k
deps: [afwf]
owner: hukadev
---

# [Kỹ năng] Bẫy Đường Môn nằm trên đất và chạm là nổ

## Bối cảnh

Bẫy có `MoveKind = 0`, nên lệnh `attack` không đưa chúng vào hệ thống đạn mà gây sát thương ngay. Lệnh `cast` coi chúng như skill hỗ trợ. Bẫy trong bản gốc là đạn đứng yên tại chân người đánh (`SKILL_MF_AtFirer` trong `KSkill::CastMissles` `0x081039e0`). Thiết kế chung ở epic `7a4k`.

| Bẫy | Thời gian | Nổ thành |
|---|---|---|
| 303 | 540 tick | 304 |
| 345 | 540 tick | 346 |
| 347 | 540 tick | 348 |
| 349 | 540 tick | 350 |
| 351 | 1080 tick | 352 |

## Việc cần làm

- `cast <bẫy>` đặt bẫy tại vị trí người đánh trên server, không cần mục tiêu. Kiểm tra như `attack`: còn sống, choáng, trạng thái chiến đấu, cấp skill, ngựa, vũ khí, mana, nhịp ra chiêu. Mẫu có sẵn: nhánh skill vòng tròn trong lệnh `cast`.
- `attack <quái> <bẫy>` cũng chỉ đặt bẫy, không gây sát thương trực tiếp.
- Client: phím skill gửi `cast` cho năm bẫy, không chọn mục tiêu và không chạy tới quái.
- Quái sống trong 2 ô: gây sát thương cho mọi quái trong 2 ô, gọi skill nổ một lần ở cấp 1 (`EventSkillLevel = 1`), rồi biến mất. Quái đứng sẵn trong 2 ô làm bẫy nổ ngay.
- Hết giờ: biến mất, không nổ.
- Đưa năm bẫy và 304, 346, 348, 350, 352 vào danh sách skill do server vẽ. Hình bẫy lặp đến khi có `mend`, bỏ mức tối đa 3,2 giây.
- Người vào map nhận `mnew` của mọi bẫy còn trên đất, với `life` là số tick còn lại.

Vị trí: `bins/gameserver/src/listen/commands.rs` (`cast`, `attack`, `enter`, đổi map), `bins/gameserver/src/listen/combat_tick.rs`, `bins/client/src/main.rs`, `bins/client/src/jx_features.rs`.

## Hoàn thành khi

- [x] Test: đặt 351 khi không có quái, bẫy còn ở tick 1079, mất sau tick 1080 và không có 352.
- [x] Test: quái vào trong 2 ô làm nổ đúng một lần, và 352 có 16 đạn.
- [x] Test: thiếu mana, đang choáng hoặc ở vùng an toàn thì không đặt được và không mất mana.
- [x] Test: hai bẫy của cùng một người cùng tồn tại.
- [x] Test: người đặt thoát thì bẫy mất, không nổ.
- [x] Trong game: cả năm bẫy đúng như bảng.
- [x] Test server: người vào map sau nhận bẫy còn trên đất. Chưa thử trong game bằng máy thứ hai.
- [x] `cargo test -p gameserver` và `cargo test -p client` không có lỗi mới (5 và 3 test đã lỗi sẵn, ghi trong PR).

## Ngoài phạm vi

Bẫy nổ khi người chơi khác chạm (PK).
