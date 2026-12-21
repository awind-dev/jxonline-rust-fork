# RE.md — Tài liệu Reverse Engineering `jx_linux_y` (6.0 Bạch Kim)

Tài liệu chung ghi lại binary server C++ **`~/jxser_6_bachkim/server1/jx_linux_y`** (bản **6.0 Bạch Kim**, **không bị pack, không bị strip, đầy đủ `debug_info` DWARF & 8.054 hàm gốc C++**), dùng để đối chiếu với mã nguồn cổ `original-jxonline-minhphung/` khi phát triển `jxonline-rust`.

---

## Thông tin binary & cách tra cứu

- [re/dump/jx_linux_y](re/dump/jx_linux_y) (`31 MB`, `ELF 32-bit LSB executable, Intel 80386, with debug_info, not stripped`).
- [re/dump/core_functions.txt](re/dump/core_functions.txt) — toàn bộ **8.054 hàm gốc (`STT_FUNC`)** trích từ `.symtab` (`địa_chỉ\tkích_thước\ttên_mangled`).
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
