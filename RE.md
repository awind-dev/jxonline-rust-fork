# RE.md — Tài liệu Reverse Engineering `jx_linux_y` (6.0 Bạch Kim)

Tài liệu chung ghi lại binary server C++ **`~/jxser_6_bachkim/server1/jx_linux_y`** (bản **6.0 Bạch Kim**, **không bị pack, không bị strip, đầy đủ `debug_info` DWARF & 8.054 hàm gốc C++**), dùng làm nguồn đối chiếu RE duy nhất khi phát triển `jxonline-rust`.

---

## Thông tin binary & cách tra cứu

- [re/dump/jx_linux_y](re/dump/jx_linux_y) (`31 MB`, `ELF 32-bit LSB executable, Intel 80386, with debug_info, not stripped`).
- [re/dump/core_functions.txt](re/dump/core_functions.txt) — toàn bộ **8.054 hàm gốc (`STT_FUNC`)** trích từ `.symtab` (`địa_chỉ\tkích_thước\ttên_mangled`).
- [re/dump/lua_functions.txt](re/dump/lua_functions.txt) — toàn bộ **1.244 hàm Lua API (`TLua_Funcs`)** mà binary hỗ trợ (`địa_chỉ\ttên_lua\ttên_mangled`).
- [re/dump/src/INDEX.md](re/dump/src/INDEX.md) — các file pseudocode C đã decompile sẵn bằng REA/Ghidra 12.2 (`KNpcSet.c`, `KPlayerPK.c`, `KNpcDeathCalcExp.c`, `KNpc_combat.c`...), ưu tiên đọc trước khi mở lại Ghidra.
- Nguồn gốc trích xuất: `~/jxser_6_bachkim` (copy từ `/home/jxser_6_bachkim` trong VM `1ClickVMFull QLSV2.0.1`).
- Mở bằng **REA / Ghidra 12.2**: mở trực tiếp file ELF `/home/serenity/jxonline-rust/re/dump/jx_linux_y` (Ghidra tự đọc full DWARF struct/field/prototype).

---

## Phần 1 — Danh sách các hàm Core C++ gốc chủ chốt (trích từ `core_functions.txt`)

Đối chiếu từ **8.054 hàm gốc** trong [core_functions.txt](re/dump/core_functions.txt) với nhánh **`main`** hiện tại của `jxonline-rust`:
- **`✅ Có`**: Đã có cài đặt tương đương hoạt động trong `bins/gameserver/src/`.
- **`🟡 Một phần`**: Đã có phiên bản rút gọn/chưa đủ hết logic gốc (hoặc đang nằm trên nhánh PR chưa merge).
- **`❌ Chưa có`**: Chưa triển khai trong `jxonline-rust`.

**Thống kê nhanh (81 hàm chủ chốt / 12 lớp):** `✅ Có`: **54** · `🟡 Một phần`: **18** · `❌ Chưa có`: **9**.

### 1.1 `KNpcSet` (6 hàm) — Quản lý NPC & ma trận quan hệ PK

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KNpcSet::Add(8 int, NPCKIND)` | `0x080b5a50` | 458 | 🟡 Một phần | Sinh NPC từ spawn map (`map_spawns.rs`, `listen.rs`) |
| `KNpcSet::Add(5 int, NPCKIND)` | `0x080b5c20` | 182 | 🟡 Một phần | Overload sinh NPC rút gọn (`map_spawns.rs`) |
| `KNpcSet::Add(int, void*, int)` | `0x080b5ce0` | 988 | 🟡 Một phần | Overload sinh NPC theo template (`map_spawns.rs`) |
| `KNpcSet::Remove(int)` | `0x080b60c0` | 773 | ✅ Có | Xóa/despawn NPC khỏi region (`listen.rs`) |
| `KNpcSet::GetRelation(KPlayer*, KPlayer*)` | `0x080b63d0` | 1045 | 🟡 Một phần | `can_pk_attack` (`player.rs`, `aura.rs`, `listen.rs`); chưa có `KTongWar` & cừu sát trên `main` (PR #80) |
| `KNpcSet::GetRelation(int, int)` | `0x080b67f0` | 752 | 🟡 Một phần | Quan hệ người–quái/người theo `Npc[]` (`player.rs`, `combat.rs`) |

### 1.2 `KPlayerPK` (4 hàm) — Cờ PK & điểm PK

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KPlayerPK::CloseAll()` | `0x080da7a0` | 31 | ✅ Có | `pk::close_revenge` khi chết/đổi `fight_state`/thoát (PR #80) |
| `KPlayerPK::SetPKValue(int)` | `0x080dac80` | 105 | ✅ Có | Điểm PK `0..10` (`pk.rs`, Lua `SetPK`, PR #80) |
| `KPlayerPK::AddPKValue(int)` | `0x080dacf0` | 105 | ✅ Có | `killer_gain` / `settle_death` (`pk.rs`, PR #80) |
| `KPlayerPK::SetNormalPKState(KE_NORMALPKSTATUS, int)` | `0x080dad60` | 376 | ✅ Có | Đổi chế độ `pk_mode` `0/1/2` (`player.rs`, `listen.rs`) |

### 1.3 `KNpc` (16 hàm) — Hành vi, kỹ năng, sát thương & di chuyển NPC/người chơi

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KNpc::RestoreLiveData()` | `0x08090710` | 5 | 🟡 Một phần | Hồi sinh/khôi phục chỉ số (`player.rs`, `combat.rs`) |
| `KNpc::ModifyAttrib(int, KMagicAttrib*, int)` | `0x080930f0` | 80 | ✅ Có | Áp dụng thuộc tính kỹ năng/trang bị (`player.rs`) |
| `KNpc::SetImmediatelySkillEffect(...)` | `0x080932e0` | 80 | 🟡 Một phần | Hiệu ứng tức thời (hồi máu/MP, giải độc…) (`listen.rs`, `player.rs`) |
| `KNpc::DeathCalcPKValue(int, int, int&)` | `0x080948c0` | 891 | ✅ Có | Tính phạt chết & rơi đồ theo `PKPunish.txt` (`pk.rs`, PR #80) |
| `KNpc::DoAttack()` | `0x08096ba0` | 198 | ✅ Có | Tấn công cận chiến/vũ khí (`listen.rs`, `combat.rs`) |
| `KNpc::DoJump()` | `0x08096d80` | 243 | ❌ Chưa có | Khinh công nhảy (chưa có handler server; mới nhắc `khinh_cong` trong `lua_vm.rs`) |
| `KNpc::DoMagic()` | `0x08096e80` | 182 | ✅ Có | Thi triển kỹ năng phép (`listen.rs`) |
| `KNpc::DoHurt(int)` | `0x08099270` | 565 | 🟡 Một phần | Trạng thái khựng/thương tích (`combat.rs`, `listen.rs`) |
| `KNpc::ServeMove(int)` | `0x0809b200` | 626 | 🟡 Một phần | Di chuyển mượt phía client (`0.10s` poll + vận tốc hằng); server chưa chạy `ServeMove` theo frame gốc |
| `KNpc::OnSkill()` | `0x0809bdb0` | 276 | ✅ Có | Kích hoạt skill ở frame thi triển (`listen.rs`) |
| `KNpc::CastMeleeSkill(KSkill*)` | `0x0809bfa0` | 447 | 🟡 Một phần | Kỹ năng cận chiến (`listen.rs`) |
| `KNpc::DoSkill(int, int)` | `0x0809c320` | 693 | ✅ Có | Bắt đầu chuỗi hành động cast skill (`listen.rs`) |
| `KNpc::CalcDamage(...)` | `0x0809e790` | 2693 | 🟡 Một phần | Công thức sát thương & kháng ngũ hành (`combat.rs`, `listen.rs`) |
| `KNpc::SetStateSkillEffect(...)` | `0x080a11b0` | 3099 | 🟡 Một phần | Lưu `skill_states`, buff/debuff/aura (`aura.rs`, `player.rs`, `listen.rs`) |
| `KNpc::ReceiveDamage(...)` | `0x080a1dd0` | 4158 | 🟡 Một phần | Nhận sát thương, né/trúng, chết/phản đòn (`combat.rs`, `listen.rs`) |
| `KNpc::Activate()` | `0x080a3120` | 386 | 🟡 Một phần | Vòng tick AI/state NPC (`combat.rs`, `listen.rs`) |

### 1.4 `KNpcAttribModify` (15 hàm) — Handler `MagicAttrib` & độc sát

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KNpcAttribModify::ModifyAttrib(...)` | `0x080aca30` | 125 | ✅ Có | Dispatch modifier thuộc tính (`player.rs`) |
| `KNpcAttribModify::AddPoisonMagicV(...)` | `0x080ad680` | 134 | ✅ Có | Kênh độc nội công (`player.rs`) |
| `KNpcAttribModify::AddLightingMagicV(...)` | `0x080ad750` | 55 | ✅ Có | Lôi sát nội công (`player.rs`) |
| `KNpcAttribModify::AddFireMagicV(...)` | `0x080ad790` | 55 | ✅ Có | Hỏa sát nội công (`player.rs`, `aura.rs`) |
| `KNpcAttribModify::AddColdMagicV(...)` | `0x080ad7d0` | 55 | ✅ Có | Băng sát nội công (`player.rs`) |
| `KNpcAttribModify::PoisonEnhanceP(...)` | `0x080adb30` | 47 | ✅ Có | Rút ngắn chu kỳ nhảy độc (`player.rs`) |
| `KNpcAttribModify::CastSpeedV(...)` | `0x080ae680` | 47 | ✅ Có | Cộng `nValue[0]` vào `m_CurrentCastSpeed_Yin`. Rust đọc qua `refresh_passives` và cộng một lần qua `state_bonuses`. |
| `KNpcAttribModify::AttackSpeedV(...)` | `0x080ae6b0` | 47 | ✅ Có | Cộng `nValue[0]` vào `m_CurrentAttackSpeed_Yin`. Hai hàm tốc độ đều không kiểm tra vũ khí. |
| `KNpcAttribModify::AddPoisonDamageV(...)` | `0x080ae820` | 134 | ✅ Có | Kênh độc ngoại công (`player.rs`) |
| `KNpcAttribModify::AddLightingDamageV(...)` | `0x080ae8b0` | 55 | ✅ Có | Lôi sát ngoại công (`player.rs`) |
| `KNpcAttribModify::AddFireDamageV(...)` | `0x080ae8f0` | 55 | ✅ Có | Hỏa sát ngoại công (`player.rs`, `aura.rs`) |
| `KNpcAttribModify::AddColdDamageV(...)` | `0x080ae930` | 179 | ✅ Có | Băng sát ngoại công (`player.rs`) |
| `KNpcAttribModify::MixPoisonDamage(...)` | `0x080b07f0` | 230 | ✅ Có | Công thức trộn 2 luồng độc (`player.rs`) |
| `KNpcAttribModify::FastWalkRunP(...)` | `0x080b0ca0` | 238 | ✅ Có | % tốc độ di chuyển (`player.rs`, `aura.rs`) |
| `KNpcAttribModify::LuckyV(...)` | `0x080b0d90` | 102 | ✅ Có | May mắn ảnh hưởng rơi đồ (`player.rs`, `item.rs`) |

### 1.5 `KMissle` (9 hàm) — Thực thể đường đạn trên server

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KMissle::Init(5 int)` | `0x0808b910` | 10 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`, issue #59) |
| `KMissle::DoVanish(int)` | `0x0808c540` | 295 | ✅ Có | Đã merge qua PR #79 (`VanishedEvent`) |
| `KMissle::DoCollision()` | `0x0808c670` | 163 | ✅ Có | Đã merge qua PR #79 (`CollideEvent`) |
| `KMissle::ProcessDamage(int)` | `0x0808c720` | 552 | ✅ Có | Tính sát thương khi đạn trúng & push `hit`/`miss` (`listen.rs`) |
| `KMissle::ProcessCollision(6 int)` | `0x0808c950` | 183 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KMissle::ProcessCollision()` | `0x0808ca10` | 77 | ✅ Có | Kiểm tra `m_byClientSend == 0` (đã merge qua PR #79) |
| `KMissle::CheckCollision()` | `0x0808ca60` | 365 | ✅ Có | `swept-segment` + `TestBarrier` (đã merge qua PR #79) |
| `KMissle::OnFly()` | `0x0808d8e0` | 1349 | ✅ Có | Đủ `MoveKind` (đã merge qua PR #79) |
| `KMissle::Activate()` | `0x0808de30` | 643 | ✅ Có | `tick_missiles` (đã merge qua PR #79) |

### 1.6 `KSkill` & `ISkill` (15 hàm) — Sinh đạn, kiểm tra & sự kiện kỹ năng con

**Điều kiện vũ khí của bị động Thiên Nhẫn (`gwc4`)**

- `KSkill::Cast` (`0x08105b70`) gọi `KSkill::CastPassivitySkill` (`0x08100ab0`) mà **không kiểm tra `EqtLimit`**, áp toàn bộ `m_StateAttribs`.
- `KNpcAttribModify::AttackRatingP` (`0x080ae710`) và `DeadlyStrikeP` (`0x080ae5c0`) cộng thẳng cho mọi vũ khí / tay không.
- Chỉ `KNpcAttribModify::AddPhysicsDamageP` (`0x080b18a0`) kiểm tra `abs(pMagic->nValue[2])` (tham số 3): `0..=5, 10` = từng loại cận chiến (mâu = `3`), `6` = mọi vũ khí, `7` = tầm xa, `8` = mọi cận chiến, `9` = tay không / loại `10`.
- Trong Rust, `skills_with_equip_bonus` giữ nguyên bị động đã học; `evaluate_skill_damage_with_passives_and_weapon` chỉ lọc dòng `addphysicsdamage_p` theo `weapon_matches_add_physics_damage_p`.

**Sự kiện bắt đầu của Nga My (`ofs4`, client)**

- `KSkill::LoadSkillLevelData` (`0x08102b70`) duyệt 20 cặp `LvlSetting` và `LvlData`, gọi `GetSkillLevelData` theo cấp.
- Trong `KSkill::AddMagicAttribute` (`0x081023e0`), thuộc tính `0x10b` lấy cờ bật từ `nValue[0] > 0` và ID kỹ năng con từ `nValue[2]`. Thuộc tính `0x0c` đặt cấp sự kiện từ `nValue[0]`.
- `KSkill::OnStartEvent` (`0x08107780`) thay cấp `-1` bằng cấp cha, chỉ nhận cấp 1–63 và gọi `Cast` với cùng người đánh và tham số mục tiêu.
- Client đọc `skill_startevent`, `skill_eventskilllevel` và `skill_misslenum_v` qua VM khi nạp danh mục. Phần sát thương trên server thuộc `8jtw`.

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KSkill::GetMissleGenerateTime(int)` | `0x08100bd0` | 222 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KSkill::CanCastSkill(int, int&, int&)` | `0x08101010` | 1358 | 🟡 Một phần | Kiểm tra MP/tầm/vũ khí/cưỡi ngựa cơ bản (`listen.rs`, `player.rs`) |
| `KSkill::CastMissles(...)` | `0x081039e0` | 7667 | ✅ Có | `spawn_skill_missiles` (đã merge qua PR #79) |
| `KSkill::OnMissleEvent(ushort, KMissle*)` | `0x081057e0` | 760 | ✅ Có | Đã merge qua PR #79 (`EventSkillLevel=-1`, bỏ `StartEvent`) |
| `KSkill::Cast(...)` | `0x08105b70` | 576 | ✅ Có | Dispatch thi triển kỹ năng (`listen.rs`) |
| `KSkill::CastChildSkill(...)` | `0x08105db0` | 335 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KSkill::CastSpread(...)` | `0x08105f00` | 1411 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KSkill::CastCircle(...)` | `0x08106490` | 956 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KSkill::CastWall(...)` | `0x08106850` | 992 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KSkill::CastExtractiveLineMissle(...)` | `0x08106c30` | 959 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KSkill::CastLine(...)` | `0x08106ff0` | 839 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KSkill::CastZone(...)` | `0x08107340` | 1088 | ✅ Có | Đã merge qua PR #79 (`f29e1500e`) |
| `KSkill::GetSkillCost(void*)` | `0x08107e70` | 14 | ✅ Có | Trừ MP/thể lực/HP theo cấp skill (`player.rs`, `listen.rs`) |
| `KSkill::GetDelayPerCast(int)` | `0x08107e90` | 29 | 🟡 Một phần | Cooldown / tốc độ xuất chiêu (`listen.rs`, `player.rs`) |
| `ISkill::DoSkill(KNpc*, int, int)` | `0x08107da0` | 5 | ✅ Có | Interface chung gọi thi triển skill (`listen.rs`) |

### 1.7 `KPlayer` (11 hàm) — Kinh nghiệm, tiền tệ, shop & lưu nhân vật

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KPlayer::Pay(int)` | `0x080c0830` | 36 | ✅ Có | Trừ tiền nhân vật (`player.rs`, `listen.rs`, `lua_vm.rs`) |
| `KPlayer::Earn(int)` | `0x080c1be0` | 45 | ✅ Có | Cộng tiền nhân vật (`player.rs`, `listen.rs`, `lua_vm.rs`) |
| `KPlayer::AddLeadExp(int)` | `0x080c33f0` | 194 | ✅ Có | Kinh nghiệm thống lĩnh (`player.rs`, `team/glue.rs`) |
| `KPlayer::Save(int)` | `0x080c5140` | 131 | ✅ Có | Lưu nhân vật (`save_role` trong `listen.rs`) |
| `KPlayer::SellItem(unsigned char*)` | `0x080c5e70` | 257 | ❌ Chưa có | Bán đồ cho NPC shop (chưa đối chiếu/cài đặt handler riêng) |
| `KPlayer::BuyItem(unsigned char*)` | `0x080c6aa0` | 383 | ❌ Chưa có | Mua đồ từ NPC shop (chưa đối chiếu/cài đặt handler riêng) |
| `KPlayer::LevelUp(int)` | `0x080c8f30` | 1540 | ✅ Có | Lên cấp, cộng điểm tiềm năng/kỹ năng (`player.rs`) |
| `KPlayer::DirectAddExp(long long)` | `0x080c95e0` | 607 | ✅ Có | Cộng EXP trực tiếp (`player.rs`, `lua_vm.rs`) |
| `KPlayer::AddExp(int, int, int)` | `0x080c9ba0` | 1538 | ✅ Có | Cộng EXP có chia tổ đội (`player.rs`, `listen.rs`, `team/share.rs`) |
| `KPlayer::SavePlayerLifeSkilllList(uchar*)` | `0x080d5770` | 25 | ❌ Chưa có | Kỹ năng sống chưa triển khai |
| `KPlayer::SavePlayerFightSkillList(uchar*)` | `0x080d5980` | 160 | ✅ Có | Lưu danh sách kỹ năng & EXP 9x (`player.rs`, `listen.rs`) |

### 1.8 `KTeam`, `KPlayerTong` & `KTask*` (5 hàm) — Tổ đội, bang hội & nhiệm vụ

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KTeam::AddMember(int)` | `0x080e5030` | 103 | ✅ Có | Tổ đội (`team/mod.rs`, `team/glue.rs`) |
| `KPlayerTong::GetTongNameID()` | `0x080e6bb0` | 20 | ❌ Chưa có | Hệ thống bang hội chưa triển khai |
| `KPlayerTong::Create(...)` | `0x080e9060` | 548 | ❌ Chưa có | Tạo bang hội chưa triển khai |
| `KTaskTimerList::Save(KPlayer*, int)` | `0x081127a0` | 172 | ❌ Chưa có | Lưu task timer nhiệm vụ chưa triển khai |
| `KTaskValues::Save(KPlayer*)` | `0x08208730` | 520 | ❌ Chưa có | Lưu biến `KTaskValues` theo chuẩn gốc (hiện lưu task trong `player.rs`/`lua_vm.rs`) |

*(Tra cứu đầy đủ 8.054 hàm trong [core_functions.txt](re/dump/core_functions.txt).)*

---

## Phần 2 — Phân tích chi tiết theo Feature

### Feature 1: Luật PK (Luyện công / Chiến đấu / Đồ sát / Cừu sát) — `ĐÃ RE`

**Hàm liên quan:** `KNpcSet::GetRelation(KPlayer*, KPlayer*)` (`0x080b63d0`), `KPlayerPK::SetNormalPKState` (`0x080dad60`).

**Code gốc đã RE (Ghidra 12.2 + DWARF, `0x080b63d0`):**
```c
NPC_RELATION KNpcSet::GetRelation(KNpcSet *this, KPlayer *pPlayer1, KPlayer *pPlayer2) {
  int team1 = pPlayer1->m_cTeam.m_nID;
  int team2 = pPlayer2->m_cTeam.m_nID;
  KE_NORMALPKSTATUS pk1 = pPlayer1->m_cPK.m_nNormalPKFlag;
  KE_NORMALPKSTATUS pk2 = pPlayer2->m_cPK.m_nNormalPKFlag;

  if (Npc[idx1].m_FightMode == 0 || Npc[idx2].m_FightMode == 0) goto table_check;
  if (Npc[idx1].m_CurrentCamp == 0 || Npc[idx2].m_CurrentCamp == 0) goto table_check;

  // 1. Cừu sát (GetEnmityPKState == 2) -> luôn đánh được nhau
  if (pPlayer1->m_cPK.GetEnmityPKState() == 2 && pPlayer1->m_cPK.GetEnmityPKAim() == p2_idx)
    return relation_enemy;
  if (pPlayer2->m_cPK.GetEnmityPKState() == 2 && pPlayer2->m_cPK.GetEnmityPKAim() == p1_idx)
    return relation_enemy;

  // 2. Bang chiến (KTongWar::ms_inst) khi cả hai có bang & không cùng đội
  //    -> return relation_enemy (nếu map không cấm, SubWorld.m_dwStatus & 1 == 0)

  // 3. Xét cặp chế độ PK
  if (pk1 == emNORMALPKSTAT_FIGHT) {
    if (pk2 == emNORMALPKSTAT_FIGHT) {
      // Chiến đấu vs Chiến đấu: camp1, camp2 thuộc 1..3 và KHÁC màu
      if (camp1 in 1..3 && camp2 in 1..3 && camp1 != camp2) return relation_enemy;
    } else if (pk2 == emNORMALPKSTAT_BUTCHER) {
      // Chiến đấu vs Đồ sát: đánh được (trừ cùng đội / cùng bang cùng màu)
    }
  } else if (pk1 == emNORMALPKSTAT_BUTCHER) {
    // LAB_080b665f — Đồ sát: đánh được 0, 1, 2 KHÁC màu (camp1 != camp2),
    // KHÔNG đánh được cùng màu phe 1..3, cùng đội (team1 >= 0 && team1 == team2),
    // hoặc cùng bang (m_cTong.m_nFlag != 0 && dwTong1 == dwTong2)
    // (trừ Cừu sát, Bang chiến KTongWar, hoặc phe tự do camp == 4)
  } else if (pk1 == emNORMALPKSTAT_EXERCISE) {
    if (pk2 == emNORMALPKSTAT_BUTCHER) { /* kiểm tra khác màu/đội/bang để tự vệ đánh trả */ }
  }

table_check:
  bVar1 = this->m_RelationTable[kind1][kind2][camp1][camp2];
  if (bVar1 != 8) return bVar1;
  if (fight1 == 0 || fight2 == 0 || pk1 == emNORMALPKSTAT_EXERCISE || pk2 == emNORMALPKSTAT_EXERCISE) {
    if (!(fight1 != 0 && fight2 != 0 && (camp1 == 4 || camp2 == 4)))
      return relation_none;
  }
  return relation_enemy;
}
```

**Phân tích bằng ngôn ngữ tự nhiên:**
- **`Chiến đấu (1)` vs `Luyện công (0)`:** **KHÔNG đánh được** — rơi xuống `table_check` và bị điều kiện `pk1 == EXERCISE || pk2 == EXERCISE` trả về `relation_none`.
- **`Chiến đấu (1)` vs `Chiến đấu (1)`:** **Đánh được nếu khác màu** (`m_CurrentCamp` trong `1..=3` và `camp1 != camp2`).
- **`Chiến đấu (1)` vs `Đồ sát (2)`:** **Đánh được nếu khác màu** (trừ cùng đội / cùng bang).
- **`Đồ sát (2)` (`LAB_080b665f`):** **Đánh được `0`, `1`, `2` khác màu**, **KHÔNG** đánh được người **cùng màu phe (`1..=3`)**, **cùng tổ đội (`team1 >= 0 && team1 == team2`)**, hoặc **cùng bang hội (`m_cTong.m_nFlag != 0 && dwTong1 == dwTong2`)** — trừ khi đang **Cừu sát**, **Bang chiến (`KTongWar`)**, hoặc **phe tự do (`camp == 4`)**. *(Khớp với PR #80 commit `21a3443`.)*
- **`Luyện công (0)`:** **Không chủ động đánh được ai**, nhưng có thể **tự vệ đánh trả `Đồ sát (2)` khác màu/đội/bang**.
- **Cừu sát (`GetEnmityPKState() == 2`):** luôn đánh được nhau ở mọi chế độ.
- **Lưu ý PK:** bản **6.0 Bạch Kim (`jx_linux_y`)** kiểm tra **cả hai** cờ PK (`pk1` và `pk2`) và bổ sung `KTongWar` (bang chiến).

**Cấu hình `~/jxser_6_bachkim/server1/settings/npc/pkrate.ini`:**
`rate=20`, `FactionPKFaction=1`, `KillerPKFaction=1`, `EnmityPK=2`, `KillPartnerPK=1`, `BeKilled=-1`, `ButcherPKExercise=1`, `NotSubPKExpPercent=-50`, `NotEnmityExpPercent=-50`, `NotFightExpPercent=-80`.

---

### Feature 2: Độc sát (Nội công vs Ngoại công), `poisonenhance_p` & Trộn độc — `ĐÃ RE`

**Hàm liên quan:** `AddPoisonDamageV` (`0x080ae820`), `AddPoisonMagicV` (`0x080ad680`), `PoisonEnhanceP` (`0x080adb30`), `MixPoisonDamage` (`0x080b07f0`).

**Code gốc đã RE (Ghidra 12.2 + DWARF):**
```c
// Ngoại công: pNpc->m_CurrentPoisonDamage (AddPoisonDamageV, 0x080ae820)
// Nội công:   pNpc->m_MagicPoisonDamage   (AddPoisonMagicV, 0x080ad680)
int v = pNpc->[poison_channel].nValue[0] + pMagic->nValue[0];
pNpc->[poison_channel].nValue[0] = v;
if (v < 1) {
    nValue[0] = nValue[1] = nValue[2] = 0;
} else {
    nValue[1] = 0x3c; // 60 frames
    nValue[2] = 10;   // mỗi 10 frames
}

// poisonenhance_p (0x080adb30):
pNpc->m_CurrentPoisonEnhance += pMagic->nValue[0];

// MixPoisonDamage (0x080b07f0):
void KNpcAttribModify::MixPoisonDamage(KMagicAttrib *pDes, KMagicAttrib *pSrc) {
    int d2 = pSrc->nValue[0], c1 = pDes->nValue[2], d1 = pDes->nValue[0];
    int c2 = pSrc->nAttribType, t2 = pSrc->nValue[1];
    if (c1 == 0 || d1 == 0) {
        *pDes = *pSrc;
    } else if (c2 != 0 && d2 != 0) {
        int c_sum = c2 + c1;
        pDes->nValue[0] = ((c_sum * d2) / c2 + (c_sum * d1) / c1) / 2;
        pDes->nValue[1] = (t2 * d2 * c1 + pDes->nValue[1] * d1 * c2) / (c1 * d2 + c2 * d1);
        pDes->nValue[2] = c_sum / 2;
    }
}
```

**Phân tích bằng ngôn ngữ tự nhiên:**
- Hai kênh độc **tách biệt hoàn toàn** trên `KNpc`: `m_CurrentPoisonDamage` (**ngoại công**) và `m_MagicPoisonDamage` (**nội công**).
- Cả `addpoisondamage_v` lẫn `addpoisonmagic_v` khi cộng `> 0` đều đặt mặc định **`time = 60` (`0x3c`) frame**, **`interval = 10` frame**.
- `poisonenhance_p` cộng vào `pNpc->m_CurrentPoisonEnhance` để rút ngắn chu kỳ `interval` giữa các nhịp nhảy độc (tối thiểu `1` frame).
- `MixPoisonDamage` giống hệt giữa bản **6.0 Bạch Kim (`jx_linux_y`)** và bản 8 (`server_start`): chu kỳ mới bằng trung bình cộng `(c1 + c2) / 2`, sát thương mỗi nhịp là trung bình cộng sau khi quy đổi theo chu kỳ mới (**cộng dồn DPS**), và tổng thời gian là trung bình có trọng số theo `dmg * interval_kia`.

---

### Feature 3: `KMissle` & `KSkills` — `ĐÃ RE`

**Hàm liên quan:** `KMissle::ProcessCollision` (`0x0808c950`, `0x0808ca10`), `KSkill::GetMissleGenerateTime` (`0x08100bd0`), `KSkill::OnMissleEvent` (`0x081057e0`).

**Ghi nhận thực tế từ bản 6.0 Bạch Kim:**
- `KMissle::ProcessCollision()` (`0x0808ca10`) kiểm tra `m_byClientSend == 0` rồi mới gọi overload 6 tham số (`m_nLauncher`, `m_nRegionId`, `m_nCurrentMapX`, `m_nCurrentMapY`, `m_nDamageRange`, `m_eRelation`).
- `~/jxser_6_bachkim/server1/settings/missles.txt` có **57 cột** (gồm cột `MissRate`), nhưng **0 dòng nào có `MissRate > 0`** (tất cả đều `0`/trống).
- `KMissle::ProcessCollision` (6 tham số): khi có `DmgInterval`, đạn bị chặn nếu `m_ulNextCalDamageTime >= GameTime`, sau đó đặt `next = GameTime + DmgInterval`. Vậy hai lần gây tác dụng cách nhau `DmgInterval + 1` khung, và mốc này là **chung cho cả viên đạn**, không riêng từng mục tiêu.
- `KMissle::CheckCollision` (`0x0808ca60`): chỉ xét va chạm khi độ cao `1..=20`. Độ cao `<= 0` là chạm đất: `AutoExplode` gây sát thương một lần rồi đạn biến mất.
- `KMissle::OnFly` (`0x0808d8e0`): khi `Zacc != 0`, mỗi khung `height += zspeed`, `z = height >> 10`, `zspeed -= Zacc`.
- `KSkill::CastZone` (`0x08107340`): `ChildSkillNum = N > 1` tạo lưới `N x N` viên, cách nhau một ô 32 px, bắt đầu từ `ref - N * 32 / 2`.
- `KSkill::OnStartEvent` (`0x08107780`): gọi `Cast` của `StartSkillId` với đúng tham số mục tiêu của skill cha. `EventSkillLevel == -1` thì dùng cấp của skill cha.
- `KNpc::CalcPhysicsAttribDamage` (`0x080925f0`): với nội công, `addphysicsmagic_v` chỉ được cộng khi skill có sát thương vật lý (`nValue[0] > 0`).
- `KNpc::SetStateSkillEffect` (`0x080a11b0`): cùng skill và cùng cấp chỉ đặt lại thời gian. `KNpc::ProcessState` (`0x0809f6f0`) cộng `m_CurrentLifeReplenish` mỗi 10 khung **trước khi** trừ thời gian trạng thái, nên trạng thái `n` khung có mặt trong `n + 1` lần xét (`replenish.rs`, #131).
- `KNpcAttribModify::LifeReplenishV` (`0x080ae390`) cộng vào `m_CurrentLifeReplenish`. `MeleeDamageReturnP` (`0x080ae180`) và `RangeDamageReturnP` (`0x080adfb0`) cộng vào `%` phản đòn.

---

### Feature 4: Công thức sát thương & tốc đánh — `CHỜ RE`
- Mục tiêu: `AttackFrame`, `CastFrame`, `physicsenhance_p`, `magicdamage_p`, kháng ngũ hành, hút sinh/nội lực.

---

### Feature 5: Phạt chết & điểm PK — `CHỜ RE`
- Mục tiêu: `PKPunish.txt`, rơi tiền/trang bị, trừ EXP.

---

### Feature 6: Trang bị, Ngũ hành, Độ bền & Rơi đồ — `ĐÃ RE` (phần rơi đồ)
- Mục tiêu còn lại: kích dòng ẩn ngũ hành, bộ hoàng kim, `AbradeEquipments`.

**Hàm rơi đồ & nhặt đồ đã RE (`jx_linux_y` 6.0 Bạch Kim):**
- `KObj::SetItemBelong` (`0x080bbb50`): `m_nBelong = nPlayerIdx; m_nBelongTime = ~(nPlayerIdx >> 31) & 600;` (600 khung bảo vệ).
- `KObj::Activate` (`0x080bc960`): với tiền (`m_nKind == 3`) và vật phẩm (`m_nKind == 4`), giảm `m_nBelongTime` (về `-1` khi `< 1`) và giảm `m_nLifeTime` (xóa object khi `< 1`).
- `KNpc::DeathPunish` (`0x08098140`): lặp `m_CurrentTreasure` lần; mỗi lần `g_Random(100) < pDropRate->nMoneyRate` thì gọi `LoseMoney`, ngược lại gọi `LoseSingleItem`. Nếu `m_CurrentTreasure <= 0` thì không rơi gì.
- `KNpc::LoseMoney` (`0x08097780`): `nMoney = (((pDropRate->nMoneyScale * m_CurrentExperience) / 100) * g_GlobalSetting.nMoneyRate) / 100`.
- `gGenRandomItem` (`0x08094c40`):
  - **Khoảng cấp vật phẩm ở 6.0 là bao gồm cả `max`** (`g_Random((max + 1) - min) + min`), khác mã `minhphung` cổ (`g_Random(max - min) + min`).
  - **Hệ vật phẩm**: lấy `entry.nSeries` → `drop_rate.nSeries` → `npc.m_Series` (nếu `0..=4`) → `g_Random(5)`.
- `KPlayer::ServerPickUpItem` (`0x080d1110`):
  - Khoảng cách nhặt tối đa: `dx*dx + dy*dy <= 40000` (bán kính `200`).
  - Trong 600 khung bảo vệ, chỉ chủ sở hữu và người cùng tổ đội nhặt được (riêng vật phẩm nhiệm vụ `nItemGenre == 4` chỉ chủ sở hữu).
  - Tiền cộng thẳng qua `Earn`, không chia tổ đội.

---

### Feature 7: Giao dịch (`Trade`) & chống tràn ngân lượng — `ĐÃ RE`

**Hàm liên quan:**
- `KItemList::TradeCheckCanPlace` (`0x08076930`)
- `KPlayer::TradeMoveMoney` (`0x080c28d0`)
- `KPlayer::CancelTrade` (`0x080c2740`)
- `KProtocolProcess::IsPermitedInTrade` (`0x080f0550`)
- `KInventory::AddMoney` (`0x08203a70`)
- `KItemList::AddMoney` (`0x08076f00`)

**Ghi nhận thực tế từ bản 6.0 Bạch Kim (`jx_linux_y`):**
- **`KInventory::AddMoney` (`0x08203a70`):** kiểm tra `iVar1 = nMoney + m_nMoney; if (-1 < iVar1) { m_nMoney = iVar1; return 1; } return 0;` — từ chối mọi giao dịch làm tổng tiền âm hoặc tràn `i32`. `KItemList::AddMoney` (`0x08076f00`) gọi thẳng xuống hàm này.
- **`KPlayer::TradeMoveMoney` (`0x080c28d0`):** thoát ngay nếu `m_cTrade.m_nTradeLock != 0`; đặt lại tiền giao dịch về `0` nếu số tiền `< 0` hoặc `> GetEquipmentMoney()`.
- **`KPlayer::CancelTrade` (`0x080c2740`):** gọi `RecoverTrade`, dọn ô giao dịch, giải phóng trạng thái giao dịch và khôi phục trạng thái menu.
- **`KProtocolProcess::IsPermitedInTrade` (`0x080f0550`):** danh sách trắng các gói tin được phép gửi trong lúc đang giao dịch (chặn dùng vật phẩm, nhặt đồ, mua/bán, vứt đồ).
- **`KItemList::TradeCheckCanPlace` (`0x08076930`):** kiểm tra túi đồ có đủ chỗ trống trước khi commit; nếu không đủ chỗ thì giữ phiên giao dịch mở và hủy trạng thái xác nhận để hai bên sắp xếp lại túi.

---

### Feature 8: `KNpcDeathCalcExp` — Chia EXP & chủ sở hữu đồ rơi theo sát thương (Issue #77) — `ĐÃ RE`

**Hàm đã RE (`jx_linux_y`, 6.0 Bạch Kim, Ghidra 12.2 + DWARF):**
| Hàm C++ gốc | Địa chỉ | Size | Ghi chú |
|---|---|---|---|
| `KNpcDeathCalcExp::Active()` | `0x080b2710` | 91 | Chỉ chạy khi `m_Kind == 0`; giảm `m_nTime` từng slot (3 slot, `0x24 / 0xc`), về `<= 0` thì xóa slot (`m_nTime = m_nAttackIdx = m_nTotalDamage = 0`) |
| `KNpcDeathCalcExp::AddDamage(int, int)` | `0x080b2770` | 243 | Chỉ `m_Kind == 0`, player hợp lệ; nếu có tổ đội thì gộp vào `g_Team[nID].m_nCaptain`; tối đa **3 bên** (`defMAX_CALC_EXP_NUM = 3`), timer **`1200` khung** (`0x4b0`) |
| `KNpcDeathCalcExp::Clear()` | `0x080b2870` | 23 | `memset(m_sCalcInfo, 0, sizeof(m_sCalcInfo))` |
| `KNpcDeathCalcExp::Init(int)` | `0x080b2890` | 37 | Gán `m_nNpcIdx` và xóa `m_sCalcInfo` |
| `KNpcDeathCalcExp::CalcExp(int)` | `0x080b28c0` | 693 | Tính theo `max(m_CurrentLifeMax_Yin, m_CurrentLifeMax_Yan)`, chia `ROUND((dmg / max_hp) * m_Experience)`, trả về `nMaxPlayer` (người/đại diện đội gây nhiều sát thương nhất trong tầm) |
| `KNpcDeathCalcExp::GetDistributeInfo(...)` | `0x080b2b80` | 1072 | Trả về bảng phân bổ `TDistributeInfo` theo team/solo và `nBonusPlan` (dùng cho chia thưởng mở rộng ở bản 6.0) |
| `KPlayer::AddExp(int, int, int)` | `0x080c9ba0` | 1538 | Bản 6.0 nhận thêm tham số `nAttacker`; ngưỡng khoảng cách **`0x100001`** (`dist^2 <= 1024^2`), thành viên không phải `nAttacker` dùng hệ số `sqrt(n)` (tối đa `60%`) |

**Ghi chú đối chiếu `jx_linux_y` (6.0):**
- **Ngưỡng khoảng cách chia EXP:** đã cập nhật `SHARE_EXP_DISTANCE = 1024` (`0x100000` / `0x100001`) theo đúng `jx_linux_y` (6.0 Bạch Kim) ở cả solo & tổ đội.
- **Công thức `CalcExp` khi quái chết:** `jx_linux_y` có quirk `break;` ở nhánh team và khi `uVar3 > 0xfffff` (dừng sớm vòng lặp 3 slot); bản Rust duyệt đủ cả 3 slot (`continue;`).
- **Sát thương kẹp máu còn lại:** bản Rust gọi `NpcInstance::record_damage` trước `npc.hp = (npc.hp - dmg).max(0)`.

**Đã cài đặt trong Rust (nhánh `feat/npc-death-calc-exp`):**
- `bins/gameserver/src/combat.rs`: `NpcDeathCalcExp`, `MAX_CALC_EXP_NUM = 3`, `MAX_CALC_EXP_TIME = 1200`, `NpcInstance::record_damage`, `NpcDeathEvent::{hp_max, damage_records}`, `active()` mỗi tick, `clear()` khi hồi sinh.
- `bins/gameserver/src/team/{mod,share,glue}.rs`: `TeamManager::leader_map`, `in_share_range`, `nearest_in_range`, `share_team_exp`.
- `bins/gameserver/src/aura.rs` & `listen.rs`: ghi sát thương trên mọi đường gây sát thương (đánh thường, splash, đạn bay, missile, aura độc, poison DoT, phản đòn), `distribute_npc_death_exp` trả về `DeathExpResult { killer_exp, drop_owner }`.

---

## Phần 3 — Ghi chú đối chiếu `jx_linux_y` (6.0)
- Đầy đủ DWARF type info nên **không cần dò thủ công Struct Offsets** — mở `re/dump/jx_linux_y` trong Ghidra 12.2 là hiện trực tiếp tên trường (`m_nNormalPKFlag`, `m_CurrentCamp`, `m_FightMode`, `m_MagicPoisonDamage`, `m_CurrentPoisonDamage`, `m_CurrentPoisonEnhance`, ...).
- Khi cần RE bất kỳ feature nào mới, chỉ cần `grep` tên hàm trong [re/dump/core_functions.txt](re/dump/core_functions.txt) để lấy địa chỉ chính xác rồi decompile bằng REA.

---

## Phần 4 — Danh sách hàm Lua API mà binary hỗ trợ (`TLua_Funcs`)

Trích trực tiếp từ bảng `TLua_Funcs` (cặp `{const char *name, lua_CFunction func}`) trong [re/dump/jx_linux_y](re/dump/jx_linux_y), lưu đầy đủ **1.244 hàm** tại [re/dump/lua_functions.txt](re/dump/lua_functions.txt).

**Thống kê tiến độ đối chiếu với `bins/gameserver/src/lua_vm.rs` (`register_jx_api`):**
- Tổng hàm Lua trong binary (`TLua_Funcs`): **1.244**
- **`✅ Có`**: **119** (callback thật)
- **`🟡 Một phần`**: **16** (13 stub `cb_noop_zero` + 3 alias `cb_msg2player`)
- **`❌ Chưa có`**: **1109**
- Hàm chỉ có ở Rust / Lua std / alias không nằm trong `TLua_Funcs` (7): `ClearMagicPoint`, `IsWorldLoaded`, `OpenDaTau`, `dofile`, `PARTNER_GetCurPartner`, `PARTNER_GetSettingIdx`, `PARTNER_GetName`

### 4.1 Các hàm Lua API đã triển khai hoặc đang stub (135 hàm khớp binary)

| Hàm Lua | Hàm C++ (`jx_linux_y`) | Địa chỉ | Trạng thái | Callback Rust / Ghi chú |
|---|---|---|---|---|
| `Include` | `LuaIncludeFile` | `0x8130520` | ✅ Có | `cb_include` |
| `Say` | `LuaSelectUI` | `0x8130c60` | ✅ Có | `cb_say` |
| `Describe` | `LuaDescribeUI` | `0x8131260` | ✅ Có | `cb_describe` |
| `ShowLadder` | `LuaShowLadder` | `0x81236e0` | ✅ Có | `cb_show_ladder` — `ShowLadder(nCount, id_1, ..., id_n)`, kẹp `min(nCount, argc-1)` (tối đa 51), gửi gói `0x97`, luôn `return 0` |
| `Talk` | `LuaTalkUI` | `0x8128050` | ✅ Có | `cb_talk` |
| `Msg2Player` | `LuaMsgToPlayer` | `0x8128780` | ✅ Có | `cb_msg2player` |
| `GetFaction` | `LuaGetPlayerFaction` | `0x812a8f0` | ✅ Có | `cb_get_faction` |
| `SetFaction` | `LuaChangePlayerFaction` | `0x812a860` | ✅ Có | `cb_set_faction` |
| `GetSeries` | `LuaGetPlayerSeries` | `0x8124e10` | ✅ Có | `cb_get_series` |
| `GetLevel` | `LuaGetLevel` | `0x8124430` | ✅ Có | `cb_get_level` |
| `GetSex` | `LuaGetPlayerSex` | `0x8124f00` | ✅ Có | `cb_get_sex` |
| `GetCamp` | `LuaGetPlayerCamp` | `0x8126860` | ✅ Có | `cb_get_camp` |
| `GetCurCamp` | `LuaGetPlayerCurrentCamp` | `0x81268d0` | ✅ Có | `cb_get_cur_camp` |
| `SetCamp` | `LuaSetPlayerCamp` | `0x812b5d0` | ✅ Có | `cb_set_camp` |
| `SetCurCamp` | `LuaSetPlayerCurrentCamp` | `0x812b4b0` | ✅ Có | `cb_set_cur_camp` |
| `GetRank` | `LuaGetRank` | `0x8123fe0` | ✅ Có | `cb_get_rank` |
| `SetRank` | `LuaSetRank` | `0x8123f40` | ✅ Có | `cb_set_rank` |
| `GetTask` | `LuaGetTaskValue` | `0x813aaf0` | ✅ Có | `cb_get_task` |
| `SetTask` | `LuaSetTaskValue` | `0x8127fb0` | ✅ Có | `cb_set_task` |
| `SyncTaskValue` | `LuaSyncTaskValue` | `0x8121e10` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `GetTaskTemp` | `LuaGetTempTaskValue` | `0x81303f0` | ✅ Có | `cb_get_task_temp` |
| `SetTaskTemp` | `LuaSetTempTaskValue` | `0x8130320` | ✅ Có | `cb_set_task_temp` |
| `GetCash` | `LuaGetPlayerCashMoney` | `0x81246c0` | ✅ Có | `cb_get_cash` |
| `Pay` | `LuaPlayerPayMoney` | `0x8129140` | ✅ Có | `cb_pay` |
| `Earn` | `LuaPlayerEarnMoney` | `0x81290d0` | ✅ Có | `cb_earn` |
| `AddMagic` | `LuaAddMagic` | `0x813fda0` | ✅ Có | `cb_add_magic` |
| `DelMagic` | `LuaDelMagic` | `0x812c150` | ✅ Có | `cb_del_magic` |
| `HaveMagic` | `LuaHaveMagic` | `0x812c2a0` | ✅ Có | `cb_have_magic` |
| `GetMagicPoint` | `LuaGetMagicPoint` | `0x8123110` | ✅ Có | `cb_get_magic_point` |
| `AddMagicPoint` | `LuaAddMagicPoint` | `0x8123150` | ✅ Có | `cb_add_magic_point` |
| `RollbackSkill` | `LuaRollBackSkills` | `0x812bff0` | ✅ Có | `cb_rollback_skill` |
| `KickOutSelf` | `LuaKickOutSelf` | `0x81364c0` | ✅ Có | `cb_kick_out_self` |
| `UpdateSkill` | `LuaUpdateSkillList` | `0x8126bc0` | ✅ Có | `cb_update_skill` |
| `GetStrg` | `LuaGetPlayerStrength` | `0x81247f0` | ✅ Có | `cb_get_strg` |
| `GetDex` | `LuaGetPlayerDexterity` | `0x81248a0` | ✅ Có | `cb_get_dex` |
| `GetVit` | `LuaGetPlayerVitality` | `0x8124730` | ✅ Có | `cb_get_vit` |
| `GetEng` | `LuaGetPlayerEngergy` | `0x8124950` | ✅ Có | `cb_get_eng` |
| `GetProp` | `LuaGetRestPropPoint` | `0x8122ce0` | ✅ Có | `cb_get_prop` |
| `AddStrg` | `LuaAddPlayerStrength` | `0x812a490` | ✅ Có | `cb_add_strg` |
| `AddDex` | `LuaAddPlayerDexterity` | `0x812a510` | ✅ Có | `cb_add_dex` |
| `AddVit` | `LuaAddPlayerVitality` | `0x812a410` | ✅ Có | `cb_add_vit` |
| `AddEng` | `LuaAddPlayerEngergy` | `0x812a590` | ✅ Có | `cb_add_eng` |
| `DisabledUseTownP` | `LuaDisabledUseTownP` | `0x8145b90` | ✅ Có | `cb_disabled_use_town_p` |
| `IsDisabledUseTownP` | `LuaIsDisabledUseTownP` | `0x8132990` | ✅ Có | `cb_is_disabled_use_town_p` |
| `DisabledUseHeart` | `LuaDisabledUseHeart` | `0x8145ab0` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `DisabledStall` | `LuaDisabledStall` | `0x8145d50` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `SetPunish` | `LuaSetDeathPunish` | `0x81228f0` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `SetLogoutRV` | `LuaSetPlayerRevivalOptionWhenLogout` | `0x8123a50` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `SetPKFlag` | `LuaSetPKFlag` | `0x8122aa0` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `ForbidChangePK` | `LuaForbidChangePKFlag` | `0x8122a20` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `AskClientForNumber` | `LuaAskClientForNumber` | `0x8138c50` | ✅ Có | `cb_ask_client_for_number` |
| `GetPlayerRev` | `LuaGetPlayerRevival` | `0x81394b0` | ✅ Có | `cb_get_player_rev` |
| `GetItemCountEx` | `LuaGetTaskItemCountEx` | `0x812cd80` | ✅ Có | `cb_get_item_count_ex` |
| `DelItemEx` | `LuaDelItemEx` | `0x812c900` | ✅ Có | `cb_del_item_ex` |
| `CalcItemCount` | `LuaCalcItemCount` | `0x81217a0` | ✅ Có | `cb_calc_item_count` |
| `ConsumeItem` | `LuaConsumeItem` | `0x8121630` | ✅ Có | `cb_consume_item` |
| `Msg2Faction` | `LuaMsg2Faction` | `0x812e620` | ✅ Có | `cb_msg2faction` |
| `Msg2SubWorld` | `LuaMsgToSubWorld` | `0x811bd10` | 🟡 Một phần | alias `cb_msg2player` (chỉ gửi cho người chơi hiện tại) |
| `AddGlobalNews` | `LuaAddGlobalNews` | `0x81325c0` | 🟡 Một phần | alias `cb_msg2player` (chưa broadcast toàn server) |
| `AddGlobalCountNews` | `LuaAddGlobalCountNews` | `0x81323e0` | 🟡 Một phần | alias `cb_msg2player` (chưa broadcast toàn server) |
| `NewWorld` | `LuaEnterNewWorld` | `0x812e3c0` | ✅ Có | `cb_new_world` |
| `GetWorldPos` | `LuaGetNewWorldPos` | `0x813eaf0` | ✅ Có | `cb_get_world_pos` |
| `SetPos` | `LuaSetPos` | `0x812e290` | ✅ Có | `cb_set_pos` |
| `SetRevPos` | `LuaSetPlayerRevivalPos` | `0x812b660` | ✅ Có | `cb_set_rev_pos` |
| `GetFightState` | `LuaGetFightState` | `0x813aa50` | ✅ Có | `cb_get_fight_state` |
| `SetFightState` | `LuaSetFightState` | `0x8137520` | ✅ Có | `cb_set_fight_state` |
| `AddStation` | `LuaAddPlayerStation` | `0x813a900` | ✅ Có | `cb_add_station` |
| `AddTermini` | `LuaAddPlayerWayPoint` | `0x813e750` | ✅ Có | `cb_add_termini` |
| `GetStation` | `LuaGetPlayerStation` | `0x8135330` | ✅ Có | `cb_get_station` |
| `GetStationCount` | `LuaGetPlayerStationCount` | `0x81397e0` | ✅ Có | `cb_get_station_count` |
| `GetWayPoint` | `LuaGetPlayerWayPoint` | `0x8135930` | ✅ Có | `cb_get_waypoint` |
| `GetStationName` | `LuaGetStationName` | `0x8124130` | ✅ Có | `cb_get_station_name` |
| `GetWayPointName` | `LuaGetWayPointName` | `0x8124050` | ✅ Có | `cb_get_waypoint_name` |
| `GetPrice2Station` | `LuaGetPriceToStation` | `0x811cc20` | ✅ Có | `cb_get_price_station` |
| `GetStationPos` | `LuaGetStationPos` | `0x811c8d0` | ✅ Có | `cb_get_station_pos` |
| `GetWayPointPos` | `LuaGetWayPointPos` | `0x811c790` | ✅ Có | `cb_get_waypoint_pos` |
| `GetWharfName` | `LuaGetDockName` | `0x8135bf0` | ✅ Có | `cb_get_wharf_name` |
| `GetWharfCount` | `LuaGetDockCount` | `0x8135d80` | ✅ Có | `cb_get_wharf_count` |
| `GetWharfPrice` | `LuaGetDockPrice` | `0x811caa0` | ✅ Có | `cb_get_wharf_price` |
| `GetWharf` | `LuaGetDock` | `0x8135cb0` | ✅ Có | `cb_get_wharf` |
| `GetWharfPos` | `LuaGetDockPos` | `0x8135a00` | ✅ Có | `cb_get_wharf_pos` |
| `GetTerminiFState` | `LuaGetWayPointFightState` | `0x8123e70` | ✅ Có | `cb_get_termini_fstate` |
| `ReturnFromPortal` | `LuaReturnFromTownPortal` | `0x8128ab0` | ✅ Có | `cb_return_from_portal` |
| `SetTireTime` | `LuaSetTireTime` | `0x8124290` | ✅ Có | `cb_set_tire_time` |
| `AddEventItem` | `LuaAddEventItem` | `0x812d420` | ✅ Có | `cb_add_event_item` |
| `AddItem` | `LuaAddItem` | `0x812e1c0` | ✅ Có | `cb_add_item` |
| `AddGoldItem` | `LuaAddGoldItem` | `0x812d400` | ✅ Có | `cb_add_gold_item` |
| `DelItem` | `LuaDelItem` | `0x812cb20` | ✅ Có | `cb_del_item` |
| `HaveItem` | `LuaHaveItem` | `0x812c7b0` | ✅ Có | `cb_have_item` |
| `GetItemCount` | `LuaGetTaskItemCount` | `0x812cc30` | ✅ Có | `cb_get_item_count` |
| `Sale` | `LuaSale` | `0x812f920` | ✅ Có | `cb_sale` |
| `OpenBox` | `LuaOpenBox` | `0x813ee70` | ✅ Có | `cb_open_box` |
| `SetTimer` | `LuaSetTimer` | `0x812f670` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `StopTimer` | `LuaStopTimer` | `0x812f640` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `GetRestTime` | `LuaGetRestTime` | `0x8127ba0` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `SetPropState` | `LuaSetObjPropState` | `0x811cfc0` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `IncludeLib` | `Lua_IncludeLib` | `0x8142a70` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `IL` | `Lua_IncludeLib` | `0x8142a70` | 🟡 Một phần | Alias của `IncludeLib` (`cb_noop_zero`) |
| `ST_GetTransLifeCount` | `LuaGetRenascenceCount` | `0x81d5b10` | 🟡 Một phần | Stub trả `0` (`cb_noop_zero`, SHXT không có chuyển sinh) |
| `Ladder_NewLadder` | `Lua_SDBLadder_NewLadderData` | `0x81704f0` | 🟡 Một phần | Stub (`cb_noop_zero`, chưa có relay ladder) |
| `AddNote` | `LuaAddNote` | `0x8131850` | ✅ Có | `cb_add_note` |
| `GetLastFactionNumber` | `LuaGetLastAddFactionNumber` | `0x8121ff0` | ✅ Có | `cb_get_last_faction_number` |
| `SetLastFactionNumber` | `LuaSetLastAddFactionNumber` | `0x8121f70` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `AddOwnExp` | `LuaAddOwnExp` | `0x8125590` | ✅ Có | `cb_add_own_exp` |
| `AddRepute` | `LuaModifyRepute` | `0x8128800` | ✅ Có | `cb_add_repute` |
| `GetRepute` | `LuaGetRepute` | `0x813a9f0` | ✅ Có | `cb_get_repute` |
| `LeaveTeam` | `LuaLeaveTeam` | `0x812e7b0` | ✅ Có | `cb_leave_team` |
| `GetTeamSize` | `LuaGetTeamSize` | `0x8127460` | ✅ Có | `cb_get_team_size` |
| `IsCaptain` | `LuaIsLeader` | `0x8127660` | ✅ Có | `cb_is_captain` |
| `GetTeam` | `LuaGetTeamId` | `0x8127600` | ✅ Có | `cb_get_team` |
| `GetTeamMember` | `LuaGetTeamMemberId` | `0x8127510` | ✅ Có | `cb_get_team_member` |
| `GetLeadLevel` | `LuaGetPlayerLeadLevel` | `0x8124c00` | ✅ Có | `cb_get_lead_level` |
| `GetName` | `LuaGetPlayerName` | `0x8124d50` | ✅ Có | `cb_get_name` (`ScriptPlayerView::name`; `nil` khi không có người chơi) |
| `SubWorldIdx2ID` | `LuaSubWorldIndexToID` | `0x811da90` | ✅ Có | `cb_subworld_idx2id` |
| `SubWorldID2Idx` | `LuaSubWorldIDToIndex` | `0x8119b80` | ✅ Có | `cb_subworld_id2idx` |
| `ST_SyncMiniMapObj` | `LuaST_SyncMiniMapObj` | `0x81d6010` | ✅ Có | `cb_st_sync_minimap_obj` |
| `TabFile_Load` | `LuaTabFile_Load` | `0x81601a0` | ✅ Có | `cb_tabfile_load` |
| `TabFile_GetCell` | `LuaTabFile_GetCell` | `0x815fa20` | ✅ Có | `cb_tabfile_get_cell` |
| `TabFile_GetRowCount` | `LuaTabFile_GetRowCount` | `0x815fc30` | ✅ Có | `cb_tabfile_get_row_count` |
| `GetExp` | `LuaGetPlayerExp` | `0x8128a50` | ✅ Có | `cb_get_exp` |
| `GetPK` | `LuaGetPlayerPKValue` | `0x8123900` | ✅ Có | `cb_get_pk` |
| `GetLucky` | `LuaGetPlayerLucky` | `0x8124a80` | ✅ Có | `cb_get_lucky` |
| `HaveCommonItem` | `LuaHaveCommonItem` | `0x812c6a0` | ✅ Có | `cb_have_common_item` |
| `AddVerItem` | `LuaAddVerItem` | `0x812ded0` | ✅ Có | `cb_add_ver_item` |
| `SetCurDurability` | `LuaSetCurDurability` | `0x8122590` | ✅ Có | `cb_set_cur_durability` |
| `AddSkillState` | `LuaAddSkillState` | `0x8144f00` | ✅ Có | `cb_add_skill_state` |
| `AddPlayerEvent` | `LuaAddPlayerEvent` | `0x8120700` | ✅ Có | `cb_add_player_event` |
| `BT_GetData` | `Lua_BattleGetData` | `0x81dbbc0` | ✅ Có | `cb_bt_get_data` |
| `GiveItemUI` | `Lua_GiveItemUI` | `0x8142100` | ✅ Có | `cb_give_item_ui` |
| `CalcFreeItemCellCount` | `LuaCalcFreeItemCellCount` | `0x8120da0` | ✅ Có | `cb_calc_free_item_cell_count` |
| `GetGameTime` | `LuaGetTotalTimeInGame` | `0x81374c0` | ✅ Có | `cb_get_game_time` |
| `GetLastDiagNpc` | `LuaGetLastDlgNpcIndex` | `0x8120910` | ✅ Có | `cb_get_last_diag_npc` |
| `GetLastDlgNpc` | `LuaGetLastDlgNpcIndex` | `0x8120910` | ✅ Có | `cb_get_last_diag_npc` |
| `GetNpcSettingIdx` | `LuaGetNpcSettingIdx` | `0x81168d0` | ✅ Có | `cb_get_npc_setting_idx` |
| `GetNpcName` | `LuaGetNpcName` | `0x8117f70` | ✅ Có | `cb_get_npc_name` |
| `PushString` | `LuaPushString` | `0x8143870` | ✅ Có | `cb_push_string` |
| `AppendString` | `LuaAppendString` | `0x81437b0` | ✅ Có | `cb_append_string` |
| `ReplaceString` | `LuaReplaceString` | `0x8143530` | ✅ Có | `cb_replace_string` |
| `PopString` | `LuaPopString` | `0x8117c40` | ✅ Có | `cb_pop_string` |

### 4.2 Thống kê các nhóm hàm Lua chưa triển khai (`❌ Chưa có`: 1.109 hàm)

| Nhóm tiền tố | Số hàm | Trạng thái | Mô tả |
|---|---|---|---|
| `Get*` | 250 | ❌ Chưa có | Đọc thông tin nhân vật, NPC, item, map, sự kiện |
| `(khác)` | 175 | ❌ Chưa có | Tiện ích, mini-game, hệ thống phụ khác |
| `TONG_*` | 123 | ❌ Chưa có | Bang hội (quản lý, quỹ, chức vụ, lãnh địa) |
| `Set*` | 101 | ❌ Chưa có | Gán trạng thái nhân vật, NPC, map, thời tiết |
| `Add*` | 54 | ❌ Chưa có | Thêm NPC, item, skill, hiệu ứng, thông báo |
| `BT_*` | 33 | ❌ Chưa có | Chiến trường Tống–Kim (`Battle`) |
| `TWS_*` | 29 | ❌ Chưa có | Thống kê/nhiệm vụ thế giới (`Task/World`) |
| `TONGM_*` | 27 | ❌ Chưa có | Thành viên bang hội |
| `NW_*` | 24 | ❌ Chưa có | Chiến trường/liên server (`NewWorld`/quốc chiến) |
| `LG_*` | 23 | ❌ Chưa có | Liên minh (`League`) |
| `Is*` | 19 | ❌ Chưa có | Kiểm tra điều kiện/trạng thái |
| `NPCINFO_*` | 15 | ❌ Chưa có | Đọc/chỉnh thuộc tính chi tiết của NPC |
| `Open*` | 15 | ❌ Chưa có | Mở giao diện/chức năng phía client |
| `Task*` | 15 | ❌ Chưa có | Hệ thống nhiệm vụ động |
| `OB_*` | 14 | ❌ Chưa có | Thao tác đối tượng (`Object` trên map) |

*(Tra cứu đầy đủ tên + địa chỉ + symbol của cả 1.244 hàm tại [re/dump/lua_functions.txt](re/dump/lua_functions.txt).)*

---

## Phần 5 — Đối chiếu Xa phu, Điểm dừng, Bến thuyền & Thổ Địa Phù (`jx_linux_y`, #49)

| Hàm C++ (`jx_linux_y`) | Địa chỉ | Hành vi xác minh |
|---|---|---|
| `KPlayer::UseTownPortal` | `0x080c6c20` | Chỉ chạy khi `m_FightMode != 0`; lưu `m_sPortalPos` (`SubWorldID`, `MpsX`, `MpsY`, `m_nTime = 0x708` = 1800 frame / 100s), dịch chuyển về `m_sDeathRevivalPos`, đặt `m_FightMode = 0`. |
| `KPlayer::BackToTownPortal` | `0x080c22d0` | Khi `m_sPortalPos.m_nTime > 0`, dịch chuyển về `m_sPortalPos`, xóa về `0`, đặt `m_FightMode = 1`. |
| `LuaUseTownPortal` | `0x08128af0` | Gọi `KPlayer::UseTownPortal`. |
| `LuaReturnFromTownPortal` | `0x08128ab0` | Gọi `KPlayer::BackToTownPortal`. |
| `g_GetPriceToStation` | `0x08112dc0` | `cur == next` trả `0`; đọc ô `(next + 1, cur + 1)` của `StationPrice.txt`. |
| `g_GetPriceToDock` | `0x08112bc0` | `cur == next` trả `0`; đọc ô `(next + 1, cur + 1)` của `WharfPrice.txt`. |
| `g_GetPriceToWayPoint` | `0x08112ac0` | **Không** chặn `cur == next` (vì StationID và WayPointID khác không gian ID); đọc ô `(wp + 1, station + 1)` của `WayPointPrice.txt`. |

---

## Phần 6 — Đối chiếu mã thuộc tính `KNpcAttribModify` / `KMagicAttrib.h` (#43)

Đối chiếu `KNpcAttribModify` trong `jx_linux_y` với `EquipBonuses` / `compute_equip_bonuses` trong `bins/gameserver/src/player.rs`:

| Mã (`attr_id`) | Tên gốc (`KMagicAttrib.h`) | Trạng thái Rust | Ghi chú |
|---|---|---|---|
| `56` / `166` | `attackrating_v` / `attackratingenhance_v` | ✅ Có | Cộng `ar` |
| `57` / `167` | `attackrating_p` / `attackratingenhance_p` | ✅ Có | Cộng `ar_pct` |
| `58` | `ignoredefense_p` | ✅ Có | Cộng `ignore_def` |
| `66` / `136` | `steallife_p` / `steallifeenhance_p` | ✅ Có | Hút sinh lực trong `apply_steal` |
| `67` / `137` | `stealmana_p` / `stealmanaenhance_p` | ✅ Có | Hút nội lực trong `apply_steal` |
| `68` / `138` | `stealstamina_p` / `stealstaminaenhance_p` | ✅ Có | Hút thể lực trong `apply_steal` |
| `69` / `145` | `knockback_p` / `knockbackenhance_p` | 🟡 Parse | Đã lưu `knockback_pct`, chưa kích hoạt hiệu ứng đẩy lùi |
| `70` / `146` | `deadlystrike_p` / `deadlystrikeenhance_p` | ✅ Có | Cộng `deadly_strike` (chí mạng) |
| `72` / `147` | `stun_p` / `stunenhance_p` | 🟡 Parse | Đã lưu `stun_pct`, chưa kích hoạt choáng từ trang bị |
| `85` / `86` | `lifemax_v` / `lifemax_p` | ✅ Có | Cộng sinh lực tối đa phẳng / `%` trong `recalc_equip_bonuses` |
| `88` | `lifereplenish_v` | ✅ Có | Hồi sinh lực |
| `89` / `90` | `manamax_v` / `manamax_p` | ✅ Có | Cộng nội lực tối đa phẳng / `%` trong `recalc_equip_bonuses` |
| `92` | `manareplenish_v` | ✅ Có | Hồi nội lực |
| `93` / `94` | `staminamax_v` / `staminamax_p` | ✅ Có | Cộng thể lực tối đa phẳng / `%` trong `recalc_equip_bonuses` |
| `96` | `staminareplenish_v` | ✅ Có | Hồi thể lực |
| `97..=100` | `strength_v` / `dexterity_v` / `vitality_v` / `energy_v` | ✅ Có | Cộng 4 chỉ số gốc |
| `101..=105` | `poisonres_p` / `fireres_p` / `lightingres_p` / `physicsres_p` / `coldres_p` | ✅ Có | Cộng kháng từng hệ |
| `106` / `108` / `110` | `freezetimereduce_p` / `poisontimereduce_p` / `stuntimereduce_p` | ✅ Có | Giảm thời gian đóng băng / trúng độc / choáng |
| `107` / `109` | `burntimereduce_p` / `poisondamagereduce_v` | 🟡 Parse | Đã lưu `burn_reduce`, `poison_dmg_reduce`, chưa áp vào tick cháy/độc |
| `111` | `fastwalkrun_p` | ✅ Có | Tốc độ di chuyển `%` |
| `112` | `visionradius_p` | ❌ Chưa có | Chưa có tầm nhìn phía server |
| `113` | `fasthitrecover_v` | ✅ Có | Thời gian phục hồi (`no_hurt_chance_pct` / `hurt_frames`) |
| `114` | `allres_p` | ✅ Có | Kháng tất cả |
| `115` / `116` | `attackspeed_v` / `castspeed_v` | ✅ Có | Tốc độ đánh / xuất chiêu |
| `117..=120` | `meleedamagereturn_v/p`, `rangedamagereturn_v/p` | ✅ Có | Phản đòn cận chiến / tầm xa |
| `121..=126` | `addphysicsdamage_v/p`, `add{fire,cold,lighting,poison}damage_v` | ✅ Có | Sát thương ngoại công |
| `127` / `128` | `slowmissle_b` / `changecamp_b` | ❌ Chưa có | Dành cho skill/trạng thái đặc biệt |
| `129..=133` | `{physics,cold,fire,poison,lighting}armor_v` | ❌ Chưa có | Khiên hấp thụ sát thương theo hệ |
| `134` | `damagetomana_p` | ✅ Có | Chuyển hóa sát thương thành nội lực |
| `135` | `lucky_v` | ✅ Có | May mắn |
| `139..=144` | `allskill_v`, `{metal,wood,water,fire,earth}skill_v` | ✅ Có | Cộng cấp kỹ năng (hỗ trợ `param3`) |
| `148` | `badstatustimereduce_v` | 🟡 Parse | Đã lưu `bad_status_reduce`, chưa gộp vào `reduce_frames` |
| `149` | `manashield_p` | 🟡 Parse | Đã lưu `mana_shield_pct`, chưa trừ mana thay máu |
| `150` / `151` | `adddefense_v` / `adddefense_p` | ✅ Có | Né tránh phẳng / `%` trong `defense()` |
| `152` | `fatallystrikeenhance_p` | 🟡 Parse | Đã lưu `fatally_strike`, chưa kích hoạt trọng kích |
| `153` / `154` | `lifepotion_v` / `manapotion_v` | ✅ Có | Thuốc hồi máu / mana (`apply_potion_template`) |
| `155..=160` | `{physics,cold,fire,lighting,poison,all}resmax_p` | ✅ Có | Nâng trần kháng trên `75%` (clamp `0..=100`) trong `resistances()` |
| `161` / `163` | `coldenhance_p` / `lightingenhance_p` | 🟡 Parse | Đã lưu `cold_enhance`, `light_enhance` |
| `162` | `fireenhance_p` | ✅ Có | Áp vào `fire_enh` trong `snapshot_equip_elem_damage()` |
| `164` | `poisonenhance_p` | ✅ Có | Rút ngắn chu kỳ độc trong `snapshot_equip_elem_damage()` |
| `165` | `magicenhance_p` | ❌ Chưa có | Chưa có sát thương ma pháp |
| `168..=172` | `add{physics,cold,fire,lighting,poison}magic_v` | ✅ Có | Sát thương nội công theo hệ |
| `176` | `expenhance_p` | ✅ Có | Tăng `%` EXP (mở rộng SHXT) |

*Đã bỏ khối cộng chỉ số viết cứng theo mã kỹ năng trong `compute_equip_bonuses` (tránh cộng nhầm kỹ năng chủ động `10`, `20`, `29`, `172` và tránh tính đúp kỹ năng bị động với `evaluate_skill_damage_with_passives`).*

### 6.1 Kiểm chứng trực tiếp với `jx_linux_y` (6.0 Bạch Kim, REA + Ghidra 12.2)

| Hàm C++ (`jx_linux_y`) | Địa chỉ | Kết quả decompile |
|---|---|---|
| `KNpcAttribModify::LifeMaxP` | `0x080ae440` | `m_CurrentLifeMax_Yin += (nValue[0] * m_LifeMax) / 100` (tính trên gốc `m_LifeMax`, đã sửa `recalc_equip_bonuses`) |
| `KNpcAttribModify::ManaMaxP` | `0x080ae2a0` | `m_CurrentManaMax_Yin += (nValue[0] * m_ManaMax) / 100` (tính trên gốc `m_ManaMax`, đã sửa `recalc_equip_bonuses`) |
| `KNpcAttribModify::StaminaMaxP` | `0x080adeb0` | `m_CurrentStaminaMax += (nValue[0] * m_StaminaMax) / 100` (tính trên gốc `m_StaminaMax`, đã sửa `recalc_equip_bonuses`) |
| `KNpcAttribModify::AttackRatingP` | `0x080ae710` | `m_CurrentAttackRating += (nValue[0] * m_AttackRating) / 100` |
| `KNpcAttribModify::AllresP` | `0x080ae790` | Cộng `nValue[0]` vào cả 5 `m_Current*Resist_Yin` |
| `KNpcAttribModify::AllResMaxP` | `0x080ad8a0` | Cộng `nValue[0]` vào cả 5 `m_Current*ResistMax` |
| `KNpcAttribModify::DeadlyStrikeP` | `0x080ae5c0` | `m_CurrentDeadlyStrike += nValue[0]` |
| `KNpcAttribModify::FireEnhanceP` | `0x080adb90` | `m_CurrentFireEnhance += nValue[0]` |
| `KNpcAttribModify::ManaShieldP` | `0x080ae1b0` | `m_CurrentManaShield += nValue[0]` |
| `KNpcAttribModify::PoisonDamageReduceV` | `0x080ae070` | **Trừ trực tiếp** `m_PoisonState.nValue[0] -= nValue[0]`; nếu `< 1` thì đặt `m_PoisonState.nTime = 0` (không phải chỉ số bị động) |
| `KNpcAttribModify::BurnTimeReduceP` | `0x080acac0` | **Stub rỗng** (`return;`, 5 byte) — không tự bịa công thức |
| `KNpcAttribModify::BadStatusTimeReduceV` | `0x080acab0` | **Stub rỗng** (`return;`, 5 byte) — không tự bịa công thức |
| `KNpcAttribModify::StunP` | `0x080ad810` | `0x48` (72): cộng vào `m_CurrentFatallyStrike` (lưu ý DWARF tráo tên với `FatallyStrikeP`) |
| `KNpcAttribModify::FatallyStrikeP` | `0x080ad870` | `0x47`/`0x98` (71/152): cộng vào `m_CurrentStunStrike`; áp dụng tại `KNpc::ReceiveDamage` (`0x080a1dd0`, `0xe4`): trừ thêm `max(0, 100 - res) * (life / 4) / 100` |
| `KNpcAttribModify::KnockBackP` | `0x080ae4d0` | `0x45`/`0x91` (69/145): `m_CurrentKnockBack += nValue[0]`; roll tại `KNpc::ReceiveDamage` (`0xc4`) |
| `KNpcAttribModify::ColdEnhanceP` | `0x080adbc0` | `0xa1` (161): `m_CurrentColdEnhance += nValue[0]` |
| `KNpcAttribModify::LightingEnhanceP` | `0x080adb60` | `0xa3` (163): `m_CurrentLightingEnhance += nValue[0]` |
| `KNpc::CalcColdAttribDamage` | `0x08092810` | `m_CurrentColdEnhance` cộng thẳng vào **thời gian làm chậm** (`nValue[1]`), **không** nhân `%` sát thương băng (`bIsPhysical != 0` dùng `max(nValue[1], eq_cold.nValue[1] + enh)`) |
| `KNpc::CalcLightAttribDamage` | `0x08092960` | `m_CurrentLightEnhance` kéo **min** lên sát **max**: `min = min + (max - min) * enh / 100`, **không** nhân `%` toàn bộ sát thương |
| `KNpc::CalcFireAttribDamage` | `0x08092c10` | `m_CurrentFireEnhance` nhân `%` vào **max** sát thương hỏa: `max = max + (max * enh) / 100` |
| `KNpc::AppendSkillEffect` | `0x08092d30` | Snapshot `KnockBack` (`0x45`/`0xc4`), `FatallyStrike` (`0x47`/`0xe4`), `StunStrike` (`0x48`/`0xf4`) cho cả kỹ năng nội/ngoại công |
| `KNpc::LoadDataFromTemplate` | `0x0809ffe0` | Sao chép 10 cột sát thương cơ bản từ `NpcS.txt` (`PhysicalDamageBase`, `PhysicalMagicBase`, `PoisonDamageBase`, `PoisonMagicBase`, `ColdDamageBase`, `ColdMagicBase`, `FireDamageBase`, `FireMagicBase`, `LightingDamageBase`, `LightingMagicBase`, định dạng `min|max`) vào `KNpc` (+`0x156c..+0x1590`); 5 cột `*DamageBase` cộng vào đòn ngoại công (`is_outer`), 5 cột `*MagicBase` cộng vào đòn nội công (`!is_outer`). `AuraSkillId`/`AuraSkillLevel` và `PasstSkillId`/`PasstSkillLevel` được áp theo phe / chỉ số quái |
| `LuaKillPlayer` | `0x08135e30` | Gây `200_000_000` sát thương vật lý lên chính người chơi qua `ReceiveDamage` (`ignore_defense = 1`, `ar = 50000`); nếu `m_FightMode == 0` thì `KNpc::DoDeath` (`0x0809def0`) giữ lại `1` sinh lực |
| `KNpc::DoKnockBack` | `0x08099b80` | Đẩy lùi theo hướng ngược từ kẻ đánh, dùng `TestMovePos` (`0x08099900`) để dừng ở vật cản, đặt trạng thái `do_knockback` (`0x18`) và thời lượng `nTime` (tối thiểu 1 frame), broadcast lệnh `0x18` |
| `KNpcAttribModify::ReturnresP` | `0x080acfc0` | `0xcd` (205): cộng vào `m_CurrentReturnResist`; trong `KNpc::CalcDamage` (`0x0809e790`), `damage_return` bị chặn kháng tối đa `0x5f` (95%) rồi áp tỷ lệ PK và `m_CurrentManaShield` |
| `KNpcAttribModify::FatallyStrikeResP` | `0x080ad840` | `0xad` (173): cộng vào `m_CurrentFatallyStrikeRes`, dùng ở `KNpc::ReceiveDamage` (`0x080a1dd0`, `0xe4`) cho cả quái và người chơi |
| `KProtocolProcess::StoreMoneyCommand` | `0x080f1ee0` | Gọi `KPlayer::CheckTrading` (`0x080bf4b0`) trước khi gọi `KItemList::ExchangeMoney` (`0x08076f50`) |
| `KItemList::ExchangeMoney` | `0x08076f50` | Từ chối chuyển tiền giữa hành trang và rương khi `m_FightMode != 0` |
| `LuaOpenBox` | `0x0813ee70` | Chỉ mở rương khi `m_FightMode == 0` (offset `0x15a0`) |
| `KNpc::CalcDamage` (`m_CurrentManaShield`) | `0x0809e790` | `nManaDmg = pct * dmg / 100`; tính **sau kháng**; nếu `mana >= nManaDmg` thì trừ cả `mana` lẫn `dmg`, nếu thiếu thì `mana = 0` và **không** giảm `dmg` |
| `PhysicsArmorV`..`LightingArmorV` (`129..=133`) | Minh Phụng `KNpc.cpp:2156-2225` | `jx_linux_y` không còn `ProcessFunc[0x81..=0x85]`; giữ trong Rust để tương thích dữ liệu SHXT cũ |

> Đã nối đầy đủ theo đúng `jx_linux_y` 6.0 Bạch Kim ở issue #96 (PR #98): `apply_mana_shield`, `apply_elemental_armor`, `apply_fatally_strike`, `roll_knockback`, `roll_stun_frames`, `CombatStatus::apply_poison_damage_reduce`, `cold_enhance` cộng vào `slow_frames` (`0x08092810`), và parse `129..=133` trong `compute_equip_bonuses`.

---

## Phần 7 — Đối chiếu kháng, hồi máu và `DoHurt` của quái (`jx_linux_y`, #76)

| Hàm C++ (`jx_linux_y`) | Địa chỉ | Hành vi xác minh |
|---|---|---|
| `KNpcTemplate::InitNpcBaseData` | `0x080bb000` | Đọc `HurtFrame` (mặc định `10`), `HitRecover` (mặc định `0`), `*ResistMax` (mặc định `0`). |
| `KNpcTemplate::InitNpcLevelData` | `0x080b8fb0` | Gọi `GetNpcLevelDataFromScript` với tham số mặc định `"0|0"` cho `LifeReplenish`, `FireResist`, `ColdResist`, `LightResist`, `PoisonResist`, `PhysicsResist`. |
| `KNpcTemplate::GetNpcLevelDataFromScript` | `0x080b8ec0` | Gọi Lua `GetNpcLevelData(nSeries, nLevel, szDataName, szParam)` rồi làm tròn `ROUND(lua_tonumber(...))` về `int`. |
| `KNpc::LoadDataFromTemplate` | `0x0809ffe0` | Sao chép `*Resist`, `*ResistMax`, `LifeReplenish`, `HitRecover`, `HurtFrame` từ template vào `KNpc`. |
| `KNpc::ProcessState` | `0x0809f6f0` | Hồi máu tự nhiên mỗi 10 khung (`m_LoopFrames % 10 == 0`): `m_CurrentLife = clamp(m_CurrentLife + m_CurrentLifeReplenish, 0, m_CurrentLifeMax)`. |
| `KNpc::DoHurt` | `0x08099270` | Bỏ qua khi đang `do_hurt`/`do_death` hoặc `HitRecover >= 100`. Tỉ lệ khựng là 50% (`0x31 < g_Random(100)`, khác bản `minhphung` bị cộng ngược `50 + HitRecover * 50 / 100`). Thời gian khựng `max(1, HurtFrame * (100 - HitRecover) / 100)`. |
| `KNpcGold::RecoverBackData` | `0x080b44e0` | Khôi phục đầy đủ cả 5 `*Resist`, 5 `*ResistMax` và `LifeReplenish` từ bản gốc (không đặt về `0`). |

---

## Phần 8 — Đối chiếu sinh vật phẩm & thuộc tính gốc (`jx_linux_y`, #65)

| Hàm C++ (`jx_linux_y`) | Địa chỉ | Hành vi xác minh |
|---|---|---|
| `KItemGenerator::Gen_MagicAttrib` | `0x08072a10` | Với `nGameVersion < 2` (SHXT): `nDecide = g_Random(100) / (nLucky / 5 + 1)`. Duyệt 6 khe (`slot & 1 == 0` là tiền tố), lọc `m_DropRate[nType] > nDecide`, `req_level <= ma_lv`, cùng ngũ hành và không trùng `nPropKind`. Chọn **đều** trong tập đã lọc (không theo trọng số, không nới cấp `+1/+2`). Quay đủ 3 tham số `aryRange[0..2]` độc lập trong `[nMin, nMax]`. |
| `KItemGenerator::Gen_Equipment` | `0x08072df0` | Giữ nguyên giá mẫu (`SetAttrib_CBR`), không nhân giá theo số dòng ma pháp. |
| `KItemGenerator::Gen_Quest` | `0x080716d0` | Lấy trực tiếp thuộc tính từ bảng `questkey.txt` (giá mặc định `0`). |
| `KNpcAttribModify::AddPhysicsDamageP` | `0x080b18a0` | Tham số 3 (`nValue[2].abs()`): `6` = mọi vũ khí, `7` = ám khí, `8` = cận chiến, `9` = tay không, `0..=5` = loại cận chiến cụ thể (`particular`). |
| `_lua_NewItem` | `0x0812d650` | `AddItem` 6 tham số (`iVar1 == 9` sau khi chèn version/seed/quality) đặt `nMagicLevel[0..5] = 0`, nên chỉ `luck` thôi không tự sinh dòng ma pháp. |

---

## Phần 9 — Đối chiếu công thức sát thương & skill 90 Cái Bang (Issue #91)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) và bảng `~/jxser_6_bachkim/server1/settings/skills.txt`, `script/skill/gaibang.lua`, `settings/npc/pkrate.ini`:

| Hàm / Dữ liệu | Địa chỉ | Kết luận từ 6.0 Bạch Kim | Cài đặt Rust |
|---|---|---|---|
| `KPlayer::GetEngergyDamage()` | `0x080bf2a0` | `return this->m_nCurEngergy;` — cộng điểm Nội công trực tiếp vào sát thương lửa và băng nội công. Bản `KNpc::GetEngergyDamage()` (`0x080927e0`) trả 0 khi không phải người chơi | `player.rs` (`evaluate_skill_damage_with_passives_and_energy`) |
| `KNpc::CalcFireAttribDamage(...)` | `0x08092c10` | `synergy_pct` (`nAddDamagePercent`) chỉ nhân lên `firedamage_v` gốc của skill. Sau đó: nội công (`bIsPhysical == 0`) cộng `m_MagicFireDamage` (`addfiremagic_v`) + `GetEngergyDamage()`; ngoại công (`bIsPhysical != 0`) cộng `m_CurrentFireDamage` (`addfiredamage_v`), **không** cộng `addfiremagic_v` hay Nội công | `player.rs` |
| `KNpc::CalcColdAttribDamage(...)` | `0x08092810` | Giống hàm lửa: nhân `synergy_pct` vào `colddamage_v`, rồi nội công cộng `addcoldmagic_v` + `GetEngergyDamage()` vào cả min và max, chỉ khi `colddamage_v` của skill > 0; ngoại công cộng `addcolddamage_v`, **không** cộng Nội công | `player.rs` |
| `KNpc::CalcPhysicsAttribDamage(...)` | `0x080925f0` | `base = (weapon_phys + add_phys_v) * (100 + enh_pct) / 100`, nhân `synergy_pct`, **rồi mới** cộng `GetWeaponEnhance()` (`addphysicsdamage_p`, ví dụ Bổng pháp) — không bị nhân chồng `synergy_pct` | `player.rs` |
| `KNpc::ReceiveDamage(...)` | `0x080a1dd0` | Không có hệ số +25% cho hệ Hỏa; áp giảm kháng ngũ hành tương khắc (`seriesdamage_p`, bảng `0x0808b420`: Kim→Mộc→Thổ→Thủy→Hỏa→Kim); chí mạng chỉ nhân đôi phần vật lý (bỏ cho nội công) | `combat.rs` (`apply_split_resist_channels`), `listen.rs` (`compute_npc_hit_damage`, `hit_deadly_pct`), `pk.rs` (`strike`) |
| `KNpc::CalcDamage(...)` | `0x0809e790` | Nhân `m_nPKDamageRate` (`pkrate.ini` `rate=20`) cho mọi đòn giữa người chơi | `pk.rs` (`PkConfig::scale`, `strike`) |
| `skills.txt` (357, 359, 389) | — | `ReqLevel = 80` cho cả 357/359/389; `ChildSkillNum` gốc là 3 (357) và 16 (359); `MisslesForm` trống mặc định = `0` (`Wall`); `Param2 = 65537` là 2 cờ 16-bit chứ không phải khoảng cách px; `addskillexp1` = `1` điểm/lần trúng; sát thương 357/389 = 100% (không có hệ số 80% của VLOFFLINE) | `data/*/settings/Skills.txt`, `player.rs` (`1..=20`, `resolved_at_level`, `mana_cost_at_level`, `skill_exp_gain_at_level`, `skill_exp_to_next_at_level`), `listen.rs` (`spawn_skill_missiles`, `attack`) |

---

## Phần 10 - Viền, nền ô và màu tên vật phẩm (client VLOFFLINE, `fyee`)

Đọc từ mã máy của `Game.exe` và `CoreClient.dll` trong client VLOFFLINE. Client gốc chưa được chạy để đối chiếu.

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| Viền chạy | `Game.exe` `0x405e30` (vệt sáng `0x406060`, pha màu `0x406270`) | Hai đường 1 px quanh món đồ. Vệt sáng dài nửa chu vi, gồm hai đuôi bằng nhau, chạy theo chiều kim đồng hồ 0,6 px mỗi khung hình. Khung nền đổi sắc 1/8 mỗi 2 khung hình | `item_face.rs` (`ring_gradient`, `draw_item_faces`) |
| Bảng màu viền | `Game.exe` `0x4c0028`, 48 byte mỗi loại | Loại 1 tím, loại 2 Hoàng Kim. Đồ trắng và xanh không có viền | `item_face.rs` (`PURPLE`, `HOANG_KIM`) |
| Vẽ ô trang bị, lưới đồ | `Game.exe` `0x40fbc0`, `0x40fdf0` | Đều gọi hàm viền ở trên, không xét đồ hỏng hay trỏ chuột. Lưới thụt vào `UnitBorder = 2`, ô trang bị không thụt | `inv_ui.rs`, `status_ui.rs`, `store_box_ui.rs` |
| Màu nền ô | `CoreClient.dll` `0x10077c3c` | Trỏ chuột, rồi không mặc được, rồi mặc được (`NormalColor`). Vật phẩm không phải trang bị không có nền | `item_face.rs` (`item_back`) |
| Màu tên | `CoreClient.dll` `0x10055640`, `0x10057750` | Hỏng 255,0,66; trắng 255,255,255; xanh 100,100,255; tím 170,30,255; Hoàng Kim 255,255,0 | `item_hover.rs` (`item_lines`) |

---

## Phần 11 - Ngoại hình đồ Hoàng Kim và màu tên đồ rơi (`jx_linux_y`, client VLOFFLINE, `9mch`)

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KItemChangeRes::LoadGoldEquipRes()` | `0x08071260` | Gọi `LoadEquipRes("\\settings\\item\\GoldEquipRes.txt", &m_GoldEquipMap)` | `npcres.rs` (`load_gold_equip_res_table`) |
| `KItemChangeRes::LoadEquipRes(...)` | `0x080710b0` | Đọc từ dòng 2: cột 1 `nItemIndex` (default 0), cột 2 `nResIndex` (**default `2` khi trống**), cột 3 `nPartPos` (default 0); key `(nPartPos << 16) \| (nItemIndex & 0xffff)` | `npcres.rs` (`parse_gold_equip_res`) |
| `KItemChangeRes::GetGoldEquipRes(nItemIndex, nPartPos)` | `0x08070dc0` | Gọi `GetEquipRes(nItemIndex, nPartPos, &m_GoldEquipMap)` | `npcres.rs` (`gold_equip_res`) |
| `KItemChangeRes::GetEquipRes(...)` | `0x08070cf0` | Tìm key `((nItemIndex & 0xffff) + 1) + (nPartPos << 16)`. Nếu không thấy và `nPartPos != 0`, **fallback** về `nPartPos = 0`; vẫn không thấy thì trả `-1` | `npcres.rs` (`gold_equip_res`) |

---

## Phần 12 - Trạng thái choáng & đóng băng (`KNpc::ProcessState`, `ly24`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2 và đối chiếu `settings/npcres/状态图形对照表.txt` (SHXT 2006):

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::ProcessState()` | `0x0809f6f0` | `m_FreezeState.nTime > 0`: giảm 1 mỗi frame, trả `nRet = 1` ở frame lẻ (tốc độ còn **1/2**). `m_StunState.nTime > 0`: giảm 1 mỗi frame, luôn trả `nRet = 1` (chặn hoàn toàn di chuyển/tấn công/hoạt ảnh). | `listen/mod.rs` (`active_visual_state_ids`), `listen/commands.rs` (`move`/`cast`/`attack`/`attack_player_target`), `client/src/main.rs` (`animate_player`, `animate_npcs`, remote player) |
| `Status50` (Hiệu quả choáng) | SHXT 2006 `状态图形对照表.txt` | `\spr\skill\补充\mag_spe_眩晕.spr` (`Head`, `Loop`, 10 frame, 10 fps). | Server gắn state ID `50` khi `now < stun_until`; client vẽ qua `StateGraphicCatalog` cho NPC, nhân vật mình và người chơi khác. |

---

## Phần 13 - Va chạm và tầm nổ `KMissle` (`oqhc`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KMissle::GetNpcSearcher(nRange)` | `0x0808bb00` | Truyền thẳng `nRange` ô (không chia 2) vào `KRegionSearcher::KRegionSearcher`. | `player.rs` (`cell_range_to_scene_px`) |
| `KRegionSearcher::GetNextNpcRound()` | `0x0810a4c0` | Kiểm tra hình tròn `dx*dx + dy*dy <= nRange * nRange` (mỗi ô = 32 scene px). | `player.rs` (`aoe_radius`), `listen/combat_tick.rs` (`spawn_skill_missiles`) |
| `KMissle::CheckCollision()` | `0x0808ca60` | Bỏ qua khi `m_nCurrentMapZ` ngoài `[1, 20]` hoặc `pNpc->m_Height > 20`; `m_nCollideRange < 2` dùng `FindNpc` / `CheckNearestCollision`; khi `m_nDamageRange == 1` đặt tâm nổ tại ô NPC bị chạm. | `listen/combat_tick.rs` (`tick_missiles`) |
| `KMissle::CheckNearestCollision()` | `0x0808bc00` | Quét bán kính 2 ô, kiểm tra khoảng cách offset trong từng ô (`cellWidth * 1024`). | (ghi nhận đối chiếu) |
| `KMissle::ProcessCollision(...)` | `0x0808ca10`, `0x0808c950` | Khi `m_ulDamageInterval != 0`: bỏ qua cả tick nếu `m_nLoopRate <= m_ulNextCalDamageTime`, sau đó cập nhật `m_ulNextCalDamageTime = m_nLoopRate + m_ulDamageInterval`. Dừng sớm khi `MS_DoVanish`. Phạm vi nhỏ hơn 1 không gây sát thương nổ. Vùng nổ dùng `GetNextNpcRound`. Nếu `DmgRange = 1` và đạn vừa chạm NPC, xét riêng ô của NPC. | `listen/combat_tick.rs` (`tick_missiles`) |
| `KRegionSearcher::GetNextNpc` | `0x08109fe0` | Vùng vuông theo ô: `abs(dx) < R` và `abs(dy) < R`. Với R từ 2 đến 4, cạnh lần lượt là 3, 5 và 7 ô. | `combat.rs` (`in_skill_cells`) |
| `KRegionSearcher::GetNextNpcRound` | `0x0810a4c0` | Vùng tròn theo ô: `dx² + dy² <= R²`. Ô đúng trên biên được tính. | `combat.rs` (`in_missile_damage_cells`) |
| `KMissle::DoCollision()` | `0x0808c670` | Gọi `KSkill::Collidsion` khi `m_byCollideEvent != 0`; nếu `m_byCollideVanish != 0` gọi `DoVanish(1)`, ngược lại về `MS_DoFly`. | `listen/combat_tick.rs` (`tick_missiles`) |

---

## Phần 14 - Sự kiện vòng đời `KMissle` (`woee`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KSkill::OnMissleEvent(usEvent, pMissle)` | `0x081057e0` | `usEvent=1` (`Start`) trả `0`; `2` (`Fly`), `3` (`Collide`), `4` (`Vanish`). Kiểm tra `pLauncher->m_SubWorldIndex == pMissle->m_nSubWorldId`, `EventSkillLevel` (`-1` → kế thừa `m_ulLevel`), `1 <= lv < 64`, gốc tọa độ theo `m_bByMissle`. | `player.rs` (`event_skill_for`), `listen/combat_tick.rs` (`tick_missiles`) |
| `KSkill::Collidsion(pMissle)` | `0x08105ae0` | Gọi `OnMissleEvent(3, pMissle)`. | `listen/combat_tick.rs` (`tick_missiles`) |
| `KMissle::DoVanish(bCheckVanishEvent)` | `0x0808c540` | Chống gọi lặp bằng `m_eMissleStatus != MS_DoVanish`; nếu `bCheckVanishEvent != 0 && m_bVanishedEvent != 0` thì gọi `KSkill::Vanish`. | `listen/combat_tick.rs` (`tick_missiles`) |
| `KSkill::CastChildSkill(...)` | `0x08105db0` | `m_nChildSkillLevel == -1` → dùng `this->m_ulLevel`, kiểm tra `1 <= lv < 64`, giữ `nParent` và `eParentType` khi có. | (ghi nhận đối chiếu cho `8jtw` / `570r`) |

---

## Phần 15 - Di chuyển `KMissle::OnFly` / `StepFly` và biên vùng (`nf3h`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KMissle::OnFly()` | `0x0808d8e0` | Xử lý `m_nInteruptTypeWhenMove == 2` (dừng khi người bắn di chuyển), gia tốc trục Z, gating `m_ulDamageInterval`, gọi `StepFly` theo từng bước `MAX_MOVE_PERSTEP` cho `MISSLE_MMK_Line` và `DoCollision` / `DoVanish`. | `listen/combat_tick.rs` (`tick_missiles`) |
| `KMissle::StepFly(nMoveSpeed, bCheckColide)` | `0x0808cbd0` | Các `MoveKind` theo enum `eMissleMoveKind` (DWARF): `0` (`Stand`), `1` (`Line`), `3` (`Circle`), `4` (`Helix`, góc 64 hướng `0..=63`, bán kính mở rộng dần), `5` (`Follow`), `7` (`Parabola`), `100` (`RollBack`), `101` (`Toss`). | `listen/combat_tick.rs` (`tick_missiles`) |
| `KMissle::PrePareFly()` | `0x0808d470` | `RollBack`: tính mốc quay đầu `start + (life - start) / 2`; đạn đảo hướng đúng một lần tại mốc này. | `listen/combat_tick.rs` (`MOVE_ROLL_BACK`) |
| `KSkill::CastExtractiveLineMissle(...)` | `0x08106c30` | `Parabola`: `HeightSpeed = (khoảng cách / Speed - 1) * Zacc / 2`. Mỗi tick `Height += HeightSpeed`, `HeightSpeed -= Zacc`, `Z = Height >> 10`. | `listen/combat_tick.rs` (`spawn_skill_missiles`, `MOVE_PARABOLA`) |
| `KMissle::CheckCollision()` | `0x0808ca60` | `Z > 20`: không va chạm. `Z < 1`: đạn biến mất, chỉ nổ khi `AutoExplode != 0`. Rust chỉ áp dụng cho `Parabola`. | `listen/combat_tick.rs` (`tick_missiles`) |
| `KSkill::Cast(...)` | `0x08105b70` | Dispatch chặt theo `m_eSkillStyle`: chỉ `SKILL_SS_Missles` (`SkillStyle == 0`) mới vào `CastMissles`. Rust dùng chung cho mọi phái qua `SkillDef::uses_server_missiles()` (loại `SkillStyle != 0`, `BaseSkill == 0`, `ClientSend`, buff/heal và bùa). | `player.rs` (`uses_server_missiles`), `listen/commands.rs`, `listen/combat_tick.rs` |
| `KSkill::CastSpread(...)` | `0x08105f00` | Đạn thứ `i` lệch `(i - ChildSkillNum / 2) * Param1` bước (chia nguyên `n / 2`), một vòng có 64 bước; `skill_param1_v`/`skill_param2_v` ghi đè `Param1`/`Param2` theo cấp. Áp dụng chung server & client (#252, #336). | `player.rs` (`resolved_at_level`), `listen/combat_tick.rs`, `client/src/jx_features.rs` |
| `KMissle::Activate()` | `0x0808de30` | Đạn mất, không có sự kiện, khi người đánh thoát, đổi map, đổi phe hoặc đổi chế độ PK. `FlyEvent` chạy khi `(life - start) % FlyEventTime == 0`, gồm cả tick bay đầu tiên. Rust áp dụng chung cho mọi đạn `exact` (#252). | `listen/combat_tick.rs` (`tick_missiles`) |
| `KMissle::ProcessCollision(...)` | `0x0808c950` | Bộ đếm `DamageInterval` bắt đầu khi có va chạm. Lần tiếp theo ở tick `t + d + 1`. Rust áp dụng chung cho mọi đạn `exact` (#252). | `listen/combat_tick.rs` (`tick_missiles`) |
| `KMissle::DoCollision()` | `0x0808c670` | `CollideEvent` chạy một lần cho mỗi bước va chạm. Đạn xuyên qua hai ô có quái gọi hai lần, kể cả trong cùng một tick. | `listen/combat_tick.rs` (`tick_missiles`) |
| `KSkill::CastZone(...)` | `0x08107340` | `Zone`, `AtTarget`, `AtFirer`: kiểm tra `m_bBaseSkill != 0`, `ChildSkillNum = n` tạo lưới `n x n` cách nhau 32 px, góc đầu lùi `n * 32 / 2` px. Khi sự kiện gọi từ đạn, tâm lưới là vị trí của đạn. Rust áp dụng chung cho mọi đạn `exact` (#252). | `listen/combat_tick.rs` (`spawn_skill_missiles`) |
| `KSkill::CastMissles(...)` | `0x081039e0` | `SKILL_MF_AtFirer`: đạn nằm tại chân người đánh, không cần mục tiêu. Năm bẫy Đường Môn (303, 345, 347, 349, 351) dùng dạng này với `MoveKind = 0`: nằm yên đến khi quái vào phạm vi va chạm rồi gọi `CollideEvent`, hết giờ thì mất và không nổ. Rust đặt cả năm bẫy cách 2 ô trước mặt người đánh theo quyết định của chủ dự án (khác bản gốc). | `listen/commands.rs` (`lay_trap`), `listen/combat_tick.rs` (`LaidTrap`) |
| `KMissle::CheckBeyondRegion(dx, dy)` | `0x0808c1d0` | Kiểm tra vùng mới khi đạn bước qua ranh giới `16×32` ô; trả `0` khi `nNewRegion < 0` (xóa đạn sạch, không kích hoạt sát thương va chạm). | `listen/combat_tick.rs` (`is_in_loaded_region`) |

---

## Phần 16 - Tham số AI, `Skill1..4` và hàm nền `KNpcAI` (`hb2r`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpcTemplate::InitNpcBaseData` | `0x080bb000` | Đọc `WalkSpeed` (mặc định `5`), `AttackSpeed` (`20`), `CastSpeed` (`20`), `RunSpeed` (`10`), `AIMaxTime` (`25`), `ActiveRadius` (`30`), `VisionRadius` (`40`). | `combat.rs` (`NpcTemplateTable::load`) |
| `KNpcTemplate::InitNpcLevelData` | `0x080b8fb0` | Đọc `Skill1..4` / `Level1..4`, `AIMode`, `AIParam1..9`, `AuraSkillId/Level`, `PasstSkillId/Level` (hỗ trợ chuỗi `"base\|slope"` qua `GetNpcLevelDataFromScript`). | `combat.rs` (`NpcTemplate`, `NpcInstance`, `parse_pipe_base_int`, `eval_pipe_level_expr`) |
| `KNpcAI::CommonAction()` | `0x080a6210` | `m_Kind == 3` (`dialoger`) gửi `do_stand`; ngược lại 80% đi về gốc `(m_OriginX, m_OriginY)`, 20% (`g_Random(100) > 79`) đi lệch ngẫu nhiên trong `m_CurrentActiveRadius / 2` (số lẻ lấy âm). | `combat.rs` (`NpcInstance::common_action`) |
| `KNpcAI::KeepActiveRange()` | `0x080a64a0` | Nếu khoảng cách bình phương tới gốc `> m_ActiveRadius²` thì thu `m_CurrentActiveRadius = m_ActiveRadius >> 1`; nếu `> m_CurrentActiveRadius²` trả `TRUE` (đi về gốc), ngược lại khôi phục `m_CurrentActiveRadius = m_ActiveRadius` và trả `FALSE`. | `combat.rs` (`NpcInstance::keep_active_range`) |
| `KNpcAI::Flee(nIdx)` | `0x080a6330` | Tính `ratio = (x1 << 10) / (x1 + 1 + y1)`, `xHeft = (ratio * 100) >> 10`, `yHeft = ((0x400 - ratio) * 100) >> 10`, bước ra xa `(x2, y2)` theo dấu từng trục. | `combat.rs` (`NpcInstance::flee_target`) |

---

## Phần 17 - `DoHurt` người chơi và xác minh trạng thái thiêu đốt (`ecs8`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm / Trạng thái | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::DoHurt(nAntiHitRecover)` | `0x08099270` | Dùng chung cho cả người chơi và quái: bỏ qua nếu đang `do_hurt`/`do_death` hoặc `HitRecover >= 100`; tỉ lệ 50% (`g_Random(100) > 49`); thời gian khựng `max(1, HurtFrame * (100 - HitRecover) / 100)`. | `combat.rs` (`CombatStatus::try_do_hurt`, `CombatStatus::is_locked`), `pk.rs` (`strike`), `listen/commands.rs` |
| `m_BurnState` (thiêu đốt) | `0x0809f6f0` | **Không tồn tại** trong `KNpc::ProcessState` (chỉ có `m_FreezeState`, `m_StunState`, `m_PoisonState`). Tương tự `KNpcAttribModify::BurnTimeReduceP` (`0x080acac0`) là stub rỗng 5 byte. | Không cài đặt trạng thái thiêu đốt giả. |
| `状态图形对照表.txt` | SHXT 2006 | `Status1..5` là cờ nội bộ `Special` (Choáng = `Status50` `\spr\skill\补充\mag_spe_眩晕.spr`, Độc, Băng, Đốt stub, Hỗn loạn); `Status6..107` là hiệu ứng bùa/buff/aura được nối qua `state_special_id`. | `listen/mod.rs` (`active_visual_state_ids`) |

---

## Phần 18 - Cơ chế ghi đè bùa chú (`KNpc::SetStateSkillEffect`, `6w37`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::SetStateSkillEffect(...)` | `0x080a11b0` | Với cùng `nSkillID`: nếu `nLevel < existing.level` thì bỏ qua; bằng cấp thì làm mới thời gian; lớn hơn thì ghi đè. **Không** sửa ngược `m_PoisonState` đang chạy. | `combat.rs` (`CombatStatus::apply_curse`, `curse_def_add`, `curse_walk_speed_p`), `pk.rs`, `player.rs` |

---

## Phần 19 - Giới hạn kháng chung (`KNpc::CalcDamage`, `KNpc::CalcCurRes`, `5ufx`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::CalcDamage(...)` | `0x0809e790` | Giới hạn trên của cả 5 kháng và `m_CurrentReturnResist` đều là `0x5f = 95` cho cả PvE lẫn PvP. | `combat.rs` (`MAX_RESIST_CAP = 95`, `MIN_RESIST_FLOOR = -150`, `mitigate_channel`), `pk.rs` (`strike`) |
| `KNpc::CalcCurRes(nCurRes, nCurResMax)` | `0x08090320` | Nếu `nCurRes > nCurResMax` thì `nCurRes = (nCurRes - nCurResMax) * (95 - nCurResMax) / 400 + nCurResMax`. | (ghi nhận đối chiếu) |
| `apply_equip_elem_effect` | `combat_tick.rs` | Kháng độc trang bị chỉ trừ 1 lần lúc áp vào `status.apply_poison_mix` (xóa bản trộn độc lặp thứ 4). | `listen/combat_tick.rs` |

---

## Phần 20 - 6 kiểu AI quái (`KNpcAI::ProcessAIType01..06`, `47l4`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Hành vi chính |
|---|---|---|
| `KNpcAI::ProcessAIType01` | `0x080a8e70` | Chủ động; chọn skill `1..=4` theo `AIParam[1..=4]`; ngoài tầm dùng `AIParam[5]` (đứng) / `AIParam[6]` (đi tuần). |
| `KNpcAI::ProcessAIType02` | `0x080a8b40` | Chủ động; máu `< AIParam[1]%` và roll `< AIParam[2]`: hồi máu Skill 1 (nếu chưa quá `AIParam[9]`) hoặc `Flee`; đánh bằng skill `2..=4` theo `AIParam[4..=6]`. |
| `KNpcAI::ProcessAIType03` | `0x080a88a0` | Chủ động; máu thấp: đánh liều Skill 1 (`AIParam[3]`) hoặc `Flee`; đánh bằng skill `2..=4` theo `AIParam[4..=6]`. |
| `KNpcAI::ProcessAIType04` | `0x080a8170` | Bị động (không tự quét); trong chiến đấu giống Type 01. |
| `KNpcAI::ProcessAIType05` | `0x080a7f00` | Bị động; trong chiến đấu giống Type 02 (hồi máu Skill 1 hoặc `Flee`). |
| `KNpcAI::ProcessAIType06` | `0x080a7d10` | Bị động; trong chiến đấu giống Type 03 (Skill 1 liều hoặc `Flee`). |

---

## Phần 21 - Chọn kỹ năng tầm xa & mục tiêu AI (`k71u`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpcAI::KeepAttackRange(nEnemy, nRange)` | `0x080a7020` | Chọn điểm quanh mục tiêu ở khoảng cách `nRange` theo 1 trong 4 góc phần tư ngẫu nhiên. | `combat.rs` (`NpcInstance::keep_attack_range`) |
| `KNpcAI::FollowAttack(i)` | `0x080a72c0` | `dist² <= 0x400` thì lùi/điều chỉnh vị trí qua `KeepAttackRange`; trong cả `AttackRadius` lẫn `VisionRadius` và không ẩn thân thì gửi `do_skill`; ngược lại bước tới cách `min(atk_r, vis_r) / 2`. | `combat.rs` (`NpcInstance::follow_attack`) |
| `KNpcAI::CheckAttackTarget()` | `0x080a3640` | Chuyển mục tiêu về `m_nLastDamageIdx` khi `m_Kind == 0`; xóa mục tiêu nếu chết/hồi sinh hoặc người chơi tắt chiến đấu (`m_FightMode == 0`). | `combat.rs` (`NpcInstance::check_attack_target`, `is_hostile_camp`) |

---

## Phần 22 — Vật phẩm nhiệm vụ và vật thể bản đồ trong Lua (`jx_linux_y`, nhiệm vụ Thúy Yên)

| Hàm C++ (`jx_linux_y`) | Địa chỉ | Hành vi xác minh |
|---|---|---|
| `LuaHaveItem` | `0x0812c7b0` | Gọi `KItemList::IsTaskItemExist` (`0x08078160`) và trả về đúng `1` hoặc `0`, không trả về số lượng. Script so sánh `HaveItem(x) == 1`, nên trả về số lượng sẽ làm kẹt nhiệm vụ khi người chơi có 2 vật phẩm. |
| `LuaGetTaskItemCount` | `0x0812cc30` | Tên Lua là `GetItemCount`. Gọi `KItemList::GetTaskItemNum` (`0x080780e0`) và trả về số lượng. |
| `LuaSetObjPropState` | `0x0811cfc0` | Tên Lua là `SetPropState`. Không có tham số thì trạng thái là `1`; có tham số thì là `tham số != 0`. Gọi `KObj::SetState(state, 0)` (`0x080bc8d0`) trên vật thể đang chạy script. **Rust còn là stub**: vật thể đã nhặt không biến mất. |

---

## Ghi chú bổ sung từ sh4n (`9mch`, `lfn4`, `1r6q`, `9hqy`, `tozz`, `yaia`, `yfwc`)

| `KItemList::GetFeatureType(...)` | `0x08077410` | Đồ Hoàng Kim chỉ lấy bộ phận từ `GetGoldEquipRes`, không theo loại và cấp của món | `npcres.rs` (`appearance_from_equipped_with_gold`) |
| `KItemChangeRes::GetGoldEquipRes(...)`, `GetEquipRes(...)` | `0x08070dc0`, `0x08070cf0` | Khóa là `nRecordIndex + 1`, tức số dòng tính từ 1 của `goldequip.txt`. Kết quả là mã bộ phận trừ 2. Không có dòng cho vị trí bộ phận thì dùng dòng vị trí 0 | `npcres.rs` (`gold_equip_res`) |
| `KItemChangeRes::LoadEquipRes(...)` | `0x080710b0` | Dòng không có mã bộ phận được đọc là 2, tức bộ phận 0. Mũ, áo và vũ khí trong 207 món SHXT đều có mã. Cột 3 là vị trí bộ phận, bảng của VLOFFLINE chỉ dùng vị trí 0 | `npcres.rs` (`parse_gold_equip_res`) |
| `KObjSet::MakeObjItemInfo(...)` | `0x080be550` | Màu tên trong `ObjNameColor.ini`: Hoàng Kim 2, tím 4, có dòng ma pháp 3, còn lại 0. Tiền là 0 | `main.rs` (`drop_label_color`) |
| Nạp và vẽ màu tên đồ rơi | `CoreClient.dll` `0x100624da`, `0x10062410`, `0x10060a89` | Tên vẽ bằng màu đã lưu, không đổi khi trỏ chuột | `main.rs` |

---

## Phần 12 - Đồ tím (`jx_linux_y`, client VLOFFLINE, `lfn4`)

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KItemGenerator::Gen_EnchasableEquipment(...)` | `0x08073120` | Đồ gốc không dòng, chép 6 `nGeneratorLevel`. Giá trị dương là số dòng (tính từ 1) của `magicattriblevel.txt`. Dừng ở ô đầu tiên nhỏ hơn 1. `detail = 11` không có ô | `item.rs` (`build_purple`) |
| `isMagicMatchEquip`, `isMagicMatchSeries` (`equip_enchase.lua`, server 6.0) | - | Dòng hợp khi cột loại trang bị và cột ngũ hành đều lớn hơn 0. Nhẫn, dây chuyền, ngọc bội không có dòng nào. Phòng cụ hệ Kim và Mộc chỉ có 2 dòng ẩn | `item.rs` (`EnchaseRow::fits`) |
| Màu dòng trong bảng gợi ý | `CoreClient.dll` `0x10056779`-`0x10056bc7` | Dòng hiện và dòng ẩn đã kích: xanh 100,100,255 (đồ xanh), 170,30,255 (tím), 255,255,0 (Hoàng Kim). Dòng ẩn chưa kích: 120,120,120, 170,135,184, 123,125,90 | `item_hover.rs` (`magic_colors`) |
| Ô trống | `CoreClient.dll` `0x100566a8` | Mỗi ô trống hiện "Chưa khảm nạm" màu 255,255,0 | `item_hover.rs` (`item_lines`) |
| `KItem::Script_GetRepairPrice(...)` | `0x0806ef10` | Giá sửa đồ tím nằm trong `script/item/repairitem.lua` của server 6.0. Chưa làm: server Rust còn dùng công thức của đồ xanh | - |

## Phần 13 - Luật khảm nạm (`jx_linux_y`, `1r6q`)

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KProtocolProcess::c2sFoundryRequest(int, BYTE*)` | `0x080f5b30` | Gói tin: loại thao tác 0-6, nguyên liệu chính theo thứ tự ô, tối đa 8 nguyên liệu phụ, cờ xem trước, cấu hình nguyên liệu. Số nguyên liệu chính (`0x08251880`): 3, 3, 3, 3, 2, 3, 8. Gọi `MatchRule`, đúng (9) thì gọi `KScriptEnchaser::EnchaseItem`. Trả về loại, mã kết quả, vật phẩm mới | `enchase.rs` (`request`) |
| `KFoundryTollgate::MatchRule` và các hàm luật | `0x08164e30`; bảng `0x08258100` | 0 tinh luyện `0x08165420`, 1 nâng Huyền Tinh `0x081673b0`, 2 nâng khoáng thạch `0x081671e0`, 3 trích `0x08166d20`, 4 tạo phôi `0x08166a30`, 5 khảm `0x08166580`, 6 Hoàng Kim (ngoài phạm vi). Thiếu ô: 4. Sai loại: 8. Khác cấp: 5. Khoáng thạch ẩn khác hệ với trang bị: 7. Bản gốc không kiểm tra nguyên liệu phụ ở server; Rust từ chối nguyên liệu phụ sai để người chơi không mất đồ | `lua_vm/enchase.rs` (`EnchaseRules::check`) |
| `KFoundryTollgate::IsAccord` | `0x08164d30` | So `Genre`, `Quality`, `DetailType`, `PtcType` trong `foundryresdemand.ini` (-1 hoặc bỏ trống là bất kỳ). Chồng nhiều hơn 1 chỉ hợp khi `Stackable=1` | `EnchaseRules::fits` |
| `KScriptEnchaser::EnchaseItem` | `0x08168680`, `0x08168b30` | Gọi `Compound(chính, phụ, xem trước)` của script trong `compoundscript.txt`, nhận về vật phẩm và mã kết quả | `run_enchase` |
| `KItemValuator::CalcItemValue` | `0x08169900`, `0x08169d30` | Chọn dòng của `itemvaluescript.txt`, gọi `CalcItemValue(phiên bản, phẩm chất, genre, detail, particular, cấp, hệ, may mắn, 6 cấp dòng, 24 số dòng, tham số)`. Vật phẩm xếp chồng nhân theo số lượng | `item_value` |
| `ITEM_CalcItemValue`, `AddItemEx`, `RemoveItemByIndex` | `0x0816b470`, `0x0812dd20`, `0x081270e0` | Chỉ sửa bàn khảm nạm tạm, `enchase.rs` chuyển kết quả vào hành trang trong một bước | `lua_vm/enchase.rs` |
| `GetItemProp`, `GetItemAllParams`, `GetItemParam`, `GetItemMagicAttrib` | `0x081399a0`, `0x0811a1a0`, `0x08117530`, `0x08138770` | Khoáng thạch có thuộc tính giữ mã thuộc tính ở `nGeneratorLevel[0]` | `lua_vm/enchase.rs` |
| `TabFile_Search` | `0x0815f8b0` | `(file, cột, giá trị, dòng đầu = 2)`, trả về dòng đầu tiên khớp hoặc -1. Cột là tên hoặc số | `lua_vm/api/misc.rs` |

- Mã vật phẩm của server 6.0 và client SHXT 2006 (`6,1,x`): Huyền Tinh 147, khoáng thạch trống 149-154, khoáng thạch có thuộc tính 200-205. VLOFFLINE dùng mã nhỏ hơn 1.
- Phí và tỉ lệ nằm trong script. Trong script, phẩm chất 0 là đồ trắng hoặc xanh, 1 là Hoàng Kim, 2 là đồ tím.
- Trích thuộc tính và tinh luyện luôn thành công: nguyên liệu rẻ nhất cũng đủ giá trị của cấp 1.
- Bản gốc tạo lại đồ tím từ số ngẫu nhiên cũ nên chỉ số gốc và các dòng cũ không đổi. Rust chép các giá trị đó sang.
- Giới hạn giá trị mỗi ngày (`GetGlbValue` 32-34) giữ trong bộ nhớ của server.
- Công tắc `AllowCheTaoDoTim` nằm trong file cấu hình riêng của server 6.0. Rust đặt giá trị 1.

## Phần 14 - Cửa sổ khảm nạm (`Game.exe` của VLOFFLINE, `9hqy`)

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `LuaFoundryItem` (`FoundryItem()`), `jx_linux_y` | `0x08128450` | Báo client mở cửa sổ. Thợ rèn gọi qua `onFoundryItem` | `lua_vm/api/item.rs` (`cb_foundry_item`), dòng `enchase_open` |
| Nạp 5 trang | `0x47a350`-`0x47b850` | `分页图谱` (Nâng cấp), `分页合成` (Tinh luyện), `分页提取` (Lấy), `分页打造` (Chế tạo), `分页镶嵌` (Khảm nạm). `UiCompoundItem_*.ini` không được dùng | `enchase_ui.rs` (`Page::load`) |
| Menu của thẻ Tinh luyện | `0x47c600` | Ba mục: luyện Huyền Tinh (thao tác 0), nâng Huyền Tinh (1), nâng khoáng thạch (2) | `enchase_ui.rs` (`MENU`) |
| Xem tỷ lệ | `0x47d100` | Gửi `preview%d`; server trả phí và tỉ lệ bằng tin chat, không trừ gì | `enchase_preview`, `lua_vm/enchase.rs` (`preview_enchase`) |

- Trong script 6.0, `previewProb` trả về ngay nên không có số liệu. Rust chạy chính `Compound`, thay bước cuối `finalCompound` bằng phần đọc tỉ lệ mà script đã tính.
- Thẻ Nâng cấp của VLOFFLINE nâng cấp trang bị, là hệ thống đời sau. Ở đây thẻ này nâng 3 Huyền Tinh hoặc 3 khoáng thạch: hai viên ở ô lớn, một viên ở ô nhỏ.
- Nguyên liệu vẫn nằm trong hành trang trên server cho đến khi thao tác xong. Client chỉ ẩn chúng khỏi hành trang.

## Phần 15 - Cửa sổ giao dịch (`Game.exe` của VLOFFLINE, `yaia`)

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KUiTrade::LoadScheme` | `0x45e5b0` | Đọc `UiTrade.ini`. 5 thẻ hành trang rộng 30x22, cách nhau 34 px, nằm trên ô hành trang 23 px | `trade_ui.rs` (hằng số, có test so với ini) |
| `KUiTrade::UpdateOperData` | `0x45f050` | Chọn dòng trạng thái và nút được bấm, xem bên dưới | `trade_ui.rs` |
| Nút thêm và bớt tiền | `0x45e930` | Mỗi bước 1 lượng, lặp lại khi giữ nút | `trade_ui.rs` |
| Lời mời giao dịch | `0x4ac9f4` | "... mời được giao dịch với bạn." | `team_ui/mod.rs` |
| `KItemList::Init`, `jx_linux_y` | `0x080778f0` | Khung giao dịch của mỗi bên rộng 8x4 ô | `trade.rs` (`room_cell`) |

- Dòng trạng thái theo thứ tự: mình đã xác nhận là "Chờ xác nhận"; đối phương đã xác nhận là "Đối phương đã xác nhận"; đối phương đã khóa là "Đối phương đã khóa giao dịch"; còn lại là "Chờ đối phương khóa giao dịch".
- Nút Xác nhận chỉ bấm được khi hai bên đã khóa. Sau khi mình khóa, hành trang, khung đồ và tiền của mình không đổi được.
- Hình nền có sẵn chữ "Chờ xác nhận" trên thanh trạng thái. Rust xóa chữ này khi nạp hình để dòng trạng thái đọc được.
- `UiTradeConfirmWnd.ini` là hộp mua, bán và sửa của cửa hàng, không thuộc cửa sổ giao dịch.

## Phần 16 - Cửa sổ Kỳ Trân Các (`Game.exe` và `CoreClient.dll` của VLOFFLINE, `yfwc`)

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KUiSuperShop::LoadScheme` | `0x45c0d0`, `0x45c4e0` | Đọc `UiSuperShop.ini`. Có tối đa 8 thẻ, thẻ sau cách thẻ trước 1 px. Mỗi trang 15 món: 3 cột, 5 hàng | `ktc_ui.rs` (hằng số, có test so với ini) |
| Mở cửa sổ | `0x45ccb0` | Mở hành trang, rồi đưa Kỳ Trân Các lên trên | `window_drag.rs` |
| Trang và nút | `0x45cd90`, `0x45cfd0` | Chữ `%d/%d`, hoặc `_/_` khi không có hàng. Chọn thẻ thì về trang đầu | `ktc_ui.rs` |
| Điền một món | `0x45d6e0` | "Giá gốc:" và "Giá thực:". Hình giảm giá chỉ hiện khi giá thực thấp hơn giá gốc | `ktc_ui.rs` |
| Nút Mua | `0x45dfa0` | Mở hộp mua cho món đó. Nút Giỏ hàng mở lại hộp này | `ktc_ui.rs` |
| `KUiShoppingCart` | `0x45cb60`, `0x45dbb0` | Chỉ giữ một món. Món khác thì số lượng về 1. Enter xác nhận, Esc đóng | `ktc_ui.rs` |
| Tính tiền | `0x45b2a0` | Nút Xác nhận chỉ bấm được khi đủ tiền và số lượng lớn hơn 0. Tiền còn lại âm thì đổi màu | `ktc_ui.rs` |
| Chữ số tiền | `0x413e60` | Đơn vị theo loại tiền: 1 Xu, 2 p.duyên, 3 d.vọng, 4 t.lũy, 5 vinh dự, 6 uy danh, còn lại lượng | `ktc_ui.rs` (server trừ lượng) |
| Vẽ hàng trong ô 22x22 | `CoreClient.dll` `0x10093ab9`, `0x10093f10` | Hình không quá 20 px thì đặt giữa ô, lớn hơn thì thu nhỏ | `ktc_ui.rs` (`icon_size`) |

- Tên thẻ là cột đầu của `buysell.txt` trong VLOFFLINE. Bảng của SHXT 2006 không có tên.
- Server bán tối đa 20 món cho mỗi lệnh `buy`, trang bị chỉ 1 món. Hộp mua chia số lượng thành nhiều lệnh.
- Chưa đọc cách `0x10093f10` giữ tỉ lệ khi thu nhỏ. Rust giữ đúng tỉ lệ của hình.

## Phần 17 - Bảng gợi ý kỹ năng (`Game.exe` và `CoreClient.dll` của VLOFFLINE, `536x`)

| Hàm / Dữ liệu | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| Hiện bảng gợi ý | `Game.exe` `0x40f910`, `0x402230`, vẽ ở `0x401be0` | Một khung chung cho vật phẩm và kỹ năng | `item_hover.rs` (`sync_item_hover`) |
| Lấy hình | `CoreClient.dll` `0x10076fe3` | Chỉ nhận loại 4-12. Kỹ năng là loại `0x10003`, nên bảng gợi ý kỹ năng không có hình | `item_hover.rs` (`Tip::of_skill`) |
| `KSkill::GetDesc` | `CoreClient.dll` `0x1000b1d0`, gọi từ `0x10076fa9` | Thứ tự dòng, dòng trống và màu. Mô tả xuống dòng sau mỗi 32 ký tự | `skill_tooltip.rs` (`SkillTipSource::lines`) |
| Chỉ số theo cấp | `CoreClient.dll` `0x1000c0b0` | Né tránh, tương khắc, tiêu hao, phạm vi, thuộc tính, kỹ năng con, kỹ năng được hỗ trợ | `skill_tooltip.rs` (`stats`) |
| `ParseAttribute` | `CoreClient.dll` `0x1000dcc2`-`0x1000e232` | Mỗi thuộc tính sát thương có một ô cố định, ô quyết định thứ tự dòng. Thuộc tính có thời gian giữ thứ tự của `Skills.txt` | `skill_tooltip.rs` (`damage_slot_index`) |
| Tổng hỗ trợ | `CoreClient.dll` `0x10005fc0` | Cộng giá trị 3 của `addskilldamage*` ở mọi kỹ năng đã học trỏ tới kỹ năng này | `skill_tooltip.rs` (`support`) |
| `KMagicDesc::GetDesc` | `CoreClient.dll` `0x10094b00` | Thẻ 4 ký tự: `#`, chữ, số thứ tự giá trị, dấu. `+` ghi dấu, `~` ghi số âm | `skill_tooltip.rs` (`magic_text`) |

- `GetSkill` nhận cấp 1-63. "Đẳng cấp kế tiếp" vì thế vẫn hiện ở cấp cao nhất có thể cộng điểm, và chỉ mất ở cấp 63.
- Đòn đánh cơ bản (`Attrib` là 1) không có dòng lưu phái và dòng cấp.
- Kỹ năng con chỉ hiện khi `ShowEvent` khác 0, nhiều nhất bằng số đó, đánh số từ 2. Nếu không có sự kiện từ Lua thì dùng `StartSkillId`.
- Bản gốc đọc `LvlSetting1` đến `LvlSetting20`. Client Rust trước đây chỉ đọc 10 cột.
- Bản gốc không có dòng "Thời gian giãn cách", "Số chiêu thức" và "Thời gian duy trì".
- Bỏ phần chỉ có ở kỹ năng cấp 120: `skill_desc` và `skill_appendskill`.
- Server gửi cấp cộng thêm từ trang bị bằng dòng `skill_bonus`, theo cùng cách tính với `effective_skill_level`.

---

## Phần 18 - Chiêu cận chiến `SkillStyle = 1` gọi skill con và đánh nhiều đòn (`#318`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::CastMeleeSkill(pSkill)` | `0x0809bfa0` | Dispatch theo `m_eMisslesForm`: `8` → `DoBlurAttack`, `11` → `DoRunAttack`, `12` → `DoManyAttack`. `ChildSkillId` là ID skill con trong `Skills.txt`, không phải `Missles.txt`. | `player.rs` (`melee_child_skill`, pass 2 `PlayerTables::load`), `listen/commands.rs` |
| `KNpc::DoManyAttack()` | `0x0809bb10` | Lặp `m_SpecialSkillStep < m_nChildSkillNum`; mỗi bước đặt `nTotalFrame = max(GetMissleGenerateTime(step), 1)`. | `player.rs` (`melee_step_frames`), `listen/commands.rs`, `client/src/hud_ui.rs` (`melee_combo_interval_secs`) |
| `KNpc::OnManyAttack()` | `0x0809c680` | Hết frame thì gọi `KSkill::Cast` cho skill con ở cấp của skill cha (thuộc tính, số đạn và cách xếp lấy từ skill con), tăng `m_SpecialSkillStep` và gọi lại `DoManyAttack`. | `listen/combat_tick.rs` (`tick_pending_melee`) |
| `KNpc::DoBlurAttack()` | `0x0809bed0` | Tính `nTotalFrame = max((m_AttackFrame * 100) / max(max(aspd_yan, aspd_yin) + 100, 1), 1)`. | `listen/commands.rs` (`missles_form == 8`) |
| `KNpc::OnSpecial1()` | `0x0809cae0` | Tại mốc `IsReachFrame(this, 60)` (`0x3c`), cast skill con ở cấp của skill cha. | `listen/commands.rs` (`missles_form == 8`), `listen/combat_tick.rs` (`tick_pending_melee`) |
| `KNpc::DoRunAttack()` | `0x0809b9c0` | Lao tới mục tiêu trên mặt đất theo luật va chạm thường với tốc độ chạy cộng `skill_param1_v` (Đoạn Hồn Thích 40: 4/12/24 ở cấp 1/5/20), tầm `skill_attackradius` (352/480 px ở cấp 1/20). | `player.rs` (`run_attack_speed_bonus`), `listen/commands.rs` (`compute_run_attack_pos`, `missles_form == 11`) |
| `KNpc::OnRun()` | `0x0809b4d0` | Bước chạy theo va chạm mặt đất (mọi ô vật cản khác `OBSTACLE_NULL` đều chặn, không nhảy qua ô `OBSTACLE_JUMP`/`OBSTACLE_JUMP_FLY`). | `listen/commands.rs` (`compute_run_attack_pos`) |
| `KNpc::OnRunAttack()` | `0x0809b880` | Chờ `uVar1 <= GetMissleGenerateTime(0)` rồi mới cast skill con ở cấp của skill cha (`GetMissleGenerateTime(0) + 2` khung). | `listen/commands.rs` (`missles_form == 11`), `listen/combat_tick.rs` (`tick_pending_melee`) |
| `KSkill::GetMissleGenerateTime(nNo)` | `0x08100bd0` | `SAMETIME` (`1`) = `WaitTime + MslsGenerateData`; `ORDER` (`2`) = `WaitTime + nNo * MslsGenerateData`; hỗ trợ `RANDONORDER` (`3`), `RANDONSAME` (`4`), `CENTEREXTENDLINE` (`5`). | `player.rs` (`missle_generate_time`), `client/src/hud_ui.rs` (`melee_combo_interval_secs`) |

---

## Phần 19 - Điều kiện mục tiêu, vũ khí, ngựa và kiểu thi triển (`#249`)

Decompile trực tiếp từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng Ghidra 12.2:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KSkill::CanCastSkill(nLauncher, &nParam1, &nParam2)` | `0x08101010` | **Tọa độ (`nParam1 != -1`):** `TargetSelf` ghi đè mục tiêu về chính mình; ngược lại `TargetOnly` từ chối (`0`). **Thực thể (`nParam1 == -1`):** `TargetSelf` + `relation_self` cho qua; ngược lại `TargetNoNpc` chặn `m_Kind != 1`; `TargetEnemy` + `relation_enemy` cho qua; `TargetAlly` chặn dialoger (`m_Kind == 2`), nhận `relation_ally` / `relation_self` (khi có `TargetSelf`) / `relation_none` (khi có `TargetOther`). **Vũ khí (`m_nEquiptLimited`):** `-2` bất kỳ; `detail == 0 && particular == 6` hoặc `detail == -1` → `-1` (tay không); `detail == 1` → `particular + 100`. **Ngựa (`m_nHorseLimited`):** `0` bất kỳ, `1` cấm cưỡi ngựa, `2` bắt buộc cưỡi ngựa, giá trị khác từ chối. **Tầm đánh:** `SkillStyle == 0` với `MisslesForm` trong `{0, 5, 6}` (bitmask `0x61`), hoặc `{1, 2}` (`0x06`) khi `TargetOnly && target_is_entity`, hoặc `{3}` (`0x08`) khi `Param1 == 1`; `SkillStyle` `2`/`4` luôn kiểm tra tầm. | `player.rs` (`check_target`, `check_weapon`, `check_horse`, `checks_cast_range`), `listen/commands.rs` (`attack`, `attack_player_target`, `aura`) |
| `KNpc::DoSkill(nX, nY)` | `0x0809c320` | Chặn `m_FightMode == 0` nếu skill không cho dùng trong vùng an toàn; gọi `CanCastSkill` trước khi trừ chi phí (`Cost`); chỉ dispatch `SkillStyle < 5` hoặc `0x0e` qua `DoOrdinSkill` (và `0x0d` qua vtable riêng). | `listen/commands.rs` |
| `KNpc::DoOrdinSkill(pSkill, nX, nY)` | `0x0809c160` | `SkillStyle == 1` gọi `CastMeleeSkill`; ngược lại chọn `do_attack` (`IsPhysical != 0`) hoặc `do_magic` (`IsPhysical == 0`). | `listen/commands.rs` |

- **`TargetObj`:** Không được kiểm tra trong `CanCastSkill` (`0x08101010`), `DoSkill` (`0x0809c320`) hay `DoOrdinSkill` (`0x0809c160`), và `data/client/settings/skills.txt` có **0** dòng `TargetObj=1` → không thêm chốt giả cho đồ vật.
- **Lệnh `aura`:** Tắt (`aura 0`) luôn được phép dù sai vũ khí/ngựa; bật phải qua `check_horse` và `check_weapon`.
- **Cast tự do ra đất (`F2`–`F8`) & xác suất `SkillExp` (`#358`):**
  - `KSkillList::AddSkillExp` (`0x080fdd60`), gọi từ `KNpc::ReceiveDamage` (`0x080a2308`): chỉ cộng điểm luyện kỹ năng khi đòn **trúng mục tiêu** kèm xác suất **60%** (`g_Random(100) < 0x3c`). Đánh ra không khí không bao giờ cộng `SkillExp`.
  - Lệnh `cast <skill_id> <x> <y>` đi qua `check_target(SkillTarget::Coord)`, `checks_cast_range(false)`, `fight_state != 0`, trừ mana 1 lần rồi sinh đạn qua `spawn_skill_missiles`. Client gửi `cast <skill_id> <x> <y>` khi bấm `F2`–`F8` không có mục tiêu đối với skill `TargetOnly == 0` (`bins/client/src/main.rs`, `hud_ui.rs`).

---

## Phần 20 - Kinh nghiệm dư và luồng lên cấp gốc (`#292`)

Disassembly từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng `objdump -d` (phiên này chưa cấu hình REA MCP / Ghidra 12.2):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KPlayer::LevelUp(int bAdd)` | `0x080c8f30` | Đặt `m_nExp = 0` (64-bit tại `+0x25c70/+0x25c74`) ngay đầu hàm (`0x080c8f41..0x080c8f4b`), không giữ EXP dư. Tăng cấp, cộng `+5` tiềm năng, `+1` kỹ năng, hồi đầy sinh/nội/thể lực tối đa. Giới hạn `200` (`0xc7`) là của 6.0; SHXT giữ nguyên `MAX_LEVEL` hiện có. | `player.rs` (`add_exp`, `shift_level`) |
| `KPlayer::DirectAddExp(int64 nExp)` | `0x080c95e0` | Dùng số nguyên 64-bit (`i64`). Khi `nExp > 0`: kẹp `m_nExp <= m_nNextLevelExp` (ở cấp tối đa kẹp `<= 0` nếu đang âm); nếu `m_nExp >= m_nNextLevelExp` thì gọi `LevelUp(1)` đúng **1 lần** (`0x080c9736`). Khi `nExp < 0`: kẹp đáy tại `-m_nNextLevelExp`. | `player.rs` (`add_exp`) |
| `KPlayer::AddExp(int, int, int)` | `0x080c9ba0` | Bỏ qua `nExp < 0`, chia tổ đội cùng bản đồ rồi gọi `DirectAddExp` cho từng người. | `player.rs` (`add_exp`), `lua_vm/api/player.rs` (`AddOwnExp`), `listen/commands.rs` |

## Phần 20 - Đủ bộ Hoàng Kim kích hoạt dòng ẩn của mọi món (`#352`)

Đối chiếu `KItemList::GetEquipEnhance` (`0x08078f20`) và `KItemGenerator::GetGoldEquipSuiteID` (`0x08073e70`):
- Khi nhân vật mặc đủ các món khác nhau của bất kỳ bộ Hoàng Kim nào (`m_nActiveAllEquip != -1` tại `0x08078f60`), `GetEquipEnhance(slot, 0)` trả `3` cho **mọi ô đang mặc không hỏng**, kể cả món không thuộc bộ.
- Khi thiếu 1 món (hoặc trùng `gold_id` như 2 nhẫn giống hệt), mọi ô quay lại đếm theo ngũ hành.
- Cài đặt: `player.rs` (`has_full_gold_set`, `equip_active_count`).

---

## Phần 20 - Hồi phục tự nhiên và thể lực theo trạng thái (`#309`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::ProcessState()` | `0x0809f6f0` | Chu kỳ 10 frame (`m_LoopFrames % 10 == 0`, `0x0809f717..0x0809f731`). Khi `m_Doing == 8` (`do_sit`, `0x0809fd29`): hồi 0.3% max HP/MP (tối thiểu 1). Không có hồi nền `+1` HP/MP và không có chốt 54 frame chiến đấu; chỉ cộng `m_CurrentLifeReplenish` (`+0x1180` * `+0x1184` / 100) và `m_CurrentManaReplenish` (`+0x1190`). | `player.rs` (`tick_update`, `tick_regen`), `listen/mod.rs` (gộp thành 1 vòng mỗi 10 frame, chỉ bật `stat_dirty` khi thay đổi) |
| `KNpc::DoSit()` | `0x08096cc0` | Đặt `m_Doing = 8` và đồng bộ vùng lân cận. | `player.rs` (`MoveState::Sit`) |

---

## Phần 20 - Giới hạn giảm thời gian độc, choáng và làm chậm (`#333`)

Đối chiếu `KNpc::ReceiveDamage` (`0x080a1dd0`, `re/dump/src/KNpc_combat.c`) và `data/server/settings/gamesetting.ini:254`:

| Trạng thái | Giới hạn | Công thức | Cài đặt Rust |
|---|---|---|---|
| Độc (`m_CurrentPoisonTimeReducePercent`) | `75%` (`0x4b`) | Cộng bùa + buff + trang bị thành 1 chỉ số; `< 75%`: `frames * (100 - r) / 100`; `>= 75%`: `frames / 4`. | `combat.rs` (`POISON_STUN_TIME_REDUCE_MAX = 75`, `apply_poison_or_stun_time_reduce`, `apply_poison_mix`) |
| Choáng (`m_CurrentStunTimeReducePercent`) | `75%` (`0x4b`) | Cộng bùa + buff + trang bị thành 1 chỉ số; `< 75%`: `frames * (100 - r) / 100`; `>= 75%`: `frames / 4`. | `combat.rs` (`POISON_STUN_TIME_REDUCE_MAX = 75`, `apply_poison_or_stun_time_reduce`, `apply_hit_element_effects`) |
| Làm chậm (`m_CurrentFreezeTimeReducePercent`) | `77%` (`g_GlobalSetting.m_nFreezeTimeReduceMax`, `data/server/settings/gamesetting.ini:254`) | Cộng bùa + buff + trang bị thành 1 chỉ số, kẹp `<= 77%`: `frames * (100 - r) / 100`. | `combat.rs` (`FREEZE_TIME_REDUCE_MAX = 77`, `apply_freeze_time_reduce`, `apply_hit_element_effects`) |

---

## Phần 20 - Buff và bị động cộng kháng từng hệ (`#323`)

- `aura.rs::extract_timed_bonus_from_attrs` bổ sung đọc `physicsres_p`, `coldres_p`, `fireres_p`, `lightingres_p`, `poisonres_p` vào `AuraStateBonus`.
- `player.rs::compute_equip_bonuses` cộng các kháng từng hệ (có thể âm, ví dụ 42 Kim Chung Tráo trừ kháng hỏa `-5%` / `-15%`) vào `rphy`, `rcold`, `rfire`, `rlight`, `rpois` trước khi áp giới hạn kháng hiện có.
- Không thay đổi đường bùa chú (đã đọc sẵn các dòng này).

---

## Phần 20 - Kinh nghiệm theo chênh lệch cấp (`#363`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `_CalcPlayerExpByLevel(int, int, int)` | `0x080bf2b0` | `player_lv >= 100 && target_lv < 90` -> `1`. Gọi `d = player_lv - target_lv`: `d <= -70` -> `100%`; `-69..-55` -> `(-19 * d - 1030) / 300`; `|d| <= 5` -> `100%`; `6 <= |d| <= 15` -> `(25 - |d|) / 20`; còn lại (`d >= 16` hoặc `-54..-16`) -> `50%`. Kết quả tối thiểu `1`. | `player.rs` (`calc_player_exp_by_level`, `add_combat_exp`) |
| `KPlayer::AddSelfExp(int, int)` | `0x080c9840` | Không cộng khi `m_FightMode == 0` (`0x080c9888`). Áp `_CalcPlayerExpByLevel` **trước**, sau đó mới nhân hệ số thưởng EXP. Bỏ `Add120SkillExp` (ngoài phạm vi SHXT). | `player.rs` (`add_combat_exp_boosted`), `listen/combat_tick.rs`, `team/glue.rs` |

---

## Phần 20 - Tương khắc ngũ hành hạ cả kháng tối đa (`#351`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::ModifyAllMaxRes(int, int)` | `0x08091b90` | Khi khắc hệ (phạm vi SHXT, bỏ `m_CurrentFiveElementsEnhance`/`m_CurrentFiveElementsResist` đời sau), hạ cả 5 kháng tối đa thêm `series_delta / 7` (`0x5d9f7391 >> 8` = chia `700` sau khi nhân `100`). | `combat.rs` (`mitigate_channel`) |
| `KNpc::ReceiveDamage` / `CalcCurRes` | `0x080a1dd0` / `0x08090320` | Trừ `seriesdamage_p` vào kháng **chưa cắt** trước khi áp kháng tối đa đã hạ. | `player.rs` (`resistances_raw_and_max`), `pk.rs` (`strike`) |

---

## Phần 20 - Điểm PK Đồ sát, trần kinh nghiệm và giới hạn âm (`#357`)

Đối chiếu `data/server/settings/npc/PKRate.ini` và `data/server/settings/npc/player/PKPunish.txt`:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::DeathCalcPKValue` | `0x080948c0` | Đồ sát (`pk_mode == 2`) giết Luyện công (`pk_mode == 0`) cộng `ButcherPKExercise` (`1`) ở mọi cấp (bỏ nhánh cấp `<= 50`). | `pk.rs` (`killer_gain`) |
| `KPlayer::GetExpPercent` | `0x080bf7f0` | `exp * 100 / next_exp`, kẹp `-100..=100`. | `pk.rs` (`exp_percent`) |
| `KPlayer::PkPunish` | `0x080cd340` | Đọc trần `死亡掉落经验上限` (`PKPunish.txt`: PK 0 = `500000`, khác để trống = không trần). Khi `pct <= NotSubPKExpPercent` (`-50`), không giảm điểm PK. | `pk.rs` (`punish`, `settle`) |
| `c2sPKApplyEnmity` | `0x080f36c0` | Từ chối cừu sát khi `pct <= NotEnmityExpPercent` (`-50`). | `listen/commands.rs` |
| `c2sPKApplyChangeNormalFlag` | `0x080f1d20` | Từ chối bật Chiến đấu/Đồ sát và đưa về Luyện công khi `pct <= NotFightExpPercent` (`-80`). | `listen/commands.rs`, `pk.rs` (`settle`) |
| `LuaGetExpPercent` | `0x0812e810` | Gọi `KPlayer::GetExpPercent(&out)` (`0x080bf7f0`), trả `out` (hoặc `0` khi lỗi). | `lua_vm/api/player.rs` (`cb_get_exp_percent`) |
| `LuaDisabledTeam` | `0x08132aa0` | Bật/tắt bit `0x0400` qua `KPlayer::GetDisabledFuncFlag` (`0x080c05e0`) / `SetDisabledFuncFlag` (`0x080c0720`); trả `1` khi hợp lệ, `0` khi thiếu đối số hoặc `PlayerIndex` sai. | `lua_vm/api/player.rs` (`cb_disabled_team`) |
| `LuaIsDisabledTeam` | `0x08145740` | Kiểm tra bit `0x0400` trong `GetDisabledFuncFlag`; trả `1` nếu đang tắt, ngược lại `0`. | `lua_vm/api/player.rs` (`cb_is_disabled_team`) |
| `KPlayerTeam::CreateTeam` | `0x080e53a0` | Từ chối tạo đội nếu người gọi có bit `0x0400` (`GetDisabledFuncFlag`). | `team/glue.rs` (`team_invite`) |
| `KPlayerTeam::InviteAdd` | `0x080e62a0` | Từ chối mời vào đội nếu người mời có bit `0x0400` (`GetDisabledFuncFlag`). | `team/glue.rs` (`team_invite`) |

---

## Phần 20 - Tính kháng riêng cho từng hệ trong một đòn (`#328`)

Đối chiếu `KNpc::ReceiveDamage` (`0x080a1dd0`) và `KNpc::CalcDamage` (`0x0809e790`):
- Mỗi hệ trong một đòn (vật lý, băng, hỏa, lôi, độc) được trừ kháng của chính hệ đó trước khi cộng tổng.
- `EvaluatedSkillDamage.elem_channels: [i32; 5]` lưu tách biệt `[phys, cold, fire, light, poison]`. Khi mảng toàn 0 (các test dựng thủ công 1 hệ), tự rơi về `(elem_dmg, elem)`.
- Dùng chung cho đánh quái (`combat.rs::apply_split_resist_eval`, `listen/combat_tick.rs`) và PK (`pk.rs::strike`).

---

## Phần 20 - Hút sinh lực, nội lực và thể lực theo phần vật lý (`#345`)

Đối chiếu `KNpc::ReceiveDamage` (`0x080a1dd0`):
- Lượng hút tính **chỉ từ phần sinh lực vật lý mất đi** (sau kháng, khiên nội lực và `rate` của PK), giới hạn trên là sinh lực còn lại của mục tiêu trước đòn đánh.
- Phần băng, hỏa, lôi và độc không được tính.
- Chia nguyên làm tròn xuống, **có thể bằng 0** (bỏ mức tối thiểu 1 điểm).
- Áp dụng đồng bộ trong `player.rs` (`apply_steal`), `listen/combat_tick.rs`, `listen/commands.rs` và `pk.rs`.

---

## Phần 20 - Tỉ lệ khựng hai bước theo `DoHurt` của skill (`#327`)

Đối chiếu `KNpc::ReceiveDamage` (`0x080a1dd0`), `KNpc::CalcDamage` (`0x0809e790`), `KNpc::DoHurt` (`0x08099270`), `SSkillTableData::GetInfoFromTabFile` (`0x08101710`):
1. **Bước 1 (`nDoHurt`):** đọc từ cột `DoHurt` trong `Skills.txt` (mặc định `100` khi trống), bị `skill_dohurt` trong Lua ghi đè (ví dụ skill `47` = `80`, skill `249` = `10` ở cấp 1 và `60` ở cấp 20). Phải qua `g_Random(100) < nDoHurt`; nếu `DoHurt = 0` thì không bao giờ khựng.
2. **Bước 2 (`KNpc::DoHurt`):** kiểm tra `hit_recover < 100` và xác suất khựng `50%` (`g_Random(100) > 49`), thời gian khựng `(hurt_frame * (100 - hit_recover) / 100).max(1)`.
- Áp dụng đồng bộ trong `player.rs`, `combat.rs`, `listen/combat_tick.rs`, `listen/commands.rs`, `pk.rs`.
- **Mốc thả đạn `60%` hoạt ảnh:**
  - `KNpc::OnSkill` (`0x0809bdb0`) + `KNpc::IsReachFrame` (`0x080904d0`): `nCurrentFrame == (nPercent * nTotalFrame) / 100` với `nPercent = 0x3c` (`60`). Server cộng độ trễ `skill_release_delay_frames` vào `start_life_time` cho cast cấp cao (không áp dụng cho bẫy và skill con) để đạn khớp động tác tay của nhân vật.

---

## Hao mòn trang bị theo `abraderate.ini` (`#296`)

Disassembly từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng `objdump -d` và dữ liệu `data/client/settings/item/abraderate.ini`:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KItemSet::GetAbradeRange` | `0x08081de0` | Tra bảng `abraderate.ini` theo loại `Attack=0`/`Defend=1`/`Move=2` và ô trang bị (`0` = không roll). | `player.rs` (`AbradeKind`, `abrade_equipped`) |
| `KItem::Abrade(int nRange)` | `0x08070380` | `nRange == 0` hoặc `durability == -1` (bất hoại) hoặc `<= 0` thì bỏ qua; còn lại `g_Random(nRange) == 0` trừ `1` độ bền. | `player.rs` (`abrade_equipped`) |

- Giá trị client SHXT 2006 (`data/client/settings/item/abraderate.ini`): `[Attack]` `Weapon=256`; `[Defend]` `Head/Body/Belt/Cuff=320`, `Foot=0`; `[Move]` `Foot=2560`, `Horse=5120` (khi đang cưỡi); `[Repair]` `WarningBaseline=5`.

---

## Kênh chat gần, thời gian chờ và giới hạn độ dài (`#378`)

Disassembly từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng `objdump -d` (phiên này chưa cấu hình REA MCP / Ghidra 12.2):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KPlayerChat::ServerSendChat(int, unsigned char*)` | `0x081df800` | Tin > `255` byte bị từ chối (`0x081df83a`); kênh `near`/`team`/`faction` dùng chung bộ đếm chờ `>= 20` tick (`0x081df888`). | `listen/commands.rs` (`say`), `listen/mod.rs` (`Role::last_chat_tick`) |
| `KNpc::SendDataToNearRegion` | `0x08091490` | Kênh gần chỉ gửi tới người chơi cùng bản đồ trong lưới 3x3 region (`in_sync_region`). | `listen/commands.rs` (`say` nhánh `"near"`) |

---

## Phần 20 - Chuỗi nhiệm vụ Dã Tẩu & Lua API bổ sung (`#369`)

Đối chiếu trực tiếp từ `re/dump/lua_functions.txt`, `re/dump/core_functions.txt` và mã máy `re/dump/jx_linux_y`:

| Lua API | Địa chỉ (`jx_linux_y`) | Hàm C++ gốc | Hành vi & ghi chú cài đặt Rust |
|---|---|---|---|
| `Prise` | `0x08130740` | `LuaPriseUI` | Hộp thoại chọn 3 phần thưởng (`"<label>/<icon>/<args>/<callback>"`), phát `prise_open` với `LuaDialog::Prise` (`lua_vm/api/dialog.rs`). |
| `GetByte` | `0x081172a0` | `LuaGetByte` | Đọc byte 1-based (`1..=4`) từ số nguyên 32-bit (`lua_vm/api/misc.rs`). |
| `SetByte` | `0x081171e0` | `LuaSetByte` | Ghi byte 1-based (`1..=4`) vào số nguyên 32-bit (`lua_vm/api/misc.rs`). |
| `SetRandSeed` | `0x0812d140` | `LuaRandSeed` | Đặt seed RNG cho `C_Random` (`lua_vm/api/misc.rs`). |
| `C_Random` | `0x0811c6a0` | `LuaC_Random` | Sinh số ngẫu nhiên theo seed (`lua_vm/api/misc.rs`). |
| `GetGiveItemUnit` | `0x08126fd0` | `Lua_GetGiveItemUnit` | Lấy UID vật phẩm nộp ở chỉ số 1-based từ `GIVE_ITEMS` (dọn an toàn bằng RAII `GiveItemsGuard` / `push_give_items`, `lua_vm/mod.rs`, `lua_vm/api/item.rs`). |
| `GetItemProp` | `0x081399a0` | `LuaGetItemProp` | Trả `(genre, detail, particular, level, series, nLuck)`. `ItemInstance` hiện chưa lưu `m_GeneratorParam.nLuck` (`+0x200`) và `seasonnpc.lua`/`tasklink_head.lua` không đọc `nLuck`, nên giá trị thứ 6 trả `0`. |
| `GetItemMagicAttrib` | `0x08138770` | `LuaGetItemMagicAttrib` | Chỉ trang bị (`genre == 0`) và chỉ số `1..=6` mới trả `(nAttribType, nValue[0], nValue[1], nValue[2])`; ngược lại trả `0, 0, 0, 0`. `MagicLine` hiện chỉ lưu `(attr_id, val, param3)` và `tasklink_head.lua` chỉ so sánh `magictype` và `p1`, nên `nValue[1]` (`p2` tại `+0x08`) trả `0`. |
| `RemoveItemByIndex` | `0x081270e0` | `LuaRemoveItemByIndex` | Gọi `KItemList::Remove(int)` (`0x0807af60`) rồi `KItemSet::Remove(idx, player, 0x0d, 1)` (`0x080825b0`). Xóa toàn bộ slot/stack `KItem` khỏi hành trang người chơi (không trừ `count` đi 1 và không giới hạn chỉ trong `GIVE_ITEMS`). |
| `GetAccount` | `0x08122b20` | `LuaGetAccountName` | Trả tên tài khoản hiện tại của nhân vật (`lua_vm/api/player.rs`). |
| `WriteLog` | `0x08130200` | `LuaWriteLog` | Ghi log script qua `tracing` (`lua_vm/api/misc.rs`). |
| `GetTiredDegree` | `0x081243d0` | `LuaGetTiredDegree` | Trả `0` (trạng thái sung sức, không áp dụng hệ thống giới hạn giờ chơi đời sau) (`lua_vm/api/player.rs`). |

---

## Phần 20 - `KMissle::GetRelativePos` và vùng độc Ngũ Độc (`#331`)

- **`KMissle::GetRelativePos` (`0x0808c030`)** (từ `re/dump/src/KMissle.c`):
  - `m_eRelativePosType == 1`: trả `(m_nRefPX, m_nRefPY)` cố định.
  - `m_eRelativePosType == 2`: trả vị trí hiện tại của người bắn (`m_nLauncher`, dùng cho đạn xoay `384`).
  - `m_eRelativePosType == 3`: trả vị trí hiện tại của `m_nFollowNpcIdx` (nếu cùng map và khớp `m_dwFollowNpcID`).
  - `m_eRelativePosType == 4`: trả vị trí của đạn cha `m_nParentMissleIndex`.


---

## Phần 20 - Bùa chú Côn Lôn và kỹ năng 181 (`#339`)

- `175` (`castspeed_v`), `392` (`rangedamagereturn_p`), `393` (`lifereplenish_v`, `manareplenish_v`), `394` (`freezetimereduce_p`, `stuntimereduce_p`, `lifereplenish_v`, `manareplenish_v`, `rangedamagereturn_p`): đã bổ sung vào `EvaluatedCurse`, `NpcCurseState` và `CombatStatus`.
- `KNpc::CalcLightAttribDamage` (`0x08092960`): `addlightingmagic_v` chỉ cộng khi kỹ năng gốc có `lightingdamage_v` (`v1 > 0`).
- Kỹ năng thuần choáng (`181` Khí Tâm Phù, chỉ có `stun_p`): không còn bị rơi vào nhánh dự phòng `elem_dmg = lv * 10` và không nhận sát thương từ bị động `168`/`275`.


---

## Phần 20 - Sát thương vùng PK và kỹ năng Nga My (`#106`)

- `KMissle::ProcessDamage` (`0x0808c720`) / `KMissle::ProcessCollision` (`0x0808c950`): mọi mục tiêu trong vùng ảnh hưởng đều nhận **100%** sát thương và **không** giới hạn số mục tiêu.
- Đã bỏ hằng số `SPLASH_MAX = 6` và `SPLASH_PCT = 75` khỏi `pk::splash` (`bins/gameserver/src/pk.rs`), giữ nguyên hệ số PK 20%.

---

## Thiên Nhẫn buff 150 và 6 bùa chú (`#284`)

- `150` Thiên Ma Giải Thể (`SkillStyle=2`, `tianmo_jieti`): toàn bộ các thuộc tính (`adddefense_v`, `attackratingenhance_p`, `addfiremagic_v`, `addfiredamage_v`, `fireenhance_p`, `attackspeed_v`, `castspeed_v`, `fasthitrecover_v`) được nạp qua `extract_timed_bonus_from_attrs` trong `bins/gameserver/src/aura.rs`.
- 6 bùa chú Thiên Nhẫn (`MisslesForm=6`, `is_curse() == true`): `136` Hỏa Liên Phần Hoa (`meleedamagereturn_p`), `137` Ảo Ảnh Phi Hồ (`attackratingenhance_p`), `140` Phi Hồng Vô Tích (`adddefense_v`), `143` Lịch Ma Đoạt Hồn (`addphysicsdamage_p`), `364` Bi Tô Thanh Phong (`fasthitrecover_v`), `391` Nhiếp Hồn Loạn Tâm (6 thuộc tính gồm cả `lifereplenish_v`, `deadlystrikeenhance_p`).
- Đã bổ sung đủ 6 trường vào `EvaluatedCurse` (`player.rs`), `NpcCurseState` và các hàm truy vấn trên `CombatStatus` (`combat.rs`).


---

## Phần 20 - Ghi đè trạng thái kỹ năng (`#285`)

Đối chiếu `re/dump/src/KNpc_combat.c` (`KNpc::SetStateSkillEffect` `0x080a11b0`):

| Trường hợp | Điều kiện | Hành vi |
|---|---|---|
| Chưa có `skill_id` | `nTime == 0` | Trả `0`, không thêm node. |
| Chưa có `skill_id` | `nTime > 0` | Thêm node mới với `(skill_id, level, remaining_frames = nTime)`. |
| Đã có `skill_id` | `nTime == 0` | Xóa state (đặt thời gian còn lại = 0). |
| Đã có `skill_id` | `nStateType != 0` | Thay thuộc tính, cấp và **cập nhật** `remaining_frames = nTime`. |
| Đã có `skill_id` | `bForce != 0 && nStateType == 0` | Thay thuộc tính, cấp và **giữ nguyên** `remaining_frames`. |
| Đã có `skill_id` | `level == existing.level` | Làm mới `remaining_frames = nTime`. |
| Đã có `skill_id` | `level < existing.level` | Từ chối (không đổi cấp, bonus hay thời gian). |
| Đã có `skill_id` | `level > existing.level` | Thay thuộc tính, cấp và **giữ nguyên** `remaining_frames`. |

Đã cập nhật `apply_skill_state` / `apply_skill_state_ex` trong `bins/gameserver/src/player.rs` và kiểm tra kết quả trả về trước khi gọi `set_aura_bonus` trong `bins/gameserver/src/listen/commands.rs`.


---

## Phần 20 - Nhịp phát vòng sáng (`#301`)

Đối chiếu trực tiếp `re/dump/jx_linux_y` bằng `objdump -d` (chưa cấu hình REA/Ghidra MCP trong phiên này) và `re/dump/src/KNpc_combat.c`:

- **`KNpc::ProcessState` (`0x0809f6f0`)**:
  - Tại `0x0809f711..0x0809f731`, kiểm tra chu kỳ `m_LoopFrames % 10 == 0` (nhân với `0x66666667`, chia 10 rồi so sánh lại với `m_LoopFrames`).
  - Gọi `KNpc::CastAura(this, m_ActiveAuraID, level)` tại `0x0809f885` (NPC) và `0x0809fd1f` (người chơi).
- **`KNpc::CastAura` (`0x0809f4a0`)**:
  - Kiểm tra `level > 0`, cờ trạng thái `+0x1878 <= 0` và `m_FightMode == 1` (`0x20388(%edx, %eax) == 1`) trước khi phát gói đồng bộ và gọi `KSkill::Cast`.
  - Không có logic phát thêm ngoài lịch khi mục tiêu mới vào vùng (`npc_missing_poison`).
- Đã bỏ `npc_missing_poison` trong `bins/gameserver/src/aura.rs`, chỉ phát vòng sáng đúng nhịp `now % AURA_PULSE_INTERVAL_TICKS == 0` (10 frame).

---

## Độ chính xác theo kỹ năng (`#282`)

Server giữ công thức tính tỉ lệ trúng hiện có. Mỗi lần tung chiêu lưu độ chính xác nền và tổng phần trăm từ trang bị hoặc trạng thái (`AttackRatingSnapshot`). Khi ghép thêm `attackrating_p` của kỹ năng, cộng phần trăm trước khi nhân, chia nguyên theo hướng làm tròn xuống và giới hạn độ chính xác trong `0..=i32::MAX`.

Bẫy, đạn vòng và đạn tới chậm lấy chỉ số tại lúc tung chiêu. Sự kiện sinh đạn con dùng cùng chỉ số nền của lần tung chiêu đó, sau đó cộng phần trăm của kỹ năng con. Đích vẫn dùng phòng thủ và trạng thái tại thời điểm trúng. Khi `IsUseAR` tắt, đòn bỏ qua phép kiểm tra độ chính xác.

---

## Tách nguồn sát thương vật lý (`#274`)

Đối chiếu `re/dump/src/KSkill.c:776-783` (`KSkill::AddMagicAttribute`), `KSkill::LoadSkillLevelData` (`0x08102b70`) và `KNpc::CalcPhysicsAttribDamage` (`0x080925f0`):

- Trong cùng một nguồn kỹ năng hoặc bị động, cả `physicsdamage_v` (`0x3b`) và `physicsenhance_p` (`0x41`) đều ghi vào **cùng ô `m_DamageAttribs[2]`** → **ghi sau thắng (last-write-wins theo thứ tự cột `LvlSetting1..N`)**.
- Hai nguồn riêng biệt (kỹ năng chủ động và từng bị động) vẫn cộng đóng góp riêng vào `PhysicalSkillDamage`.
- Dùng chung `weapon_matches_add_physics_damage_p` cho cả `addphysicsdamage_p` (kỹ năng/bị động) lẫn thuộc tính trang bị mã `126`.
- `addphysicsdamage_p` cộng sau `synergy_pct` từ nền `phys_base_in`, không nhân chồng `synergy_pct`.

| Nguồn | Cộng thẳng | Phần trăm |
|---|---|---|
| Kỹ năng & từng bị động | `physicsdamage_v` (ô `m_DamageAttribs[2]`), `addphysicsdamage_v` (cộng vào nền ngoại công). | `physicsenhance_p` (ô `m_DamageAttribs[2]`), `addphysicsdamage_p` (lọc theo mã vũ khí thật, cộng sau cộng hưởng). |
| Trang bị | Mã `121` cộng vào sát thương trang bị. | Mã `126` lọc bằng `weapon_matches_add_physics_damage_p` và nhân sát thương trang bị trước khi tính kỹ năng. |
## Điều kiện mặc trang bị (`#287`)

Đối chiếu `re/dump/src/KItemList.c` (`re/dump/jx_linux_y`):

- **`KItemList::EnoughAttrib` (`0x080775d0`)**:
  - `0x20` (32): `m_nCurStrength >= nValue[0]` (chỉ số **hiện tại**, gồm bonus trang bị).
  - `0x21` (33): `m_nCurDexterity >= nValue[0]`.
  - `0x22` (34): `m_nCurVitality >= nValue[0]`.
  - `0x23` (35): `m_nCurEngergy >= nValue[0]`.
  - `0x24` (36): `Npc.m_Level >= nValue[0]`.
  - `0x25` (37): `Npc.m_Series == nValue[0]` (giá trị `0` = Kim hợp lệ).
  - `0x26` (38): `Npc.m_nSex == nValue[0]` (giá trị `0` = Nam hợp lệ).
  - `0x27` (39): `m_nCurFaction == nValue[0] || m_nLastAddFaction == nValue[0]` (giá trị `0` = Thiếu Lâm hợp lệ). Nhánh `last_faction` hiện nằm ở PR #427 chưa merge; nhánh `main` kiểm tra `faction`.
  - Các case hậu SHXT `0x2d` (45), `0x2e` (46), `0x2f` (47) (chuyển sinh / giá trị trang bị) không được triển khai.
- **`KItemList::CanEquip` (`0x080777d0`)**: kiểm tra `nItemGenre == 0`, slot `Fit`, rồi duyệt toàn bộ requirement qua `EnoughAttrib`.
- Dùng chung `CharacterStats::check_equip_requirements` cho cả `equip_from_bag_slot` và `equip_from_store_box`. Lưu trữ `ItemData` bổ sung `#[serde(default)] req_vit, req_eng, req_series` tương thích role cũ.


---

## Phát thông báo Lua (`Msg2SubWorld`, `AddGlobalNews`, `AddGlobalCountNews`, `#275`)

Đối chiếu trực tiếp bằng `objdump -d` trên `re/dump/jx_linux_y` (6.0 Bạch Kim):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `LuaMsgToSubWorld(lua_State*)` | `0x0811bd10` | Đọc chuỗi arg 1, gọi `KPlayerChat::SendSystemInfo(0, 0, g_szSystemName, msg, strlen(msg))`, trả `0`. | `lua_vm/api/dialog.rs` (`cb_msg2subworld`) -> `BroadcastOp::SystemInfo` |
| `KPlayerChat::SendSystemInfo(...)` | `0x081df070` | Cắt tối đa `256` byte (`0x100`). Khi arg 1 (`nType`) bằng `0`, duyệt `GetFirstPlayer()`/`GetNextPlayer()` gửi **tất cả người chơi online** trên gameserver (không lọc theo bản đồ). Khi `nType == 1`, chỉ gửi 1 người (`arg 2`). | `listen/mod.rs` (`broadcast_all_online`), `listen/commands.rs` (`apply_mission_and_npc_ops_depth`) |
| `LuaAddGlobalNews(lua_State*)` | `0x081325c0` | Gói tin `0x63`/`0x05`, byte loại tin `0x00` (tin thường), cắt chuỗi tối đa `300` byte (`0x12c`) bằng `g_StrCpyLen`, gọi `KNewProtocolProcess::BroadcastGlobal` (`0x0808e9d0`), trả `0`. | `lua_vm/api/dialog.rs` (`cb_add_global_news`) -> `BroadcastOp::GlobalNews` (`news 0 <msg>`) |
| `LuaAddGlobalCountNews(lua_State*)` | `0x081323e0` | Gói tin `0x63`/`0x05`, byte loại tin `0x01` (tin đếm), tham số `count` (arg 2; thiếu hoặc `<= 0` đặt thành `1`), cắt chuỗi tối đa `300` byte (`0x12c`), gọi `BroadcastGlobal`, trả `0`. | `lua_vm/api/dialog.rs` (`cb_add_global_count_news`) -> `BroadcastOp::GlobalCountNews` (`news 1 <count> <msg>`) |

---

## Thông báo boss xuất hiện và bị hạ (`#276`)

Đối chiếu trực tiếp bằng `objdump -d` trên `re/dump/jx_linux_y` (6.0 Bạch Kim):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `LuaAddNpcEx(lua_State*)` | `0x0812b900` | Không gọi `AddGlobalNews`, `BroadcastGlobal` hay `SendSystemInfo`. Chỉ gọi `KNpcSet::Add`, `KNpcGold::SetGoldTypeAndBackData`/`RandChangeGold`, `KNpc::AppendBossProp` (`0x0809f360`). Tin xuất hiện do script Lua tự phát (ví dụ `callboss_incity.lua`). | `listen/commands.rs` (`NpcOp::Add` với `is_boss != 0`): theo dõi số tin `GlobalNews`/`GlobalCountNews` script đã phát; chỉ bổ sung `news 0` khi thiếu. |
| `LuaAddNpc(lua_State*)` | `0x0813cf70` | Tương tự `LuaAddNpcEx`, không tự phát tin toàn máy chủ. | Như trên. |
| `KNpc::AppendBossProp()` | `0x0809f360` | Chỉ gắn kỹ năng boss qua `KSkillList::SetNpcSkill`, không phát tin. | Không phát tin. |
| `KNpc::OnDeathProcess()` | `0x0809dad0` | Không phát tin toàn máy chủ; chỉ chạy script `OnDeath` qua `KPlayer::ExecuteScript` (`0x080c8d30`, `0x080c8590`, `0x080c7760`). (Hai lời gọi `SendSystemInfo` trong `KNpc::DoDeath` tại `0x0809e218`/`0x0809e3b0` là thông báo người chơi chết trước `KPlayer::Revive`.) | `listen/combat_tick.rs` (`run_ondeath_script`): chuyển tiếp `outcome.broadcasts` của script `OnDeath`; chỉ bổ sung `news 0` cho boss Hoàng Kim (`npc_elite >= 2`) khi script không tự phát `GlobalNews`/`GlobalCountNews`. |

---

## `LuaGetPlayerName` / `GetName` (`#293`)

Đối chiếu trực tiếp bằng `objdump -d` trên `re/dump/jx_linux_y` (6.0 Bạch Kim):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `LuaGetPlayerName(lua_State*)` | `0x08124d50` | Gọi `GetPlayerIndex(L)`. Nếu `idx > 0`, đẩy `Player[idx].m_PlayerName` (stride `0x28844`, offset `0x25c88`) bằng `lua_pushstring` và trả `1`. Nếu `idx <= 0`, đẩy `nil` (`lua_pushnil`) và trả `1`. | `lua_vm/api/misc.rs` (`cb_get_name`), đọc từ `ScriptPlayerView::name` |
| `GetPlayerIndex(lua_State*)` | `0x0811db20` | Đọc global Lua `PlayerIndex` (chuỗi tại `0x0824a7b5`), kiểm tra `1 <= idx <= 0x4af` (`1199`) và tính hợp lệ của `Player[idx]`, ngược lại trả `-1`. | `lua_vm/mod.rs` (truyền tên theo nhân vật hiện tại; `String::new()` khi không có người chơi) |

---

## Biến task tạm (`KPlayerTask::ClearTempVar` / `task_temps`, `#288`)

Đối chiếu trực tiếp bằng `objdump -d` trên `re/dump/jx_linux_y` (6.0 Bạch Kim):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KPlayerTask::GetClearVal(int)` | `0x080e3a40` | So sánh không dấu `id > 0xff` (`255`) thì trả `0`; ngược lại trả `nClear[id]` (256 phần tử `int`, `0x400` byte). | `lua_vm/api/player.rs` (`cb_get_task_temp`) |
| `KPlayerTask::SetClearVal(int, int)` | `0x080e3a60` | So sánh không dấu `id > 0xff` (`255`) thì bỏ qua; ngược lại ghi `nClear[id] = val`. | `lua_vm/api/player.rs` (`cb_set_task_temp`) |
| `LuaSetTempTaskValue(lua_State*)` | `0x08130320` | Lấy `(id, val)` và `PlayerIndex`, nếu `idx > 0` gọi `SetClearVal(id, val)`. | `lua_vm/api/player.rs` (`cb_set_task_temp`) |
| `LuaGetTempTaskValue(lua_State*)` | `0x081303f0` | Kiểm tra `id <= 255` rồi gọi `GetClearVal(id)` (ID âm cũng trả `0`). | `lua_vm/api/player.rs` (`cb_get_task_temp`) |
| `KPlayerTask::ClearTempVar()` | `0x080e3cf0` | `memset(nClear, 0, 0x400)` — xóa toàn bộ 256 biến tạm về `0` (gọi qua `KPlayer::TaskClearTempVal` tại `0x080c2fc0`). | `listen/commands.rs` (`enter_role` xóa `task_temps` khi đăng nhập lại role trong bộ nhớ) |
| `KPlayerTask::Save(TDBTaskData*, int)` | `0x080e3da0` | Chỉ duyệt `std::map` task thường ở offset `0x54c` (bỏ qua giá trị `0`), không lưu `nClear`. | `crates/jx-role/src/schema.rs` (bỏ trường `task_temps`), `listen/mod.rs` (`to_role_data` / `from_role_data`) |

---

## Tách điểm hồi sinh đăng nhập và hồi sinh khi chết (`SetRevPos` / `SetTempRevPos`, `#305`)

Đối chiếu trực tiếp bằng `objdump -d` trên `re/dump/jx_linux_y` (6.0 Bạch Kim):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `LuaSetPlayerRevivalPos` (`SetRevPos`) | `0x0812b660` | `0` đối số: không đổi; `1` đối số: gọi `SetRevivalPos(-1, rev_id)` (bản đồ hiện tại); `>= 2` đối số: gọi `SetRevivalPos(world_id, rev_id)`. | `lua_vm/api/world.rs` (`cb_set_rev_pos`) |
| `KPlayer::SetRevivalPos(int, int)` | `0x080c48c0` | Tra `GetRevivalPosFromId(world_id, rev_id, &pt)`. Thành công: cập nhật **cả** `m_sLoginRevivalPos` (`+0x10..0x1f`) và `m_sDeathRevivalPos` (`+0x20..0x2f`). Thất bại: khôi phục `m_sLoginRevivalPos.m_nSubWorldID` cũ, giữ nguyên cả hai điểm. | `lua_vm/api/world.rs` (`cb_set_rev_pos`), `player.rs` (`DeathRevPos`) |
| `LuaSetDeathRevivalPos` (`SetTempRevPos`) | `0x08123ce0` | Chỉ sửa `m_sDeathRevivalPos` (`+0x20..0x2f`). `0` hoặc `2` đối số: không đổi. `1` đối số: tra `rev_id` trên bản đồ hiện tại; nếu lỗi fallback sang map `57`, tọa độ `(0xc720, 0x18f40)` = `(50976, 102208)`. `>= 3` đối số: ghi trực tiếp `(world, mps_x, mps_y)`. | `lua_vm/api/world.rs` (`cb_set_temp_rev_pos`), `listen/commands.rs` (hồi sinh khi chết dùng `death_rev_pos`, đăng nhập lại reset về `None` để dùng `rev_pos`) |

---

## Tách thuộc tính tăng sát thương sét (`#289`)

Disassembly từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng `objdump -d` (phiên này chưa cấu hình REA MCP / Ghidra 12.2):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::CalcLightAttribDamage(const KMagicAttrib*, KMagicAttrib*, int, int)` | `0x08092960` | Chỉ áp `m_CurrentLightEnhance` (`+0x1388`) để kéo `min` tiến về `max` trên `lightingdamage_v` của kỹ năng (`min += (max - min) * enh / 100`, `0x080929b8..0x080929fb`). Không áp cho `addlightingdamage_v` (`+0x1218/+0x1220`), `addlightingmagic_v` (`+0x11d8/+0x11e0`) hay sát thương sét từ trang bị. | `player.rs` (`weapon_light` -> `eval.eq_light`, `snapshot_equip_elem_damage`), `listen/combat_tick.rs`, `pk.rs` |

## Sát thương vật lý và chính xác cơ bản (`#268`)

Đối chiếu trực tiếp `re/dump/jx_linux_y` bằng `objdump -d` (chưa cấu hình REA/Ghidra MCP trong phiên này):

- **`KPlayer::SetNpcPhysicsDamage` (`0x080c38a0`)**:
  - Gọi `KItemList::GetWeaponDamage(&min, &max)` (`0x08077d70`) và `KItemList::GetWeaponType()` (`0x08075210`).
  - Loại `0` (cận chiến / tay không): cộng `m_nCurStrength / 5` (cắt phần thập phân về 0, **không** cộng `+ 1`).
  - Loại `1` (tầm xa): cộng `m_nCurDexterity / 5` (cắt phần thập phân về 0, **không** cộng `+ 1`).
  - Lưu trực tiếp vào `KNpc` qua `SetPhysicsDamage(min, max)` (`0x080906b0`, offset `+0x11a8`/`+0x11b0`).
- **`KItemList::GetWeaponDamage` (`0x08077d70`)**:
  - Cộng sát thương vũ khí cơ bản (`+0x88`/`+0x98`) và flat attr, rồi nhân `(100 + pct) / 100` cắt phần thập phân về 0 (`imull $0x51eb851f; sarl $5; sub sign`), **không** dùng `+ 50`.
- **`KPlayer::SetNpcAttackRating` (`0x080c3860`) & `SetBaseAttackRating` (`0x080bf640`)**:
  - `base_ar = m_nDexterity * 4 - 28` (`leal -0x1c(,%eax,4)`), `ChangeCurDexterity` (`0x080c3960`) cộng `delta * 4` vào `+0x1244`.
- Đã bỏ `+ 1` và `+ 50` trong `damage_min` / `damage_max` ở `bins/gameserver/src/player.rs`.


---

## Phần 20 - Phạt kinh nghiệm khi chết do quái (`KNpc::DeathPunish`, `#347`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpc::DeathPunish(int, int, int)` | `0x08098140` | Nhánh chết do quái (`0x08098347`): cấp `<= 10` mất `2%` `next_exp`, cấp `>= 11` mất `3%` (`next_exp > 99_999` chia `100` trước rồi nhân tỷ lệ); tối đa `130_000` (`0x1fbd0`); có tổ đội nhân `(7 - n) / 7`; không vượt quá `exp` hiện có. | `player.rs` (`apply_npc_death_punish_with_team`) |
| `KTeam::GetAroundTeammateNum(int)` | `0x080e4ee0` | Đếm đồng đội khác (**không tính chính người chết**) cùng bản đồ có `GetDistanceSquare <= 0xfffff` (`1_048_575`, tức khoảng cách `< 1024` MPS). | `combat.rs` (`around_teammate_count`) |

---

## Phần 20 - Kích hoạt ngũ hành ô ngựa (`#310`)

Disassembly từ `re/dump/jx_linux_y` (6.0 Bạch Kim) bằng `objdump -d` (phiên này chưa cấu hình REA MCP / Ghidra 12.2):

| Hàm / Bảng | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KItemList::GetEquipEnhance(int nPlace, int bIgnoreAllActive)` | `0x08078f20` | Với cả hai nhánh `bIgnoreAllActive != 0` (`0x08078f42..0x08078f4a`) và `bIgnoreAllActive == 0` (`0x08078f69..0x08078f6f`), nếu `(unsigned)(nPlace - 10) <= 4` thì trả `3` trực tiếp trước khi tra `ms_ActivedEquip`. Trong phạm vi SHXT chỉ áp ô ngựa (`nPlace == 10`). | `player.rs` (`equip_active_count` trả `3` cho `slot == 10` khi không hỏng; giữ nguyên điều kiện đang cưỡi trong `compute_equip_bonuses`) |
| `KItemList::GetActiveAttribNum(int nItemIdx)` | `0x08079030` | Duyệt các ô `0..15`, gọi `GetEquipEnhance(slot, 0)`. | `player.rs` (`equip_active_count`) |
| `KItemList::ms_ActivedEquip` | `0x082b1080` | `slot 10: [10, 10]` (ô 11..14 là sau SHXT, không đưa vào). | `item.rs` (`ACTIVATED_BY[10] = [10, 10]`) |

---

## Chi phí thi triển kỹ năng (`#248`)

Đối chiếu bằng `objdump -d` trên `re/dump/jx_linux_y` (chưa cấu hình REA/Ghidra MCP trong phiên này) và `re/dump/src/KNpc_combat.c`, `re/dump/src/KSkill.c`:

- **`KNpc::Cost(NPCATTRIB, int, int)` (`0x080903f0`)**:
  - Chỉ kiểm tra/trừ khi `m_Kind == 1` (`0x24(%edx) == 1`, người chơi); NPC luôn trả `1`.
  - Ánh xạ `nType`: `0` = Mana (`+0x118c`), `1` = Stamina (`+0x1194`), `2` = Life (`+0x117c`), khác trả `0`.
  - So sánh biên: `current >= cost` (`cmpl %ecx, %eax; jl 0x8090420`). Nếu `bOnlyCheck == 0`, trừ `cost` (`subl %ecx, %eax`) và trả `1`.
- **`KSkill::GetSkillCost` (`0x08107e70`)**: trả `m_nCost` (`+0x98`).
- **`KSkill::GetSkillCostType` (`0x08107e80`)**: trả `m_nSkillCostType` (`+0x9c`).
- **`KSkill::AddMagicAttribute` (`0x081023e0`)**: thuộc tính `1` (`skill_cost_v`) ghi đè `m_nCost`, thuộc tính `2` (`skill_costtype_v`) ghi đè `m_nSkillCostType`; khai báo lặp ghi đè theo thứ tự xuất hiện (lần cuối thắng).
- **`KNpc::DoSkill` (`0x0809c320`)**: kiểm tra `CanCast` và điều kiện/tầm đánh (`vptr[6]`) trước khi gọi `KNpc::Cost(this, nType, nCost, 0)`. Chỉ trừ một lần mỗi lần thi triển; missile con không tự gọi `Cost`.
- Dữ liệu `data/client/settings/skills.txt` (704 dòng): 685 dòng `SkillCostType=0` (Mana), 18 dòng `SkillCostType=2` (Life, nhóm kỹ năng Thiên Vương như 29-37, 40-42, 322-325, 407-408), 1 dòng `SkillCostType=1` (Stamina, kỹ năng 210 Khinh công với `CostValue=50`). 4 dòng lặp `skill_cost_v` (17, 218, 271, 272).
- Lệnh `aura` trong `listen/commands.rs` chỉ bật/tắt trạng thái `active_aura` (không đi qua `KNpc::DoSkill`), nên không gọi `KNpc::Cost` khi chọn/tắt vòng sáng.


---

## Phần 20 - Cửa hàng chỉ bán đúng danh sách và đúng giá gốc (`#355`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KBuySell::Buy(int, int, int, int, int, int)` | `0x081fe950` | Chỉ bán món nằm trong cửa hàng đang mở (`buysell.txt`), tính giá theo `KGoods::GetPrice`. | `listen/commands.rs` (`buy`) |
| `KGoods::GetPrice(CurrencyType)` | `0x082050e0` | Trả về giá bán của mặt hàng trong `goods.txt` (khi cột giá trống thì rơi về giá gốc của vật phẩm). | `item.rs` (`resolve_good_price`), `listen/commands.rs` (`buy` nhánh thuốc) |
| `KBuySell::AddGoodsToPlayer(...)` | `0x081fc3c0` | Gọi `KItemSet::Add(pGoods, -1, ...)` giữ nguyên giá gốc của `KItem` từ bảng vật phẩm, không ghi đè bằng giá cửa hàng. | `item.rs` (`make_good_instance` đặt `ItemInstance.price = tpl.price`) |
| `KBuySell::Sell(int, int, int)` | `0x081fbd50` | Kiểm tra sở hữu, `m_FightMode == 0`, không phải vật phẩm nhiệm vụ (`nItemGenre != 4`), không khóa/cấm bán và khớp cửa hàng `m_nBuyIdx`. Tính giá `KItem::GetPrice(pItem) / 4` (chia nguyên có dấu về 0, không ép tối thiểu 1). Bản gốc luôn gọi `KItemList::Remove` + `KItemSet::Remove` để bán cả chồng. Mở rộng Rust (`#475`): hỗ trợ `sell <uid> <qty>` qua cờ `shop_open <id> sell_qty=1`, tính tiền theo đúng số lượng bán `(price * qty) / 4`, chỉ xóa vật phẩm khi bán hết. | `item.rs` (`sell_price_for_qty`), `listen/commands.rs` (`sell`, `shop_open`) |

---

## Phần 20 - Kiểm tra cùng bản đồ, đứng dậy và hủy giao dịch (`#354`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KPlayer::c2sTradeReplyStart(unsigned char*)` | `0x080cbbb0` | Kiểm tra `SubWorld[target].m_SubWorldID == SubWorld[self].m_SubWorldID` (`0x080cbc9c..0x080cbcc9`); nếu `m_Doing == 8` (`do_sit`) thì gọi `KNpc::SendCommand(do_stand=1, 0, 0, 0)` cho cả hai người chơi (`0x080cbe02..0x080cbe8d`). Không có thời hạn cho giao dịch đã mở. | `trade.rs` (`trade_accept`) |
| `KPlayer::TradeDecision(unsigned char*)` | `0x080cdcc0` | Kiểm tra `SubWorld[other].m_SubWorldID == SubWorld[self].m_SubWorldID` (`0x080cdd55..0x080cdd89`); khác bản đồ thì return ngay không đổi trạng thái khóa/xác nhận. Không có thời hạn cho giao dịch đã mở. | `trade.rs` (`trade_lock`, `trade_confirm`, `expire_sessions`) |
| `KNpc::ChangeWorld(unsigned long, int, int)` | `0x0809a510` | Gọi `KPlayer::CancelTrade()` (`0x080c2870`) tại `0x0809abb9` và `0x0809aef0`. | `trade.rs` (`close_for_player_locked`), `listen/commands.rs` |
| `KNpc::DoDeath(int, int)` | `0x0809def0` | Gọi `KPlayer::CancelTrade()` (`0x080c2870`) tại `0x0809e30d`. | `pk.rs` (`settle_death`), `listen/mod.rs` (`close_for_dead_players_locked`) |

---

## Đổi phe môn phái và lưu `nLastSect` (`#277`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `LuaChangePlayerFaction` (`SetFaction`) | `0x0812a860` | Luôn gọi `LeaveCurFaction` trước. Chuỗi rỗng trả `1`. Chuỗi khác rỗng gọi `AddFaction(char*)` và trả `0`/`1`. | `lua_vm/api/player.rs` (`cb_set_faction`) |
| `KPlayer::LeaveCurFaction` | `0x080c3050` | Đặt `m_nCurFaction = -1` (giữ `m_nLastAddFaction`), gọi `KNpc::SetCamp(4)` (`camp_free`) và đồng bộ client. | `cb_set_faction` (`faction.clear()`, `camp = 4`, `cur_camp = 4`) |
| `KPlayer::AddFaction` (chuỗi / số) | `0x080c3130` / `0x080c30b0` | Gọi `KPlayerFaction::AddFaction(series, fid)` (`0x080d9b40` / `0x080d9a10`): kiểm tra `0 <= series <= 4` và `series * 2 <= fid < series * 2 + 2`. Thành công: cập nhật `m_nCurFaction`, `m_nLastAddFaction` (`+0x25ce8`), `SetCamp(GetGurFactionCamp())`, đồng bộ client, trả `1`. | `player.rs` (`faction_id`, `faction_matches_series`, `faction_camp`) |
| `LuaGetLastAddFactionNumber` | `0x08121ff0` | Khi có đối số hoặc player không hợp lệ trả `-1`; ngược lại trả `m_nLastAddFaction` (`+0x25ce8`). | `lua_vm/api/misc.rs` (`cb_get_last_faction_number`) |
| `LuaSetLastAddFactionNumber` | `0x08121f70` | Ghi trực tiếp `m_nLastAddFaction` (`+0x25ce8`), trả `0`. | `lua_vm/api/misc.rs` (`cb_set_last_faction_number`) |
| `SavePlayerBaseInfo` | `0x080d7b60` | Lưu `m_nCurFaction` (`+0x66`), `m_nLastAddFaction` (`nLastSect`, `+0x65`), `m_nAddTimes` (`+0x6b`). | `crates/jx-role/src/schema.rs` (`RoleData::last_faction`, mặc định `-1`) |

---

## Phần 21 - Huyền Thiên Vô Cực (630) / `DynamicMagicShieldV` (`#350`)

Đối chiếu `re/dump/src/KNpcAttribModify.c` và `re/dump/src/KNpc_combat.c` (`re/dump/jx_linux_y`, 6.0 Bạch Kim):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KNpcAttribModify::DynamicMagicShieldV` | `0x080acb80` | Slot `0xb5` (`181`): cộng `pMagic->nValue[0]` vào `m_CurrentDynamicMagicShield`. Trong dữ liệu SHXT 2006 (`kunlun.lua`, `Skills.txt`), skill `630` ghi tên `magicshield` (giá trị `50` / `230` / `370` / `550` ở cấp `1` / `10` / `15` / `20`, `v2 = -1`). | `aura.rs` (`extract_timed_bonus_from_attrs` đọc `dynamicmagicshield_v` và `magicshield`), `player.rs` (`dynamic_magic_shield`, attr `181`) |
| `KNpc::ReceiveDamage` | `0x080a1dd0` | Tính `nTotalDamage` là tổng trung bình `(min + max) / 2` dương của 4 kênh không phải độc (`damage_physics`, `damage_cold`, `damage_fire`, `damage_light`; bỏ qua `7 = damage_poison`). Truyền `&local_1c` cho các kênh này và `NULL` cho độc sát và phản đòn. | `combat.rs` (`damage_channels`, `apply_npc_skill_hit_to_player_with_team`), `pk.rs` (`strike_detailed`) |
| `KNpc::CalcDamage` | `0x0809e790` | Khi `m_CurrentDynamicMagicShield > 0` và `nTotalDamage > 0`, giảm từng phần **trước khi tính kháng**: `dmg = dmg - (shield * avg) / nTotalDamage`, nếu `<= 0` thì giữ `1` cho phần đó. Khiên **không** bị tiêu hao. Không áp `returnres_p` (ngoài phạm vi SHXT). | `combat.rs` (`apply_dynamic_magic_shield`), `client/src/skill_tooltip.rs` (fallback `dynamicmagicshield_v` ↔ `magicshield`) |

---

## Điều kiện nâng cấp skill theo `LevelUpScript` (`#329`)

Đối chiếu `KPlayer::AddSkillPoint` (`0x080ca3e0`) trong `re/dump/jx_linux_y`:

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KPlayer::AddSkillPoint` | `0x080ca3e0` | Tìm skill trong `KSkillList` (`FindSame`), kiểm tra cờ không nâng cấp được và `IsExpSkill` (nếu `0` thì kiểm tra đủ điểm `m_nSkillPoint >= nAddPoint`). Lấy `ISkill::GetSkillLevelUpScriptId()` (vtable `+0x54`): nếu `!= 0`, gọi `KPlayer::ExecuteScript(scriptId, "main", nAddPoint, 0)`, đọc lại cấp từ `KSkillList`, gửi gói đồng bộ `0x5e` và **thoát ngay** (không chạy kiểm tra `max_level`, `req_level` hay `IncreaseLevel` / trừ điểm trong C++). Script tự gọi `AddMagic`, `AddMagicPoint(-1)` và `Msg2Player`. | `player.rs` (`SkillDef::level_up_script`), `listen/commands.rs` (`add_skill_with_script`) |
| `KSkill::GetSkillLevelUpScriptId` | `0x08107e30` | Trả `m_dwSkillLevelUpScriptID` đọc từ cột `LevelUpScript` trong `Skills.txt` (5 skill SHXT: `332`, `351`, `390`, `391`, `394`). | `player.rs` (`PlayerTables::load`) |

---

## Thiên Nhẫn ngoại công Chiến Nhẫn 135, 141, 142, 361 (`#238`)

Đối chiếu `re/dump/jx_linux_y` (6.0 Bạch Kim) và bảng `data/client/settings/skills.txt`:

| Kỹ năng | ID | `Child` | `Form` / `Num` | `Rad` | `EqtLimit` | `IsUseAR` | Hàm gốc liên quan |
|---|---|---|---|---|---|---|---|
| Tàn Dương Như Huyết | `135` | `54` | `1` / `1` | `270` | `3` (mâu) | `0` | `KSkill::Cast` (`0x08105b70`), `KSkill::CastMissles` (`0x081039e0`) |
| Liệt Hỏa Tình Thiên | `141` | `56` | `3` / `16` | `300` | `3` (mâu) | `0` | `KSkill::CastCircle` (`0x08106490`) |
| Thâu Thiên Hoán Nhật | `142` | `69` | `1` / `1` | `60` | `3` (mâu) | `1` | `KSkill::Cast` (`0x08105b70`), `KNpc::CalcDamage` (`0x0809e790`) |
| Vân Long Kích | `361` | `169` | `1` / `1` | `60` | `3` (mâu) | `1` | `KSkill::Cast` (`0x08105b70`), `KNpc::CalcDamage` (`0x0809e790`) |

- Cả 4 kỹ năng đều yêu cầu cầm mâu (`EqtLimit=3`, thiếu/sai vũ khí trả `fail wrong_weapon`).
- Đạn vòng `141` tỏa đúng 16 viên theo `KSkill::CastCircle` (`0x08106490`) và bị chặn trong khu an toàn (`fight_state == 0` trả `fail safe_zone`).
- `142` và `361` có `IsUseAR=1` (tung roll chính xác theo AR vs né tránh/def mục tiêu); `135` và `141` có `IsUseAR=0` (không trượt do AR).
- Đã kiểm chứng đầy đủ qua scenario test headless `scenario_pve_tianren_238_full` trong `bins/gameserver/src/listen/tests/scenario.rs`.

---

## Phần 22 - Thanh ô nhanh 1-9 (`KItemList` immediacy bar, `#485`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KItemList::_CheckIsImmediaItemSkill` | `0x08075cb0` | Chỉ cho đặt vật phẩm `1×1` (`nWidth < 2 && nHeight < 2`) thuộc `nItemGenre == 1` (thuốc), `5` (Thổ Địa Phù), hoặc `6` (`magicscript`) khi `m_aryBaseAttrib[4].nValue[0] != 0` (cột `参数5(是否可放快捷栏)` trong `magicscript.txt`). Nếu `>= 2` gửi gói `0x8e` từ chối. | `bins/gameserver/src/item.rs` (`SimpleItemTemplate::quickbar_allowed`, `ItemCatalog::validate_quickbar_item`), `bins/client/src/hud_ui.rs` (`MagicItemCatalog::can_bind_item`) |
| `KItemList::_CheckImmediaSameGDPItem` | `0x08075e40` | Quét `m_Room[5]` (`nX = 0..9`, bỏ qua ô trống và skill có bit `0x4000000`), trả `1` nếu đã tồn tại cùng bộ `(nItemGenre, nDetailType, nParticularType)`. | `bins/gameserver/src/player.rs` (`has_duplicate_quick_gdp`) |
| `KItemList::_CheckImmediaExchange` | `0x08075ed0` | Từ chối khi `KPlayer::CheckTrading != 0`; kiểm tra `_CheckIsImmediaItemSkill(5, hand, 1)` và `!_CheckImmediaSameGDPItem(hand, 1)`. | `bins/gameserver/src/listen/commands.rs` (`bindpotion`) |
| `KItemList::ExchangeItemHand` (`case 7`) | `0x0807e180` | Nhấc, đặt và hoán đổi vật phẩm `1×1` trong `m_Room[5]` (`nPlace = 7`); từ chối khi đang giao dịch (`CheckTrading`), kích thước `>= 2`, trùng GDP (`CheckSameParticularType`) hoặc `genre == 6` thiếu cờ `m_aryBaseAttrib[4].nValue[0]`. | `bins/gameserver/src/listen/commands.rs` (`swapqpot`, `clearqpot`), `bins/client/src/hud_ui.rs` (`HeldOrigin::QuickSlot`) |
| `KItemList::EatMecidine` | `0x0807c190` / `0x0807c830` | Hỗ trợ `nPlace == 7` cho `genre == 1, 5, 6`. Với `genre == 6`, `detail == 1 \| 2`: gọi Lua `"main"`, tiêu hao 1 đơn vị khi script trả về `0` (nếu trả khác `0` hoặc gọi lỗi thì giữ nguyên); đứng dậy nếu đang `do_sit`. Ghi chú: nhánh `detail == 0` (thi triển skill theo `参数1`) và gắn skill vào ô nhanh (`SetImmediaObj` `nType == 4`) nằm ngoài phạm vi `#485`. | `bins/gameserver/src/listen/commands.rs` (`usepotion`, `execute_magic_script_item`) |

---

## Tốc độ nền, hồi phục trúng đòn và kháng theo cấp (`#297`)

Đọc trực tiếp mã máy của `re/dump/jx_linux_y` bằng `objdump` (REA MCP không có trong phiên làm việc):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `KPlayer::SetBaseSpeedAndRadius` | `0x080bf6a0` | Người chơi: đi `5` (`+0x1530`), chạy `10` (`+0x1534`), tốc độ đánh `0` (`+0x153c`), tốc độ ra chiêu `0` (`+0x1540`), hồi phục trúng đòn `0` (`+0x1550`), và `0x78` tại `+0x1544`. Con số `20/20` là mặc định của **quái** (`KNpcTemplate::InitNpcBaseData`), không phải của người chơi. | Không cộng nền: `eb.attack_speed`, `eb.cast_speed`, `eb.hit_recover` chỉ gồm bonus |
| `KNpc::RestoreNpcBaseInfo` | `0x0809d060` | Chép ba giá trị nền trên vào các trường hiện tại `+0x190c/+0x1910`, `+0x1914/+0x1918`, `+0x191c/+0x1920`; bonus trang bị và Lua cộng tiếp vào đó, mỗi nguồn một lần. | `compute_equip_bonuses` |
| `KNpcSet::LoadPlayerBaseValue` | `0x080b5560` | Đọc `[Common]` của `BaseValue.ini`: `HurtFrame` (mặc định `12`), `RunSpeed` (`10`), `WalkSpeed` (`5`), `AttackFrame` (`18`), `CastFrame` (`18`). | `PlayerTables::load` |
| `KNpc::Load` | `0x080a0d40` | Chép `AttackFrame`, `CastFrame`, `HurtFrame` vào `+0x17f0`, `+0x17f4`, `+0x17ec`. Đây là số khung hoạt ảnh, không phải tốc độ. | `attack_frame`, `cast_frame`, `hurt_frame` |
| `KNpc::DoAttack` / `DoOrdinSkill` | `0x08096ba0` / `0x0809c160` | Số khung = `khung * 100 / (100 + tốc độ)`, với tốc độ hiện tại (nền `0` + bonus). | `action_total_frames` |
| `KNpc::DoHurt` | `0x08099270` | Người chơi khựng `max(1, 12 * (100 - HitRecover) / 100)` khung; tỉ lệ khựng luôn 50%, không phụ thuộc `HitRecover`. | `CombatStatus::try_do_hurt` nhận `tables.hurt_frame` (trước đây viết cứng `10`) |
| `KPlayer::SetBaseResistData` | `0x080c5210` | Gọi năm hàm dưới với hệ (`+0x28`), cấp (`+0x20`) và cờ chuyển sinh. Được gọi khi nạp nhân vật (`KPlayer::Load` `0x080d8a90`). `KPlayer::LevelUp` (`0x080c8f30`) gọi lại năm hàm đó ở cả hai chiều tăng và giảm cấp. | `SeriesGrowth::base_resistances`, tính lại từ cấp mỗi lần đọc |
| `KLevelAdd::GetFireResist` / `GetColdResist` / `GetPoisonResist` / `GetLightResist` / `GetPhysicsResist` | `0x080db5a0` / `0x080db610` / `0x080db680` / `0x080db6f0` / `0x080db760` | `giá trị bảng * cấp / 100`, làm tròn về `0`. Hệ ngoài `0..4` hoặc cấp ngoài `1..200` trả `0`. Khi cấp trên `120` và giá trị bảng âm thì dùng cấp `120`. Nhánh sàn kháng khi đã chuyển sinh nằm ngoài phạm vi SHXT, không cài đặt. | `resist_at_level` |

- Cột kháng của `level_add.txt` vì vậy là giá trị ở cấp `100`, không phải giá trị cố định. Ví dụ hệ Mộc có kháng lôi `25`: cấp `1` là `0`, cấp `50` là `12`, cấp `90` là `22`.
- Bonus trang bị và kỹ năng cộng vào kháng nền trước, sau đó mới áp giới hạn kháng tối đa (`KNpc::CalcDamage` `0x0809e790`, `CalcCurRes` `0x08090320`).
- `BaseValue.ini` và các dòng dữ liệu của `level_add.txt` giống nhau ở client SHXT và server.

---

## Lua API Mission và NPC cho Tống Kim cổ điển (`#526`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `LuaGetPlayerMissionGroup` (`GetMSIdxGroup`) | `0x08145f10` | Trả về `group` của thành viên tại vị trí 1-based `msd_idx` trong mission (hoặc `0` nếu không có). | `bins/gameserver/src/lua_vm/api/mission.rs` (`cb_get_ms_idx_group`) |
| `LuaGetMissionPlayerParam` (`GetPMParam`) | `0x08148380` | Đọc `param1` / `param2` của thành viên tại `msd_idx` trong mission. | `bins/gameserver/src/lua_vm/api/mission.rs` (`cb_get_pm_param`), `MissionSnapshot::member_params` |
| `LuaSetMissionPlayerParam` (`SetPMParam`) | `0x081486b0` | Ghi `param1` / `param2` của thành viên tại `msd_idx` trong mission. | `bins/gameserver/src/lua_vm/api/mission.rs` (`cb_set_pm_param`), `MissionOp::SetParam`, `Mission::set_param` |
| `LuaHideNpc` (`HideNpc`) | `0x0811d400` | Ẩn NPC trùng tên trong subworld hiện tại trong `frames` khung (hoặc hiện lại nếu `0`). | `bins/gameserver/src/lua_vm/api/world.rs` (`cb_hide_npc`), `NpcOp::Hide` |
| `LuaNpcIndexToPlayerIndex` (`NpcIdx2PIdx`) | `0x08138fb0` | Chuyển chỉ số NPC của người chơi sang player index/ID (`> 0`). | `bins/gameserver/src/lua_vm/api/world.rs` (`cb_npc_idx2pidx`) |
| `LuaAddLeadExp` (`AddLeadExp`) | `0x08123270` | Cộng kinh nghiệm thống lĩnh cho người chơi hiện tại. | `bins/gameserver/src/lua_vm/api/player.rs` (`cb_add_lead_exp`) |

---

## Cờ phạt chết và khóa đổi PK trong chiến trường (`#525`)

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `LuaSetDeathPunish` (`SetPunish`) | `0x081228f0` | Bật/tắt cờ phạt khi chết của người chơi (`m_bDeathPunish`); khi bằng `0`, chết trong chiến trường không mất EXP, tiền hoặc rơi đồ. | `PlayerStats::death_punish`, `cb_set_punish`, `bins/gameserver/src/pk.rs` (`settle`), `bins/gameserver/src/combat.rs` |
| `LuaForbidChangePKFlag` (`ForbidChangePK`) | `0x08122a20` | Đặt `m_bForbidClientChangePKFlag`; chặn người chơi tự đổi chế độ PK phía client. | `PlayerStats::forbid_change_pk`, `cb_forbid_change_pk`, `bins/gameserver/src/listen/commands.rs` (`"pk"`) |
| `KPlayerPK::SetNormalPKState` | `0x080dad60` | Chỉ cho phép đổi chế độ PK khi `bForce != 0` hoặc `m_bForbidClientChangePKFlag == 0`. | `bins/gameserver/src/listen/commands.rs` (`"pk"`) |
| `LuaSetCreateTeamOption` (`SetCreateTeam`) | `0x0812e710` | Bật/tắt quyền tạo/mời tổ đội của người chơi trong chiến trường. | `PlayerStats::allow_create_team`, `cb_set_create_team`, `bins/gameserver/src/team/glue.rs` (`"team_invite"`) |
| `KNpc::DeathPunish` | `0x08098140` | Bỏ qua phạt EXP, tiền và rơi đồ khi người chơi có cờ `death_punish == false`. | `bins/gameserver/src/pk.rs`, `bins/gameserver/src/combat.rs` |

---

## Phần 23 - Đọc/ghi người chơi theo biến toàn cục `PlayerIndex` (`#361`)

Đối chiếu trực tiếp disassembly từ `re/dump/jx_linux_y` (6.0 Bạch Kim):

| Hàm | Địa chỉ | Kết luận | Cài đặt Rust |
|---|---|---|---|
| `SetPlayerIndex(lua_State*, int)` | `0x08115910` | Kiểm tra `(unsigned)(nIndex - 1) <= 0x4ae` (`1..=1199`, `MAX_PLAYER = 1200`), gọi `lua_pushnumber` + `lua_setglobal(L, "PlayerIndex")` (chuỗi tại `0x0824a7b5`). | `lua_vm/mod.rs` (`run_loaded_script` đặt `PlayerIndex = caller_pid` khớp `fnv1a(acct)` và `GetTeamMember`) |
| `GetPlayerIndex(lua_State*)` | `0x0811db20` | Đọc global `"PlayerIndex"`: nếu `nil`, không phải số, hoặc ngoài `1..=1199` trả `-1`. Kiểm tra `Player[idx].m_nIndex` (offset `+0x20404`): phải thỏa `0 <= m_nIndex < MAX_NPC` (`[0x82bb4a8]`), ngược lại trả `-1` (người đã thoát có `m_nIndex` không hợp lệ). | `lua_vm/mod.rs` (`ScriptCtx::current_player_id`) |
| `LuaGetTeamMemberId` (`GetTeamMember`) | `0x08127510` | Gọi `GetPlayerIndex(L)` để lấy đội của người chơi hiện tại, trả `nCaptain` (slot `1`) hoặc thành viên thứ `n` (`2..=8`), nếu không hợp lệ đẩy `-1.0`. | `lua_vm/api/player.rs` (`cb_get_team_member` trả `fnv1a(acct)` khớp `PlayerIndex`) |
| Callback khi `GetPlayerIndex(L) <= 0` | `0x0813aaf0`, `0x08127fb0`, `0x081246c0`, `0x08129140`, `0x081290d0`, `0x08128780`, `0x08124d50`, `0x08124430`, `0x08127460` | Không báo lỗi Lua và không tác động lên người chơi khác: `GetTask`/`GetName` đẩy `nil`; `GetLevel` trả `0` giá trị (`nil`); `GetCash`/`Pay`/`GetTeamSize` đẩy `0`; `SetTask`/`Earn`/`Msg2Player`/`Say`/`Talk` bỏ qua (no-op, trả `0`). | `lua_vm/api/*.rs` (`cur_player` / `cur_slot_mut`), `listen/commands.rs` (`run_role_script_arg`, `apply_other_script_players_locked`, `deliver_other_script_players`) |
