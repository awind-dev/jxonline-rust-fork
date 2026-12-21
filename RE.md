# RE.md — Tài liệu Reverse Engineering `jx_linux_y` (6.0 Bạch Kim)

Tài liệu chung ghi lại binary server C++ **`~/jxser_6_bachkim/server1/jx_linux_y`** (bản **6.0 Bạch Kim**, **không bị pack, không bị strip, đầy đủ `debug_info` DWARF & 8.054 hàm gốc C++**), dùng để đối chiếu với mã nguồn cổ `original-jxonline-minhphung/` khi phát triển `jxonline-rust`.

---

## Thông tin binary & cách tra cứu

- [re/dump/jx_linux_y](re/dump/jx_linux_y) (`31 MB`, `ELF 32-bit LSB executable, Intel 80386, with debug_info, not stripped`).
- [re/dump/core_functions.txt](re/dump/core_functions.txt) — toàn bộ **8.054 hàm gốc (`STT_FUNC`)** trích từ `.symtab` (`địa_chỉ\tkích_thước\ttên_mangled`).
- [re/dump/lua_functions.txt](re/dump/lua_functions.txt) — toàn bộ **1.244 hàm Lua API (`TLua_Funcs`)** mà binary hỗ trợ (`địa_chỉ\ttên_lua\ttên_mangled`).
- Nguồn gốc trích xuất: `~/jxser_6_bachkim` (copy từ `/home/jxser_6_bachkim` trong VM `1ClickVMFull QLSV2.0.1`).
- Mở bằng **REA / Ghidra 12.2**: mở trực tiếp file ELF `/home/serenity/jxonline-rust/re/dump/jx_linux_y` (Ghidra tự đọc full DWARF struct/field/prototype).

---

## Phần 1 — Danh sách các hàm Core C++ gốc chủ chốt (trích từ `core_functions.txt`)

Đối chiếu từ **8.054 hàm gốc** trong [core_functions.txt](re/dump/core_functions.txt) với nhánh **`main`** hiện tại của `jxonline-rust`:
- **`✅ Có`**: Đã có cài đặt tương đương hoạt động trong `bins/gameserver/src/`.
- **`🟡 Một phần`**: Đã có phiên bản rút gọn/chưa đủ hết logic gốc (hoặc đang nằm trên nhánh PR chưa merge).
- **`❌ Chưa có`**: Chưa triển khai trong `jxonline-rust`.

**Thống kê nhanh (81 hàm chủ chốt / 12 lớp):** `✅ Có`: **35** · `🟡 Một phần`: **26** · `❌ Chưa có`: **20**.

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
| `KPlayerPK::CloseAll()` | `0x080da7a0` | 31 | ❌ Chưa có | Đóng mọi trạng thái PK/cừu sát khi thoát/đổi map |
| `KPlayerPK::SetPKValue(int)` | `0x080dac80` | 105 | ❌ Chưa có | Điểm PK `0..10` chưa có trên `main` (đang làm ở PR #80) |
| `KPlayerPK::AddPKValue(int)` | `0x080dacf0` | 105 | ❌ Chưa có | Cộng/trừ điểm PK chưa có trên `main` (đang làm ở PR #80) |
| `KPlayerPK::SetNormalPKState(KE_NORMALPKSTATUS, int)` | `0x080dad60` | 376 | ✅ Có | Đổi chế độ `pk_mode` `0/1/2` (`player.rs`, `listen.rs`) |

### 1.3 `KNpc` (16 hàm) — Hành vi, kỹ năng, sát thương & di chuyển NPC/người chơi

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KNpc::RestoreLiveData()` | `0x08090710` | 5 | 🟡 Một phần | Hồi sinh/khôi phục chỉ số (`player.rs`, `combat.rs`) |
| `KNpc::ModifyAttrib(int, KMagicAttrib*, int)` | `0x080930f0` | 80 | ✅ Có | Áp dụng thuộc tính kỹ năng/trang bị (`player.rs`) |
| `KNpc::SetImmediatelySkillEffect(...)` | `0x080932e0` | 80 | 🟡 Một phần | Hiệu ứng tức thời (hồi máu/MP, giải độc…) (`listen.rs`, `player.rs`) |
| `KNpc::DeathCalcPKValue(int, int, int&)` | `0x080948c0` | 891 | ❌ Chưa có | Tính phạt chết & rơi đồ theo `PKPunish.txt` (chỉ mới có hằng trong `boot.rs`, logic ở PR #80) |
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
| `KNpcAttribModify::CastSpeedV(...)` | `0x080ae680` | 47 | ✅ Có | Tốc độ xuất chiêu nội công (`player.rs`, `aura.rs`) |
| `KNpcAttribModify::AttackSpeedV(...)` | `0x080ae6b0` | 47 | ✅ Có | Tốc độ đánh ngoại công (`player.rs`, `aura.rs`) |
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
| `KMissle::Init(5 int)` | `0x0808b910` | 10 | 🟡 Một phần | `ActiveMissile` cho đạn vòng (`listen.rs`); bản đầy đủ ở nhánh `feat/server-kmissle-simulation` |
| `KMissle::DoVanish(int)` | `0x0808c540` | 295 | 🟡 Một phần | Kết thúc đạn (`listen.rs`); `VanishedEvent` ở nhánh `feat/server-kmissle-simulation` |
| `KMissle::DoCollision()` | `0x0808c670` | 163 | 🟡 Một phần | Va chạm (`listen.rs`); `CollideEvent` ở nhánh `feat/server-kmissle-simulation` |
| `KMissle::ProcessDamage(int)` | `0x0808c720` | 552 | ✅ Có | Tính sát thương khi đạn trúng & push `hit`/`miss` (`listen.rs`) |
| `KMissle::ProcessCollision(6 int)` | `0x0808c950` | 183 | 🟡 Một phần | Quét đoạn thẳng cho đạn vòng (`listen.rs`); bản đầy đủ ở nhánh `feat/server-kmissle-simulation` |
| `KMissle::ProcessCollision()` | `0x0808ca10` | 77 | 🟡 Một phần | Kiểm tra `m_byClientSend == 0` có trên nhánh `feat/server-kmissle-simulation` |
| `KMissle::CheckCollision()` | `0x0808ca60` | 365 | 🟡 Một phần | Có `swept-segment`; `TestBarrier` trên nhánh `feat/server-kmissle-simulation` |
| `KMissle::OnFly()` | `0x0808d8e0` | 1349 | 🟡 Một phần | Quỹ đạo bay thẳng/vòng (`listen.rs`); đủ `MoveKind` trên nhánh `feat/server-kmissle-simulation` |
| `KMissle::Activate()` | `0x0808de30` | 643 | 🟡 Một phần | `tick_missiles` (`listen.rs`); bản đầy đủ ở nhánh `feat/server-kmissle-simulation` |

### 1.6 `KSkill` & `ISkill` (15 hàm) — Sinh đạn, kiểm tra & sự kiện kỹ năng con

| Hàm C++ gốc | Địa chỉ | Size | Trạng thái | Ghi chú / đối chiếu Rust |
|---|---|---|---|---|
| `KSkill::GetMissleGenerateTime(int)` | `0x08100bd0` | 222 | ❌ Chưa có | Chưa có trên `main` (đã làm ở `feat/server-kmissle-simulation`) |
| `KSkill::CanCastSkill(int, int&, int&)` | `0x08101010` | 1358 | 🟡 Một phần | Kiểm tra MP/tầm/vũ khí/cưỡi ngựa cơ bản (`listen.rs`, `player.rs`) |
| `KSkill::CastMissles(...)` | `0x081039e0` | 7667 | 🟡 Một phần | Mới có `spawn_ring_missiles` (`listen.rs`); `spawn_skill_missiles` ở nhánh `feat/server-kmissle-simulation` |
| `KSkill::OnMissleEvent(ushort, KMissle*)` | `0x081057e0` | 760 | ❌ Chưa có | Chưa có trên `main` (đã làm ở `feat/server-kmissle-simulation`) |
| `KSkill::Cast(...)` | `0x08105b70` | 576 | ✅ Có | Dispatch thi triển kỹ năng (`listen.rs`) |
| `KSkill::CastChildSkill(...)` | `0x08105db0` | 335 | ❌ Chưa có | Chưa có trên `main` (đã làm ở `feat/server-kmissle-simulation`) |
| `KSkill::CastSpread(...)` | `0x08105f00` | 1411 | ❌ Chưa có | Chưa có trên `main` (đã làm ở `feat/server-kmissle-simulation`) |
| `KSkill::CastCircle(...)` | `0x08106490` | 956 | 🟡 Một phần | `spawn_ring_missiles` (`listen.rs`); đủ dạng trên nhánh `feat/server-kmissle-simulation` |
| `KSkill::CastWall(...)` | `0x08106850` | 992 | ❌ Chưa có | Chưa có trên `main` (đã làm ở `feat/server-kmissle-simulation`) |
| `KSkill::CastExtractiveLineMissle(...)` | `0x08106c30` | 959 | ❌ Chưa có | Chưa có trên `main` (đã làm ở `feat/server-kmissle-simulation`) |
| `KSkill::CastLine(...)` | `0x08106ff0` | 839 | ❌ Chưa có | Chưa có trên `main` (đã làm ở `feat/server-kmissle-simulation`) |
| `KSkill::CastZone(...)` | `0x08107340` | 1088 | ❌ Chưa có | Chưa có trên `main` (đã làm ở `feat/server-kmissle-simulation`) |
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
- **So với `original-jxonline-minhphung/`:** bản Minh Phụng cổ (`KNpcSet.cpp:1182`) chỉ kiểm tra cờ PK của **người đánh** (`nId1`), nên `Chiến đấu` đánh được `Luyện công`. Bản **6.0 Bạch Kim (`jx_linux_y`)** kiểm tra **cả hai** (`pk1` và `pk2`) và bổ sung `KTongWar` (bang chiến).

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

---

### Feature 4: Công thức sát thương & tốc đánh — `CHỜ RE`
- Mục tiêu: `AttackFrame`, `CastFrame`, `physicsenhance_p`, `magicdamage_p`, kháng ngũ hành, hút sinh/nội lực.

---

### Feature 5: Phạt chết & điểm PK — `CHỜ RE`
- Mục tiêu: `PKPunish.txt`, rơi tiền/trang bị, trừ EXP.

---

### Feature 6: Trang bị, Ngũ hành, Độ bền & Rơi đồ — `CHỜ RE`
- Mục tiêu: kích dòng ẩn ngũ hành, bộ hoàng kim, `AbradeEquipments`, `DropRate`.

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
| `GetItemCount` | `LuaGetTaskItemCount` | `0x812cc30` | ✅ Có | `cb_have_item` |
| `Sale` | `LuaSale` | `0x812f920` | ✅ Có | `cb_sale` |
| `OpenBox` | `LuaOpenBox` | `0x813ee70` | ✅ Có | `cb_open_box` |
| `SetTimer` | `LuaSetTimer` | `0x812f670` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `StopTimer` | `LuaStopTimer` | `0x812f640` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `GetRestTime` | `LuaGetRestTime` | `0x8127ba0` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `SetPropState` | `LuaSetObjPropState` | `0x811cfc0` | 🟡 Một phần | Stub (`cb_noop_zero`) |
| `IncludeLib` | `Lua_IncludeLib` | `0x8142a70` | 🟡 Một phần | Stub (`cb_noop_zero`) |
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
| `GetName` | `LuaGetPlayerName` | `0x8124d50` | ✅ Có | `cb_get_name` |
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

## Phần 5 — Đối chiếu mã thuộc tính `KNpcAttribModify` / `KMagicAttrib.h` (#43)

Đối chiếu `original-jxonline-minhphung/shared/Core/Src/KMagicAttrib.h` & `KNpcAttribModify.cpp` với `EquipBonuses` / `compute_equip_bonuses` trong `bins/gameserver/src/player.rs`:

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

### 5.1 Kiểm chứng trực tiếp với `jx_linux_y` (6.0 Bạch Kim, REA + Ghidra 12.2)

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
| `KNpcAttribModify::BurnTimeReduceP` | `0x080acac0` | **Stub rỗng** (`return;`, 5 byte) |
| `KNpcAttribModify::BadStatusTimeReduceV` | `0x080acab0` | **Stub rỗng** (`return;`, 5 byte) |
