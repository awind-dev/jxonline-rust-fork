---
status: done
type: epic
priority: 2
parent: 0uix
deps: []
owner: hukadev
---

# [Kỹ năng] Đường Môn: skill đánh và bẫy đến 9x theo bản gốc (V1)

## Bối cảnh

Người chơi Đường Môn và người đứng gần phải thấy đúng những gì server tính. Hiện nay hai bên lệch nhau, và cả hai lệch với bản gốc:

| Skill | Hiện trạng trên `main` tại `a0e16f618` |
|---|---|
| 342, 341 | Client uốn 5 phi tiêu cho tụ lại ở mục tiêu. Server cho bay thẳng, không quay về. |
| 339 | Server cho xuyên, client dừng hình ở mục tiêu. |
| 351 và các bẫy khác | Lệnh `attack` chỉ đưa missile có `MoveKind != 0` qua `spawn_skill_missiles`, nên bẫy gây sát thương ngay mà không nằm trên đất. Client chỉ vẽ bẫy tối đa 3,2 giây. |
| 45 | Server coi `MoveKind = 7` là quay về giữa đường. Trong bản gốc, 7 là bay vòng cung. |
| 58 | Client vẽ ít nhất 3 phi đao. Dữ liệu chỉ có 1. |
| 302 | Server chưa đọc `missle_lifetime_v`, và bỏ lần gọi 301 ở tick đầu. |

## Mục tiêu

Mọi skill đánh và bẫy của Đường Môn đến 9x, cùng skill con của chúng, chạy theo `jx_linux_y` và dữ liệu client SHXT 2006. Client vẽ đúng đường bay, chỗ dừng, chỗ trúng và chỗ nổ của server.

- Skill đánh: 45, 54, 58, 249, 341, 302, 339, 342.
- Bẫy: 303, 345, 347, 349, 351.
- Skill con: 227 (của 58), 301 (của 302), 340 (của 339), 304, 346, 348, 350, 352 (của năm bẫy, theo thứ tự).

## Quy tắc chung

### Giá trị `MoveKind`

Lấy từ enum `eMissleMoveKind` trong DWARF của `jx_linux_y`: `0` Stand, `1` Line, `3` Circle, `4` Helix, `5` Follow, **`7` Parabola**, **`100` RollBack**, `101` Toss. `KMissle::StepFly` (`0x0808cbd0`) so sánh trực tiếp với `7` và `0x64`.

`RE.md` Phần 15 và `tick_missiles` đang ghi `7` là RollBack, `6` là Parabola và `100` là nhánh mặc định. Phải sửa cả hai.

- **RollBack** (`KMissle::PrePareFly` `0x0808d470`): khi tuổi đạn đạt `start + (life - start) / 2`, đảo `XFactor`, `YFactor` và hướng, một lần duy nhất.
- **Parabola** (`KSkill::CastExtractiveLineMissle` `0x08106c30`): bay thẳng tới mục tiêu, độ cao theo vòng cung. `HeightSpeed = (khoảng cách / Speed - 1) * Zacc / 2`. Mỗi tick: `Height += HeightSpeed`, `HeightSpeed -= Zacc`, `Z = Height >> 10`. `CheckCollision` (`0x0808ca60`) chỉ xét va chạm khi `1 <= Z <= 20`, và đạn biến mất khi `Z < 1`.

### Hình quạt (`KSkill::CastSpread` `0x08105f00`)

- `Param1` là số bước hướng giữa hai đạn, một vòng có 64 bước. `Param1 = 1` là 5,625 độ. Server đang đổi `Param1` thành độ rồi kẹp ở 0,08 rad: phải bỏ.
- Đạn thứ `i` lệch `(i - ChildSkillNum / 2) * Param1` bước so với hướng tới mục tiêu.

### Vùng tại mục tiêu (`KSkill::CastZone` `0x08107340`)

`MisslesForm = 6` với `ChildSkillNum = n` tạo lưới `n x n`, các đạn cách nhau 32 px, góc đầu lùi `n * 32 / 2` px. `Param1 = 1` chỉ giữ các ô trong hình tròn. Vì vậy vụ nổ của bẫy (`n = 4`) có 16 đạn, không phải 4.

### Va chạm và sự kiện

- `ColVanish = 1`: đạn gây sát thương trong `DmgRange` rồi biến mất ở lần chạm đầu. `ColVanish = 0`: đạn bay tiếp.
- `CollideEvent` chạy một lần cho **mỗi bước va chạm** (`KMissle::DoCollision` `0x0808c670`). Hai quái ở hai ô khác nhau trên đường bay là hai lần.
- `DamageInterval = d`: lần gây sát thương tiếp theo ở tick `t + d + 1`, vì `ProcessCollision` (`0x0808c950`) chặn khi `LoopRate <= NextCalDamageTime`.
- `FlyEvent` chạy khi `(tuổi - start) % FlyEventTime == 0`, gồm cả tick đầu tiên sau `start` (`KMissle::Activate` `0x0808de30`).
- `ByMissle = 1`: skill con sinh ra ở vị trí của đạn.
- `EventSkillLevel` trong bảng là cấp của skill con, trừ khi Lua có `skill_eventskilllevel`. Vì vậy vụ nổ của bẫy và skill 227 ở cấp 1.
- Đạn biến mất và **không** gọi sự kiện khi người đánh thoát, đổi map, đổi phe hoặc đổi chế độ PK (`KMissle::Activate`).

## Hành vi từng skill

Giá trị ở cấp 20 nếu Lua có ghi đè. Các giá trị khác lấy từ `Skills.txt` và `Missles.txt`.

| Skill | Đường bay | Khi trúng | Hết tầm |
|---|---|---|---|
| 45 Tích Lịch Đơn | 1 đạn, vòng cung tới mục tiêu | Gây sát thương phạm vi 3 ô, biến mất, hiện hiệu ứng nổ | Biến mất khi chạm đất |
| 54 Mạn Thiên Hoa Vũ | Vùng đứng yên tại mục tiêu, 39 tick | Phạm vi 3 ô, một lần gây sát thương (`d = 40`) | Hết hình |
| 58 Thiên La Địa Võng | 1 phi đao đuổi mục tiêu, tốc độ 26-28 | Biến mất, gọi 227: 3 phi đao tỏa tròn, mỗi cái dừng ở lần chạm đầu | Biến mất, không gọi 227 |
| 249 Tiểu Lý Phi Đao | Hiện ngay tại mục tiêu, 1 tick | Phạm vi 2 ô, hiện hiệu ứng trúng | - |
| 341 Tán Hoa Tiêu | Quạt 5 đạn, bay ra 16 tick, quay về 16 tick | Xuyên, mỗi quái trúng hiện hiệu ứng. Lượt về trúng lại được | Biến mất ở điểm xuất phát |
| 342 Cửu Cung Phi Tinh | Như 341, tốc độ 28-32, tỏa từ giữa ra (mỗi bậc chậm 2 tick) | Mỗi phi tiêu dừng ở lần chạm đầu và hiện hiệu ứng tại đó | Biến mất ở điểm xuất phát |
| 302 Bạo Vũ Lê Hoa | Đứng yên tại mục tiêu. Thời gian sống 18-36 tick theo `missle_lifetime_v` | Phạm vi 1 ô, `d = 17` | Hết hình |
| 301 (từ 302 cấp 11) | 8 phi đao tỏa tròn từ vị trí 302, ở tick 0 và ở tick 30 nếu 302 sống quá 30 tick | Mỗi phi đao dừng ở lần chạm đầu | Biến mất |
| 339 Nhiếp Hồn Nguyệt Ảnh | 1 đạn thẳng, 16 tick, tốc độ 28-32, không dừng ở mục tiêu | Xuyên. Từ cấp 11, mỗi lần va chạm gọi 340 cùng cấp tại đó | Biến mất, không gọi 340 |
| 340 | Đứng yên, 16 tick | Phạm vi 3 ô, `d = 8` | Hết hình |

### Bẫy

| Bẫy | Nằm trên đất | Nổ thành |
|---|---|---|
| 303 Độc Thích Cốt | 540 tick (30 giây) | 304, 16 tick |
| 345 Hàn Băng Thích | 540 tick | 346, 27 tick |
| 347 Địa Diệm Hỏa | 540 tick | 348, 27 tick |
| 349 Lôi Kích Thuật | 540 tick | 350, 27 tick |
| 351 Loạn Hoàn Kích | 1080 tick (60 giây) | 352, 27 tick |

- Bẫy đặt **tại chân người đánh** (`SKILL_MF_AtFirer`), **không cần mục tiêu**, và nhân vật không tự chạy tới quái.
- Mỗi lần đặt đều kiểm tra như lệnh `attack`: còn sống, không bị choáng, trạng thái chiến đấu, cấp skill, ngựa, vũ khí, mana và nhịp ra chiêu.
- Quái sống vào trong 2 ô: bẫy gây sát thương cho mọi quái trong 2 ô, gọi skill nổ một lần, rồi biến mất.
- Quái đã đứng sẵn trong 2 ô khi đặt: bẫy nổ ngay.
- Hết thời gian mà không ai chạm: bẫy biến mất, không nổ.
- Đặt được nhiều bẫy. `KSkill` không có giới hạn riêng cho bẫy.
- Thời gian nằm trên đất không phụ thuộc vào việc người đánh di chuyển.

## Giao thức

Server là nguồn duy nhất. Với các skill trong danh sách ở Mục tiêu, client không tự tính đường bay từ `pcast`, mà vẽ theo hai dòng:

```text
mnew <mid> <caster> <skill> <lv> <x> <y> <vx> <vy> <move_kind> <delay> <life>
mend <mid> <x> <y> <hit|expire|gone>
```

- `mid` là số duy nhất cho mỗi đạn trong một lần chạy server. `delay` và `life` tính bằng tick 18 FPS, `life` là số tick còn lại.
- `mnew` gửi cho mọi người trong map, gồm cả người đánh. Người vào map nhận `mnew` của mọi bẫy còn trên đất.
- `mend hit` hiện hiệu ứng va chạm. `mend expire` hiện hiệu ứng biến mất nếu có. `mend gone` xóa hình mà không có hiệu ứng.
- Đạn xuyên dùng dòng `mhit` có sẵn cho mỗi quái trúng. Mỗi lần trúng chỉ hiện **một** hiệu ứng, kể cả ở máy người đánh, nơi dòng `hit` cũng đến.
- Skill con cũng có `mnew` riêng. Client không tự sinh skill con cho các skill này.
- `pcast` vẫn điều khiển động tác, âm thanh ra chiêu và hiệu ứng ra chiêu.
- Skill ngoài danh sách giữ cách vẽ hiện tại.

## Công nghệ và lệnh

Rust (workspace Cargo), client Bevy. Không thêm thư viện.

```bash
cargo test -p gameserver
cargo test -p client
cargo build --workspace
```

## Vị trí trong mã

- `bins/gameserver/src/listen/combat_tick.rs`: `spawn_skill_missiles`, `tick_missiles`, `ActiveMissile`.
- `bins/gameserver/src/listen/commands.rs`: lệnh `attack` và `cast`.
- `bins/gameserver/src/player.rs`: `SkillDef::resolved_at_level`, `event_skill_for`, `missle_generate_time`.
- `bins/client/src/jx_features.rs`: `spawn_skill_visuals`, `tick_skill_missiles`.
- `bins/client/src/main.rs`: đọc giao thức và phím dùng skill. `bins/client/src/hud_ui.rs`: `is_self_cast`.
- `RE.md`: Phần 13 và Phần 15.

## Phong cách mã

Hằng số thay cho số trần, và chú thích ghi hàm gốc kèm địa chỉ:

```rust
/// `MISSLE_MMK_RollBack` in `eMissleMoveKind` (`KMissle::StepFly`, `0x0808cbd0`).
const MOVE_ROLL_BACK: i32 = 100;
```

Giá trị skill luôn đọc từ bảng và Lua qua VM, không viết cứng vào mã.

## Kiểm thử

- Unit test của server cho mỗi quy tắc: đạn chạy từng tick qua `tick_missiles` với quái đặt ở vị trí biết trước.
- Test client cho đọc `mnew` và `mend`, và cho vị trí đạn theo thời gian.
- Test cần `data/` tự bỏ qua khi thiếu dữ liệu.
- Thử trong game từng skill trong danh sách, với một quái, với một nhóm quái, và nhìn từ máy thứ hai.

## Giới hạn

- **Luôn làm:** đối chiếu `jx_linux_y` trước khi sửa, chạy test trước khi commit, cập nhật `RE.md`.
- **Hỏi trước:** sửa `Skills.txt`, `Missles.txt` hoặc Lua, dùng dữ liệu từ thư mục server, thêm thư viện, đổi hành vi của skill ngoài danh sách ngoài hai trường hợp ngay dưới đây.
- **Không bao giờ:** viết cứng giá trị Lua vào Rust, thêm skill 120 trở lên, xóa test đang lỗi để qua CI.

Hai thay đổi dùng chung được chấp nhận, vì mã hiện tại sai với bản gốc:

1. `MoveKind = 7` thành vòng cung. Ngoài 45, bảng có 117, 196, 240, 308, 310, 311, 312 và 699 dùng giá trị này.
2. `MoveKind = 100` thành quay về. Ngoài 341 và 342, bảng có 561 và 659 dùng giá trị này.

Các sửa khác về lưới `CastZone`, góc quạt, `DamageInterval`, `FlyEvent` và số lần `CollideEvent` chỉ áp dụng cho skill trong danh sách ở V1.

## Kế hoạch

| Thứ tự | Task | Nội dung | Phụ thuộc |
|---|---|---|---|
| 1 | `6qlt` | `MoveKind` 7 và 100, góc hình quạt | - |
| 2 | `u953` | Nhịp sát thương, sự kiện, lưới vùng, thời gian sống | `6qlt` |
| 3 | `afwf` | `mnew` và `mend`, hình của 339 và 340 | `u953` |
| 4 | `90bg` | Năm bẫy | `afwf` |
| 5 | `e93c` | Hình của 342, 341, 45, 58 | `afwf` |
| 6 | `r5mj` | 54, 249, 302, 301 | `afwf` |

Điểm dừng để người dùng thử trong game: sau `afwf` (339), sau `90bg` (bẫy), và sau `r5mj` (toàn bộ).

| Rủi ro | Cách giảm |
|---|---|
| Vụ nổ 16 đạn và 340 ở mỗi lần va chạm làm sát thương nhóm tăng nhiều | Đúng bản gốc. Ghi con số trước và sau trong PR để người dùng xem. |
| Nhiều dòng `mnew` khi đông người | Chỉ gửi cho người trong cùng map, và chỉ cho skill trong danh sách. |
| Sửa `tick_missiles` làm hỏng phái khác | Quy tắc mới chỉ áp dụng cho skill trong danh sách, và có test cho một skill ngoài danh sách. |

## Hoàn thành khi

- [x] Mọi task con (`6qlt`, `u953`, `afwf`, `90bg`, `e93c`, `r5mj`) đã `done`.
- [x] 342: 5 phi tiêu cách nhau 5,625 độ, không gặp nhau ở mục tiêu, quay về ở giữa đời đạn. Mỗi phi tiêu trúng nhiều nhất một lần rồi mất.
- [x] 341: xuyên qua mọi quái trên đường, và trúng lại quái ở lượt về.
- [x] 339: ba quái thẳng hàng ở ba ô khác nhau đều mất máu. Ở cấp 10 không có 340. Ở cấp 11 có ba lần 340, tại ba chỗ trúng.
- [x] 351: đặt được khi không có quái, nằm trước mặt người đặt 2 ô, nằm đủ 1080 tick, nổ thành 352 với 16 đạn khi quái vào trong 2 ô, và không nổ khi hết giờ.
- [x] 303, 345, 347, 349: như 351, với 540 tick và skill nổ riêng.
- [x] 45 bay vòng cung tới mục tiêu và không quay về.
- [x] 58 có 1 phi đao đuổi mục tiêu, và 227 chỉ xuất hiện khi trúng.
- [x] 302 sống 18 tick ở cấp 1 và 36 tick ở cấp 20. Từ cấp 11, 301 xuất hiện ở tick 0.
- [x] 54, 249 và 340 gây sát thương đúng phạm vi và đúng số lần trong bảng.
- [x] Trong game, hình của đạn và bẫy mất đúng chỗ server báo, ở máy người đánh và máy thứ hai. Người vào map sau thấy bẫy còn trên đất. Đã thử với ba nhân vật trên cùng map: người thứ hai nhận đúng các dòng `mnew` và `mend` như người đánh với 339, 341, 342, 58, và bẫy 303 mất cùng lúc ở hai bên.
- [x] Mỗi lần trúng chỉ hiện một hiệu ứng.
- [x] Bẫy biến mất khi người đặt thoát hoặc đổi map.
- [x] Skill ngoài danh sách không đổi, trừ hai thay đổi dùng chung ở trên.
- [x] `RE.md` ghi đúng giá trị `MoveKind`.
- [x] `cargo test -p gameserver` và `cargo test -p client` không có lỗi mới. Còn 5 test server và 4 test client lỗi, không do epic này.
- [x] Người dùng đã thử trong game và đồng ý.

## Khác bản gốc

Chủ dự án quyết định: cả năm bẫy (303, 345, 347, 349, 351) nằm trước mặt người đặt 2 ô, để bẫy chạm được quái. Bản gốc đặt bẫy dưới chân. Nếu chỗ trước mặt bị chặn, bẫy nằm dưới chân.

## Ngoài phạm vi

- Đạn và bẫy trúng người chơi khác (PK). Vòng va chạm trong `tick_missiles` chỉ xét quái, và lệnh đánh người chơi đi đường riêng. Đường này giữ nguyên.
- Skill bị động, buff và 710 Mê Ảnh Tung (`ReqLevel = 120`).
- Hình mới, và các con số sát thương trong Lua.
- Áp dụng `mnew` và `mend` cho phái khác: để sau, khi cách này đã chạy tốt với Đường Môn.
- Nhiệm vụ Đường Môn, thuộc `bdwa`.
