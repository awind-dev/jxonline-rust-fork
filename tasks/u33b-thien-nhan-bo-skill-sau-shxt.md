---
status: done
type: task
priority: 2
parent: yveq
deps: []
owner: cnitluan09
---

# [Kỹ năng] Thiên Nhẫn: bỏ skill sau SHXT (715)

## Bối cảnh

Trong `bins/gameserver/src/player.rs`, danh sách kỹ năng môn phái Thiên Nhẫn (`"天忍教" | "tianren" | "thiennhan"`) vẫn còn chứa `715` (kỹ năng cấp 120, ngoài phạm vi SHXT).

## Việc cần làm

- Bỏ `715` khỏi danh sách kỹ năng Thiên Nhẫn tại `bins/gameserver/src/player.rs`.
- Kiểm tra không còn script/lệnh/test nào tự dạy hoặc mở khóa `715` cho người chơi Thiên Nhẫn (bao gồm Thẻ Admin nếu có).
- Thêm test xác nhận danh sách Thiên Nhẫn chỉ gồm kỹ năng đến 9x + Khinh Công `210`.

## Hoàn thành khi

- [x] Không còn `715` trong danh sách kỹ năng Thiên Nhẫn.
- [x] Có test xác nhận, `cargo test -p gameserver` đạt (215 test, 0 lỗi).

## Triển khai và kiểm chứng

- `sect_skill_list` của cả ba tên Thiên Nhẫn chỉ còn 18 kỹ năng: đến 9x và Khinh Công `210`.
- Thẻ Admin không hiện lựa chọn 120 cho Thiên Nhẫn, không cấp nó qua mở khóa toàn bộ, và từ chối cả callback 120 cũ sau khi đổi phái.
- Sau khi đồng bộ dữ liệu, chạy `python3 scripts/sync_tianren_shxt.py data/server`;
  dùng `--check` để kiểm tra mà không ghi. Script không sửa `settings/` và không sửa phái khác.
- Các script runtime có đường cấp `715` được xử lý:
  - `script/global/skills_table.lua`: `add_tr(90)` và `tbAllSkill.tianren[9]`/`HoTroSkill`.
  - `script/gmscript.lua`: hai danh sách kỹ năng Thiên Nhẫn.
  - `script/global/general/lenhbaitanthu.lua` và `script/global/gm/gmroleitem1.lua`: danh sách cấp kỹ năng.
  - `script/global/general/thunghiem/kynangmonphai.lua`: danh sách 120 để trống cho Thiên Nhẫn.
  - `script/tagnewplayer/skillid.lua` và `script/misc/daiyitoushi/toushi_head.lua`: danh sách 120 để trống cho Thiên Nhẫn.
  - `script/task/lv120skill/item/lv120skillbook.lua`: từ chối Thiên Nhẫn trước khi học hoặc tiêu thụ sách.
- Đã đối chiếu `script/global/skills_table.lua` phía client SHXT 2006: `add_tr` không có `715`.
  Cần đọc bản server của các file trên vì runtime 6.0 có thêm đường cấp không có trong client.
- Các tham chiếu còn lại trong dữ liệu là mã NPC/vật phẩm, metadata 120 và các đường nâng cấp yêu cầu đã học;
  không xóa định nghĩa hoặc kỹ năng của nhân vật đã lưu. Không thay thuật toán học kỹ năng hay Lua VM.
- Test hồi quy độc lập dữ liệu kiểm tra ba tên môn phái, menu/cấp 9x/mở khóa của Thẻ Admin,
  callback cũ, lệnh `addskill` khi chưa học, và việc cấp 120 của phái khác vẫn như trước.
- Test Lua VM trên script client SHXT gốc và dữ liệu runtime kiểm tra `add_tr(90)`, `HoTroSkill` khi có và sách nhiệm vụ 120. Thiết lập biến task tạm `20 = 391` cho nhánh khôi phục kỹ năng của SHXT.
- Test Python kiểm tra các dạng bản vá, BOM/CRLF, chạy lại không đổi, `--check`,
  và từ chối dạng dữ liệu lạ trước khi ghi. Bao gồm trường hợp lệnh/phần tử khác nằm cùng dòng với `715`, khai báo `main` trong comment và điều kiện từ chối sách nằm sai vị trí.

Kết quả kiểm chứng cuối:

- `cargo test -p gameserver`: 215 test đạt, 0 lỗi, không bỏ qua test.
- `python3 -m unittest discover -s scripts -p 'test_sync_tianren_shxt.py'`: 7 test đạt.
- `python3 scripts/sync_tianren_shxt.py data/server --check`: 0 file cần sửa.
- `git diff --check`: đạt.

## Ngoài phạm vi

Không xóa `715` khỏi bảng dữ liệu gốc `data/`.
