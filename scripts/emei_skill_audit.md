# Đối chiếu dữ liệu Nga My (#110)

Chỉ so sánh khai báo/bộ ba Lua, không kết luận luật hay sát thương cuối của engine.
∅ = không có kết quả số; cờ declared trong JSON phân biệt thiếu khai báo với Lua trả rỗng.
EXP luyện skill bị loại. Kết quả chiến đấu đã kiểm tra bất biến với hai giá trị fixture tốc độ luyện 1/2.

Tổng 1617 điểm: 1568 trùng, 49 khác.

## Nguồn, quyết định và cách chạy lại

Bộ 6.0: commit `0bfad1cfe9c1a05caaedbcf954b5d972296201b7`, nhánh `chore/dump-emei-scripts-99`, ba file dưới `re/dump/server_6_0/`.
SHXT: ba file tương ứng dưới `data/client/`. Phía 6.0 bắt buộc dùng bản server vì client SHXT không chứa dữ liệu đối chứng của phiên bản 6.0.
Bảng 6.0 lẫn encoding: giữ byte qua Latin-1 khi UTF-8 không hợp lệ; chỉ so sánh khóa/số ASCII, không diễn giải tên/mô tả.
`configall.lua` không có trong bộ dump. Chỉ thay tốc độ luyện EXP bằng fixture 1/2 để kiểm tra tính độc lập; không coi đó là cấu hình server thật.

[Quyết định người dùng](https://github.com/huynq55-v3/jxonline-rust/issues/110#issuecomment-8068618803): giữ SHXT cho mọi chênh lệch mới, ghi nhận khác biệt.
ReqLevel 80 đã được chốt ở #100/#107 và tiếp tục do #107 theo dõi; không mở việc trùng. PR #523 không sửa dữ liệu.
Các nghi ngờ về sát thương 88/91/328/380 và thời gian 86/89/206/207 từ bản tham khảo đã chỉnh sửa không tái hiện trong bộ 6.0 này.

Cần Python >= 3.10 và Lua 5.4. Xuất đúng ba file từ commit trên vào một thư mục riêng, giữ đường dẫn con `settings/` và `script/skill/`:

```sh
git fetch https://github.com/huynq55-v3/jxonline-rust.git chore/dump-emei-scripts-99
# Với mỗi file F: settings/skills.txt, settings/missles.txt, script/skill/emei.lua
# git show 0bfad1cfe9c1a05caaedbcf954b5d972296201b7:re/dump/server_6_0/$F > /tmp/jx110-reference/$F
python3 scripts/audit_emei_skills.py --shxt-root data/client --reference-root /tmp/jx110-reference --json-out /tmp/emei-audit.json --markdown-out /tmp/emei-audit.md
python3 -m unittest discover -s scripts -p 'test_audit_emei_skills.py' -v
```

JSON chứa toàn bộ từng điểm và cờ khai báo. Markdown chứa mọi chênh lệch, từng giá trị epic và toàn bộ thuộc tính Lua. Đầu ra bắt buộc nằm ngoài hai cây dữ liệu nguồn.

## SHA-256 nguồn

| File | SHXT | 6.0 |
|---|---|---|
| settings/skills.txt | b75ea6da8f13a0b2534ad8cbd831775c5dd4485f783c1b3c52fa8db891a1707c | d0184102ec13fbd0671524e01d4c4820b8c931ff124fdafba822946e8fb390d4 |
| settings/missles.txt | 3370cf0b87b75a984d538f4194ef315da5c345511bb685b002c6362021629545 | e1f7ca1d130605d67920f7e83bc9ad9191c2fdda0248a221f7d2aa2759b7eb22 |
| script/skill/emei.lua | 4c77fcff9d9731ee48bedbeca3a1d00d76da3a1b0d08cfd5f26107c5cf645607 | f83443d13ab1bf77267e2affbb93ded5fdbf716755acc21a2291df0c8c399166 |

## Mọi điểm khác

| Skill | Trường | Cấp | SHXT | 6.0 |
|---|---|---|---|---|
| 77 | table.ChildSkillLevel | bảng | 0 | -1 |
| 79 | table.ChildSkillLevel | bảng | 0 | -1 |
| 80 | lua.addskilldamage[380] | 10 | 380,0,36 | 380,0,47 |
| 80 | lua.addskilldamage[380] | 20 | 380,0,75 | 380,0,100 |
| 80 | table.ChildSkillLevel | bảng | 1 | -1 |
| 82 | lua.addskilldamage[331] | 10 | 331,0,36 | 331,0,57 |
| 82 | lua.addskilldamage[331] | 20 | 331,0,76 | 331,0,120 |
| 82 | table.ChildSkillLevel | bảng | 1 | -1 |
| 85 | lua.addskilldamage[328] | 10 | 328,0,28 | 328,0,71 |
| 85 | lua.addskilldamage[328] | 20 | 328,0,60 | 328,0,150 |
| 85 | lua.physicsenhance_p | 10 | 51,0,0 | 63,0,0 |
| 85 | lua.physicsenhance_p | 20 | 75,0,0 | 100,0,0 |
| 85 | table.ChildSkillLevel | bảng | 1 | -1 |
| 86 | child_table.ChildSkillLevel | bảng | 0 | -1 |
| 86 | table.ChildSkillLevel | bảng | 1 | -1 |
| 88 | lua.addskilldamage[328] | 10 | 328,0,33 | 328,0,71 |
| 88 | lua.addskilldamage[328] | 20 | 328,0,70 | 328,0,150 |
| 88 | table.ChildSkillLevel | bảng | 1 | -1 |
| 89 | child_table.ChildSkillLevel | bảng | 0 | -1 |
| 89 | table.ChildSkillLevel | bảng | 1 | -1 |
| 91 | lua.addskilldamage[380] | 10 | 380,0,38 | 380,0,47 |
| 91 | lua.addskilldamage[380] | 20 | 380,0,80 | 380,0,100 |
| 91 | table.ChildSkillLevel | bảng | 1 | -1 |
| 92 | child_table.ChildSkillLevel | bảng | 0 | -1 |
| 92 | table.ChildSkillLevel | bảng | 1 | -1 |
| 93 | table.ChildSkillLevel | bảng | 1 | -1 |
| 206 | table.ChildSkillLevel | bảng | 0 | -1 |
| 207 | table.ChildSkillLevel | bảng | 0 | -1 |
| 243 | table.ChildSkillLevel | bảng | 1 | -1 |
| 252 | table.ChildSkillLevel | bảng | 0 | -1 |
| 282 | child_table.ChildSkillLevel | bảng | 1 | -1 |
| 282 | table.ChildSkillLevel | bảng | 1 | -1 |
| 328 | table.ChildSkillLevel | bảng | 1 | -1 |
| 328 | table.Param1 | bảng | 32 | 22 |
| 328 | table.ReqLevel | bảng | 90 | 80 |
| 329 | table.ChildSkillLevel | bảng | 1 | -1 |
| 329 | table.ReqLevel | bảng | 90 | 80 |
| 331 | lua.colddamage_v | 10 | 204,0,204 | 282,0,282 |
| 331 | lua.colddamage_v | 20 | 420,0,420 | 585,0,585 |
| 331 | table.ChildSkillLevel | bảng | 1 | -1 |
| 331 | table.DoHurt | bảng | 10 | 20 |
| 331 | table.ReqLevel | bảng | 90 | 80 |
| 332 | child_table.ChildSkillLevel | bảng | 0 | -1 |
| 332 | table.ChildSkillLevel | bảng | 1 | -1 |
| 332 | table.ReqLevel | bảng | 90 | 80 |
| 380 | table.ChildSkillLevel | bảng | 1 | -1 |
| 385 | lua.addskilldamage[329] | 10 | 329,0,23 | 329,0,71 |
| 385 | lua.addskilldamage[329] | 20 | 329,0,49 | 329,0,150 |
| 385 | table.ChildSkillLevel | bảng | 1 | -1 |

## Bao phủ từng kỹ năng

| Skill | Số điểm | Trùng | Khác |
|---|---|---|---|
| 77 | 44 | 43 | 1 |
| 79 | 41 | 40 | 1 |
| 80 | 75 | 72 | 3 |
| 82 | 69 | 66 | 3 |
| 85 | 81 | 76 | 5 |
| 86 | 95 | 93 | 2 |
| 88 | 78 | 75 | 3 |
| 89 | 98 | 96 | 2 |
| 91 | 66 | 63 | 3 |
| 92 | 95 | 93 | 2 |
| 93 | 60 | 59 | 1 |
| 206 | 57 | 56 | 1 |
| 207 | 60 | 59 | 1 |
| 243 | 69 | 68 | 1 |
| 252 | 58 | 57 | 1 |
| 282 | 107 | 105 | 2 |
| 328 | 84 | 81 | 3 |
| 329 | 63 | 61 | 2 |
| 331 | 66 | 61 | 5 |
| 332 | 101 | 98 | 3 |
| 380 | 72 | 71 | 1 |
| 385 | 78 | 75 | 3 |

## Từng giá trị của snapshot epic #100

Cột cấp theo thứ tự 1/10/20; 252 có thêm 30. Cấp 0 là bảng, đường cộng dồn riêng ghi cấp 20.
Đây là đối chiếu số liệu; không coi các mô tả luồng BK là đã RE lại.

| Skill | Trường (v1/v2/v3 = 0/1/2) | Cấp | Epic | SHXT | 6.0 | Kết luận |
|---|---|---|---|---|---|---|
| 77 | lua.addphysicsdamage_p[0] | 1,10,20 | 15,109,215 | 15,109,215 | 15,109,215 | trùng |
| 77 | lua.deadlystrikeenhance_p[0] | 1,10,20 | 6,20,36 | 6,20,36 | 6,20,36 | trùng |
| 79 | lua.addcoldmagic_v[0] | 1,10,20 | 15,251,515 | 15,251,515 | 15,251,515 | trùng |
| 80 | lua.colddamage_v[0] | 1,10,20 | 15,138,275 | 15,138,275 | 15,138,275 | trùng |
| 80 | lua.colddamage_v[2] | 1,10,20 | 25,209,415 | 25,209,415 | 25,209,415 | trùng |
| 80 | lua.seriesdamage_p[0] | 1,10,20 | 1,5,10 | 1,5,10 | 1,5,10 | trùng |
| 80 | lua.skill_cost_v[0] | 1,10,20 | 10,10,10 | 10,10,10 | 10,10,10 | trùng |
| 80 | lua.skill_attackradius[0] | 1,10,20 | 320,350,384 | 320,350,384 | 320,350,384 | trùng |
| 80 | lua.missle_speed_v[0] | 1,10,20 | 20,21,24 | 20,21,24 | 20,21,24 | trùng |
| 80 | table.EqtLimit[0] | 0 | -2 | -2 | -2 | trùng |
| 80 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 82 | lua.colddamage_v[0] | 1,10,20 | 35,167,315 | 35,167,315 | 35,167,315 | trùng |
| 82 | lua.colddamage_v[2] | 1,10,20 | 45,236,450 | 45,236,450 | 45,236,450 | trùng |
| 82 | lua.seriesdamage_p[0] | 1,10,20 | 5,16,30 | 5,16,30 | 5,16,30 | trùng |
| 82 | lua.skill_cost_v[0] | 1,10,20 | 25,29,35 | 25,29,35 | 25,29,35 | trùng |
| 82 | lua.skill_attackradius[0] | 1,10,20 | 384,399,416 | 384,399,416 | 384,399,416 | trùng |
| 82 | table.EqtLimit[0] | 0 | -2 | -2 | -2 | trùng |
| 82 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 85 | lua.physicsenhance_p[0] | 1,10,20 | 30,51,75 | 30,51,75 | 30,63,100 | khác 6.0 |
| 85 | lua.colddamage_v[0] | 1,10,20 | 10,43,80 | 10,43,80 | 10,43,80 | trùng |
| 85 | lua.seriesdamage_p[0] | 1,10,20 | 1,5,10 | 1,5,10 | 1,5,10 | trùng |
| 85 | lua.deadlystrike_p[0] | 1,10,20 | 10,14,20 | 10,14,20 | 10,14,20 | trùng |
| 85 | lua.skill_cost_v[0] | 1,10,20 | 25,25,25 | 25,25,25 | 25,25,25 | trùng |
| 85 | lua.skill_attackradius[0] | 1,10,20 | 320,350,384 | 320,350,384 | 320,350,384 | trùng |
| 85 | lua.missle_speed_v[0] | 1,10,20 | 20,21,24 | 20,21,24 | 20,21,24 | trùng |
| 85 | table.EqtLimit[0] | 0 | 0 | 0 | 0 | trùng |
| 85 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 86 | lua.fastwalkrun_p[0] | 1,10,20 | 9,36,66 | 9,36,66 | 9,36,66 | trùng |
| 86 | lua.fastwalkrun_p[1] | 1,10,20 | 18,18,18 | 18,18,18 | 18,18,18 | trùng |
| 88 | lua.physicsenhance_p[0] | 1,10,20 | 80,224,385 | 80,224,385 | 80,224,385 | trùng |
| 88 | lua.colddamage_v[0] | 1,10,20 | 10,138,282 | 10,138,282 | 10,138,282 | trùng |
| 88 | lua.seriesdamage_p[0] | 1,10,20 | 10,28,50 | 10,28,50 | 10,28,50 | trùng |
| 88 | lua.deadlystrike_p[0] | 1,10,20 | 15,33,54 | 15,33,54 | 15,33,54 | trùng |
| 88 | lua.skill_cost_v[0] | 1,10,20 | 30,32,35 | 30,32,35 | 30,32,35 | trùng |
| 88 | lua.skill_attackradius[0] | 1,10,20 | 448,478,512 | 448,478,512 | 448,478,512 | trùng |
| 88 | lua.missle_speed_v[0] | 1,10,20 | 28,29,32 | 28,29,32 | 28,29,32 | trùng |
| 88 | table.EqtLimit[0] | 0 | 0 | 0 | 0 | trùng |
| 88 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 89 | lua.lifereplenish_v[0] | 1,10,20 | 1,7,15 | 1,7,15 | 1,7,15 | trùng |
| 89 | lua.manareplenish_v[0] | 1,10,20 | 1,5,10 | 1,5,10 | 1,5,10 | trùng |
| 91 | lua.colddamage_v[0] | 1,10,20 | 70,409,787 | 70,409,787 | 70,409,787 | trùng |
| 91 | lua.colddamage_v[2] | 1,10,20 | 80,651,1287 | 80,651,1287 | 80,651,1287 | trùng |
| 91 | lua.seriesdamage_p[0] | 1,10,20 | 10,28,50 | 10,28,50 | 10,28,50 | trùng |
| 91 | lua.skill_cost_v[0] | 1,10,20 | 30,44,60 | 30,44,60 | 30,44,60 | trùng |
| 91 | table.AttackRadius[0] | 0 | 400 | 400 | 400 | trùng |
| 91 | table.EqtLimit[0] | 0 | -2 | -2 | -2 | trùng |
| 91 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 92 | lua.lifemax_p[0] | 1,10,20 | 30,75,125 | 30,75,125 | 30,75,125 | trùng |
| 92 | lua.lifemax_p[1] | 1,10,20 | 144,144,144 | 144,144,144 | 144,144,144 | trùng |
| 93 | lua.lifereplenish_v[0] | 1,10,20 | 275,500,750 | 275,500,750 | 275,500,750 | trùng |
| 93 | lua.lifereplenish_v[1] | 1,10,20 | 36,36,36 | 36,36,36 | 36,36,36 | trùng |
| 93 | lua.skill_cost_v[0] | 1,10,20 | 100,100,100 | 100,100,100 | 100,100,100 | trùng |
| 206 | lua.fastwalkrun_p[1] | 1,10,20 | 18,18,18 | 18,18,18 | 18,18,18 | trùng |
| 207 | lua.lifereplenish_v[1] | 1,10,20 | 18,18,18 | 18,18,18 | 18,18,18 | trùng |
| 207 | lua.manareplenish_v[1] | 1,10,20 | 18,18,18 | 18,18,18 | 18,18,18 | trùng |
| 243 | lua.colddamage_v[0] | 1,10,20 | 35,167,315 | 35,167,315 | 35,167,315 | trùng |
| 243 | lua.colddamage_v[2] | 1,10,20 | 45,236,450 | 45,236,450 | 45,236,450 | trùng |
| 243 | lua.seriesdamage_p[0] | 1,10,20 | 5,16,30 | 5,16,30 | 5,16,30 | trùng |
| 243 | lua.skill_cost_v[0] | 1,10,20 | 25,29,35 | 25,29,35 | 25,29,35 | trùng |
| 243 | lua.skill_attackradius[0] | 1,10,20 | 384,399,416 | 384,399,416 | 384,399,416 | trùng |
| 243 | missile.Speed[0] | 0 | 12 | 12 | 12 | trùng |
| 243 | table.EqtLimit[0] | 0 | -2 | -2 | -2 | trùng |
| 243 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 252 | lua.addcoldmagic_v[0] | 1,10,20,30 | 30,118,216,315 | 30,118,216,315 | 30,118,216,315 | trùng |
| 252 | lua.addcolddamage_v[0] | 1,10,20,30 | 70,146,230,315 | 70,146,230,315 | 70,146,230,315 | trùng |
| 252 | lua.attackspeed_v[0] | 1,10,20,30 | 12,28,46,65 | 12,28,46,65 | 12,28,46,65 | trùng |
| 252 | lua.castspeed_v[0] | 1,10,20,30 | 12,28,46,65 | 12,28,46,65 | 12,28,46,65 | trùng |
| 252 | lua.coldenhance_p[0] | 1,10,20,30 | 8,17,27,37 | 8,17,27,37 | 8,17,27,37 | trùng |
| 282 | lua.fasthitrecover_v[0] | 1,10,20 | 1,10,20 | 1,10,20 | 1,10,20 | trùng |
| 282 | lua.freezetimereduce_p[0] | 1,10,20 | 1,14,30 | 1,14,30 | 1,14,30 | trùng |
| 282 | lua.poisontimereduce_p[0] | 1,10,20 | 1,14,30 | 1,14,30 | 1,14,30 | trùng |
| 282 | lua.stuntimereduce_p[0] | 1,10,20 | 1,14,30 | 1,14,30 | 1,14,30 | trùng |
| 282 | lua.fatallystrikeres_p[0] | 1,10,20 | 1,10,20 | 1,10,20 | 1,10,20 | trùng |
| 328 | lua.physicsenhance_p[0] | 1,10,20 | 10,67,237 | 10,67,237 | 10,67,237 | trùng |
| 328 | lua.colddamage_v[0] | 1,10,20 | 10,57,111 | 10,57,111 | 10,57,111 | trùng |
| 328 | lua.seriesdamage_p[0] | 1,10,20 | 20,20,60 | 20,20,60 | 20,20,60 | trùng |
| 328 | lua.deadlystrike_p[0] | 1,10,20 | 10,30,54 | 10,30,54 | 10,30,54 | trùng |
| 328 | lua.skill_cost_v[0] | 1,10,20 | 35,35,35 | 35,35,35 | 35,35,35 | trùng |
| 328 | lua.skill_attackradius[0] | 1,10,20 | 448,478,512 | 448,478,512 | 448,478,512 | trùng |
| 328 | lua.missle_speed_v[0] | 1,10,20 | 28,29,32 | 28,29,32 | 28,29,32 | trùng |
| 328 | table.EqtLimit[0] | 0 | 0 | 0 | 0 | trùng |
| 328 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 329 | lua.physicsenhance_p[0] | 1,10,20 | 30,85,148 | 30,85,148 | 30,85,148 | trùng |
| 329 | lua.seriesdamage_p[0] | 1,10,20 | 20,38,60 | 20,38,60 | 20,38,60 | trùng |
| 329 | lua.deadlystrike_p[0] | 1,10,20 | 10,14,20 | 10,14,20 | 10,14,20 | trùng |
| 329 | table.AttackRadius[0] | 0 | 400 | 400 | 400 | trùng |
| 329 | table.EqtLimit[0] | 0 | -2 | -2 | -2 | trùng |
| 329 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 331 | lua.colddamage_v[0] | 1,10,20 | 10,204,420 | 10,204,420 | 10,282,585 | khác 6.0 |
| 331 | lua.seriesdamage_p[0] | 1,10,20 | 20,38,60 | 20,38,60 | 20,38,60 | trùng |
| 331 | lua.missle_speed_v[0] | 1,10,20 | 24,25,28 | 24,25,28 | 24,25,28 | trùng |
| 331 | table.AttackRadius[0] | 0 | 400 | 400 | 400 | trùng |
| 331 | table.EqtLimit[0] | 0 | -2 | -2 | -2 | trùng |
| 331 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 332 | lua.lifereplenish_v[0] | 1,10,20 | 1,7,15 | 1,7,15 | 1,7,15 | trùng |
| 332 | lua.manareplenish_v[0] | 1,10,20 | 1,5,10 | 1,5,10 | 1,5,10 | trùng |
| 332 | lua.allres_p[0] | 1,10,20 | 1,19,40 | 1,19,40 | 1,19,40 | trùng |
| 380 | lua.colddamage_v[0] | 1,10,20 | 20,232,770 | 20,232,770 | 20,232,770 | trùng |
| 380 | lua.colddamage_v[2] | 1,10,20 | 30,267,1000 | 30,267,1000 | 30,267,1000 | trùng |
| 380 | lua.seriesdamage_p[0] | 1,10,20 | 20,20,60 | 20,20,60 | 20,20,60 | trùng |
| 380 | lua.skill_cost_v[0] | 1,10,20 | 30,46,65 | 30,46,65 | 30,46,65 | trùng |
| 380 | table.AttackRadius[0] | 0 | 400 | 400 | 400 | trùng |
| 380 | table.EqtLimit[0] | 0 | -2 | -2 | -2 | trùng |
| 380 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 385 | lua.physicsenhance_p[0] | 1,10,20 | 40,103,175 | 40,103,175 | 40,103,175 | trùng |
| 385 | lua.colddamage_v[0] | 1,10,20 | 10,62,120 | 10,62,120 | 10,62,120 | trùng |
| 385 | lua.seriesdamage_p[0] | 1,10,20 | 5,16,30 | 5,16,30 | 5,16,30 | trùng |
| 385 | lua.deadlystrike_p[0] | 1,10,20 | 10,19,30 | 10,19,30 | 10,19,30 | trùng |
| 385 | lua.skill_cost_v[0] | 1,10,20 | 20,20,20 | 20,20,20 | 20,20,20 | trùng |
| 385 | lua.skill_attackradius[0] | 1,10,20 | 384,414,448 | 384,414,448 | 384,414,448 | trùng |
| 385 | lua.missle_speed_v[0] | 1,10,20 | 24,25,28 | 24,25,28 | 24,25,28 | trùng |
| 385 | table.EqtLimit[0] | 0 | 0 | 0 | 0 | trùng |
| 385 | table.IsUseAR[0] | 0 | 0 | 0 | 0 | trùng |
| 80 | lua.addskilldamage[380][2] | 20 | 75 | 75 | 100 | khác 6.0 |
| 80 | lua.addskilldamage[91][2] | 20 | 35 | 35 | 35 | trùng |
| 82 | lua.addskilldamage[331][2] | 20 | 76 | 76 | 120 | khác 6.0 |
| 85 | lua.addskilldamage[328][2] | 20 | 60 | 60 | 150 | khác 6.0 |
| 85 | lua.addskilldamage[88][2] | 20 | 35 | 35 | 35 | trùng |
| 88 | lua.addskilldamage[328][2] | 20 | 70 | 70 | 150 | khác 6.0 |
| 385 | lua.addskilldamage[329][2] | 20 | 49 | 49 | 150 | khác 6.0 |
| 91 | lua.addskilldamage[380][2] | 20 | 80 | 80 | 100 | khác 6.0 |

## Toàn bộ thuộc tính Lua trong phạm vi

| Skill | Thuộc tính | Cấp: bộ ba SHXT | 6.0 |
|---|---|---|---|
| 77 | lua.addphysicsdamage_p | 1: 15,-1,0 / 10: 109,-1,0 / 20: 215,-1,0 | trùng SHXT |
| 77 | lua.deadlystrikeenhance_p | 1: 6,-1,0 / 10: 20,-1,0 / 20: 36,-1,0 | trùng SHXT |
| 79 | lua.addcoldmagic_v | 1: 15,-1,0 / 10: 251,-1,0 / 20: 515,-1,0 | trùng SHXT |
| 80 | lua.addskilldamage[380] | 1: 380,0,1 / 10: 380,0,36 / 20: 380,0,75 | 1: 380,0,1 / 10: 380,0,47 / 20: 380,0,100 |
| 80 | lua.addskilldamage[91] | 1: 91,0,1 / 10: 91,0,17 / 20: 91,0,35 | trùng SHXT |
| 80 | lua.colddamage_v | 1: 15,0,25 / 10: 138,0,209 / 20: 275,0,415 | trùng SHXT |
| 80 | lua.missle_speed_v | 1: 20,0,0 / 10: 21,0,0 / 20: 24,0,0 | trùng SHXT |
| 80 | lua.seriesdamage_p | 1: 1,0,0 / 10: 5,0,0 / 20: 10,0,0 | trùng SHXT |
| 80 | lua.skill_attackradius | 1: 320,0,0 / 10: 350,0,0 / 20: 384,0,0 | trùng SHXT |
| 80 | lua.skill_cost_v | 1: 10,0,0 / 10: 10,0,0 / 20: 10,0,0 | trùng SHXT |
| 82 | lua.addskilldamage[331] | 1: 331,0,1 / 10: 331,0,36 / 20: 331,0,76 | 1: 331,0,1 / 10: 331,0,57 / 20: 331,0,120 |
| 82 | lua.colddamage_v | 1: 35,0,45 / 10: 167,0,236 / 20: 315,0,450 | trùng SHXT |
| 82 | lua.seriesdamage_p | 1: 5,0,0 / 10: 16,0,0 / 20: 30,0,0 | trùng SHXT |
| 82 | lua.skill_attackradius | 1: 384,0,0 / 10: 399,0,0 / 20: 416,0,0 | trùng SHXT |
| 82 | lua.skill_cost_v | 1: 25,0,0 / 10: 29,0,0 / 20: 35,0,0 | trùng SHXT |
| 85 | lua.addskilldamage[328] | 1: 328,0,1 / 10: 328,0,28 / 20: 328,0,60 | 1: 328,0,1 / 10: 328,0,71 / 20: 328,0,150 |
| 85 | lua.addskilldamage[88] | 1: 88,0,1 / 10: 88,0,17 / 20: 88,0,35 | trùng SHXT |
| 85 | lua.colddamage_v | 1: 10,0,10 / 10: 43,0,43 / 20: 80,0,80 | trùng SHXT |
| 85 | lua.deadlystrike_p | 1: 10,0,0 / 10: 14,0,0 / 20: 20,0,0 | trùng SHXT |
| 85 | lua.missle_speed_v | 1: 20,0,0 / 10: 21,0,0 / 20: 24,0,0 | trùng SHXT |
| 85 | lua.physicsenhance_p | 1: 30,0,0 / 10: 51,0,0 / 20: 75,0,0 | 1: 30,0,0 / 10: 63,0,0 / 20: 100,0,0 |
| 85 | lua.seriesdamage_p | 1: 1,0,0 / 10: 5,0,0 / 20: 10,0,0 | trùng SHXT |
| 85 | lua.skill_attackradius | 1: 320,0,0 / 10: 350,0,0 / 20: 384,0,0 | trùng SHXT |
| 85 | lua.skill_cost_v | 1: 25,0,0 / 10: 25,0,0 / 20: 25,0,0 | trùng SHXT |
| 86 | lua.fastwalkrun_p | 1: 9,18,0 / 10: 36,18,0 / 20: 66,18,0 | trùng SHXT |
| 88 | lua.addskilldamage[328] | 1: 328,0,1 / 10: 328,0,33 / 20: 328,0,70 | 1: 328,0,1 / 10: 328,0,71 / 20: 328,0,150 |
| 88 | lua.colddamage_v | 1: 10,0,10 / 10: 138,0,138 / 20: 282,0,282 | trùng SHXT |
| 88 | lua.deadlystrike_p | 1: 15,0,0 / 10: 33,0,0 / 20: 54,0,0 | trùng SHXT |
| 88 | lua.missle_speed_v | 1: 28,0,0 / 10: 29,0,0 / 20: 32,0,0 | trùng SHXT |
| 88 | lua.physicsenhance_p | 1: 80,0,0 / 10: 224,0,0 / 20: 385,0,0 | trùng SHXT |
| 88 | lua.seriesdamage_p | 1: 10,0,0 / 10: 28,0,0 / 20: 50,0,0 | trùng SHXT |
| 88 | lua.skill_attackradius | 1: 448,0,0 / 10: 478,0,0 / 20: 512,0,0 | trùng SHXT |
| 88 | lua.skill_cost_v | 1: 30,0,0 / 10: 32,0,0 / 20: 35,0,0 | trùng SHXT |
| 89 | lua.lifereplenish_v | 1: 1,18,0 / 10: 7,18,0 / 20: 15,18,0 | trùng SHXT |
| 89 | lua.manareplenish_v | 1: 1,18,0 / 10: 5,18,0 / 20: 10,18,0 | trùng SHXT |
| 91 | lua.addskilldamage[380] | 1: 380,0,1 / 10: 380,0,38 / 20: 380,0,80 | 1: 380,0,1 / 10: 380,0,47 / 20: 380,0,100 |
| 91 | lua.colddamage_v | 1: 70,0,80 / 10: 409,0,651 / 20: 787,0,1287 | trùng SHXT |
| 91 | lua.seriesdamage_p | 1: 10,0,0 / 10: 28,0,0 / 20: 50,0,0 | trùng SHXT |
| 91 | lua.skill_cost_v | 1: 30,0,0 / 10: 44,0,0 / 20: 60,0,0 | trùng SHXT |
| 92 | lua.lifemax_p | 1: 30,144,0 / 10: 75,144,0 / 20: 125,144,0 | trùng SHXT |
| 93 | lua.lifereplenish_v | 1: 275,36,0 / 10: 500,36,0 / 20: 750,36,0 | trùng SHXT |
| 93 | lua.skill_cost_v | 1: 100,0,0 / 10: 100,0,0 / 20: 100,0,0 | trùng SHXT |
| 206 | lua.fastwalkrun_p | 1: 9,18,0 / 10: 36,18,0 / 20: 66,18,0 | trùng SHXT |
| 207 | lua.lifereplenish_v | 1: 1,18,0 / 10: 7,18,0 / 20: 15,18,0 | trùng SHXT |
| 207 | lua.manareplenish_v | 1: 1,18,0 / 10: 5,18,0 / 20: 10,18,0 | trùng SHXT |
| 243 | lua.colddamage_v | 1: 35,0,45 / 10: 167,0,236 / 20: 315,0,450 | trùng SHXT |
| 243 | lua.physicsdamage_v | 1: ∅ / 10: ∅ / 20: ∅ | trùng SHXT |
| 243 | lua.seriesdamage_p | 1: 5,0,0 / 10: 16,0,0 / 20: 30,0,0 | trùng SHXT |
| 243 | lua.skill_attackradius | 1: 384,0,0 / 10: 399,0,0 / 20: 416,0,0 | trùng SHXT |
| 243 | lua.skill_cost_v | 1: 25,0,0 / 10: 29,0,0 / 20: 35,0,0 | trùng SHXT |
| 252 | lua.addcolddamage_v | 1: 70,-1,0 / 10: 146,-1,0 / 20: 230,-1,0 / 30: 315,-1,0 | trùng SHXT |
| 252 | lua.addcoldmagic_v | 1: 30,-1,0 / 10: 118,-1,0 / 20: 216,-1,0 / 30: 315,-1,0 | trùng SHXT |
| 252 | lua.attackspeed_v | 1: 12,-1,0 / 10: 28,-1,0 / 20: 46,-1,0 / 30: 65,-1,0 | trùng SHXT |
| 252 | lua.castspeed_v | 1: 12,-1,0 / 10: 28,-1,0 / 20: 46,-1,0 / 30: 65,-1,0 | trùng SHXT |
| 252 | lua.coldenhance_p | 1: 8,-1,0 / 10: 17,-1,0 / 20: 27,-1,0 / 30: 37,-1,0 | trùng SHXT |
| 282 | lua.fasthitrecover_v | 1: 1,18,0 / 10: 10,18,0 / 20: 20,18,0 | trùng SHXT |
| 282 | lua.fatallystrikeres_p | 1: 1,18,0 / 10: 10,18,0 / 20: 20,18,0 | trùng SHXT |
| 282 | lua.freezetimereduce_p | 1: 1,18,0 / 10: 14,18,0 / 20: 30,18,0 | trùng SHXT |
| 282 | lua.poisontimereduce_p | 1: 1,18,0 / 10: 14,18,0 / 20: 30,18,0 | trùng SHXT |
| 282 | lua.stuntimereduce_p | 1: 1,18,0 / 10: 14,18,0 / 20: 30,18,0 | trùng SHXT |
| 328 | lua.colddamage_v | 1: 10,0,10 / 10: 57,0,57 / 20: 111,0,111 | trùng SHXT |
| 328 | lua.deadlystrike_p | 1: 10,0,0 / 10: 30,0,0 / 20: 54,0,0 | trùng SHXT |
| 328 | lua.missle_speed_v | 1: 28,0,0 / 10: 29,0,0 / 20: 32,0,0 | trùng SHXT |
| 328 | lua.physicsenhance_p | 1: 10,0,0 / 10: 67,0,0 / 20: 237,0,0 | trùng SHXT |
| 328 | lua.seriesdamage_p | 1: 20,0,0 / 10: 20,0,0 / 20: 60,0,0 | trùng SHXT |
| 328 | lua.skill_attackradius | 1: 448,0,0 / 10: 478,0,0 / 20: 512,0,0 | trùng SHXT |
| 328 | lua.skill_cost_v | 1: 35,0,0 / 10: 35,0,0 / 20: 35,0,0 | trùng SHXT |
| 328 | lua.skill_eventskilllevel | 1: 1,0,0 / 10: 10,0,0 / 20: 20,0,0 | trùng SHXT |
| 328 | lua.skill_showevent | 1: 0,0,0 / 10: 0,0,0 / 20: 1,0,0 | trùng SHXT |
| 328 | lua.skill_startevent | 1: 0,0,329 / 10: 0,0,329 / 20: 1,0,329 | trùng SHXT |
| 329 | lua.deadlystrike_p | 1: 10,0,0 / 10: 14,0,0 / 20: 20,0,0 | trùng SHXT |
| 329 | lua.physicsenhance_p | 1: 30,0,0 / 10: 85,0,0 / 20: 148,0,0 | trùng SHXT |
| 329 | lua.seriesdamage_p | 1: 20,0,0 / 10: 38,0,0 / 20: 60,0,0 | trùng SHXT |
| 331 | lua.colddamage_v | 1: 10,0,10 / 10: 204,0,204 / 20: 420,0,420 | 1: 10,0,10 / 10: 282,0,282 / 20: 585,0,585 |
| 331 | lua.missle_speed_v | 1: 24,0,0 / 10: 25,0,0 / 20: 28,0,0 | trùng SHXT |
| 331 | lua.seriesdamage_p | 1: 20,0,0 / 10: 38,0,0 / 20: 60,0,0 | trùng SHXT |
| 331 | lua.skill_misslenum_v | 1: 1,0,0 / 10: 1,0,0 / 20: 3,0,0 | trùng SHXT |
| 332 | lua.allres_p | 1: 1,18,0 / 10: 19,18,0 / 20: 40,18,0 | trùng SHXT |
| 332 | lua.lifereplenish_v | 1: 1,18,0 / 10: 7,18,0 / 20: 15,18,0 | trùng SHXT |
| 332 | lua.manareplenish_v | 1: 1,18,0 / 10: 5,18,0 / 20: 10,18,0 | trùng SHXT |
| 380 | lua.colddamage_v | 1: 20,0,30 / 10: 232,0,267 / 20: 770,0,1000 | trùng SHXT |
| 380 | lua.seriesdamage_p | 1: 20,0,0 / 10: 20,0,0 / 20: 60,0,0 | trùng SHXT |
| 380 | lua.skill_cost_v | 1: 30,0,0 / 10: 46,0,0 / 20: 65,0,0 | trùng SHXT |
| 380 | lua.skill_eventskilllevel | 1: 1,0,0 / 10: 10,0,0 / 20: 20,0,0 | trùng SHXT |
| 380 | lua.skill_showevent | 1: 0,0,0 / 10: 0,0,0 / 20: 1,0,0 | trùng SHXT |
| 380 | lua.skill_startevent | 1: 0,0,331 / 10: 0,0,331 / 20: 1,0,331 | trùng SHXT |
| 385 | lua.addskilldamage[329] | 1: 329,0,1 / 10: 329,0,23 / 20: 329,0,49 | 1: 329,0,1 / 10: 329,0,71 / 20: 329,0,150 |
| 385 | lua.colddamage_v | 1: 10,0,10 / 10: 62,0,62 / 20: 120,0,120 | trùng SHXT |
| 385 | lua.deadlystrike_p | 1: 10,0,0 / 10: 19,0,0 / 20: 30,0,0 | trùng SHXT |
| 385 | lua.missle_speed_v | 1: 24,0,0 / 10: 25,0,0 / 20: 28,0,0 | trùng SHXT |
| 385 | lua.physicsenhance_p | 1: 40,0,0 / 10: 103,0,0 / 20: 175,0,0 | trùng SHXT |
| 385 | lua.seriesdamage_p | 1: 5,0,0 / 10: 16,0,0 / 20: 30,0,0 | trùng SHXT |
| 385 | lua.skill_attackradius | 1: 384,0,0 / 10: 414,0,0 / 20: 448,0,0 | trùng SHXT |
| 385 | lua.skill_cost_v | 1: 20,0,0 / 10: 20,0,0 / 20: 20,0,0 | trùng SHXT |
