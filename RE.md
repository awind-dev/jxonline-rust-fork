# RE.md — Tài liệu Reverse Engineering `jx_linux_y` (6.0 Bạch Kim)

Tài liệu chung ghi lại binary server C++ **`~/jxser_6_bachkim/server1/jx_linux_y`** (bản **6.0 Bạch Kim**, **không bị pack, không bị strip, đầy đủ `debug_info` DWARF & 8.054 hàm gốc C++**), dùng để đối chiếu với mã nguồn cổ `original-jxonline-minhphung/` khi phát triển `jxonline-rust`.

---

## Thông tin binary & cách tra cứu

- [re/dump/jx_linux_y](re/dump/jx_linux_y) (`31 MB`, `ELF 32-bit LSB executable, Intel 80386, with debug_info, not stripped`).
- [re/dump/core_functions.txt](re/dump/core_functions.txt) — toàn bộ **8.054 hàm gốc (`STT_FUNC`)** trích từ `.symtab` (`địa_chỉ\tkích_thước\ttên_mangled`).
- Nguồn gốc trích xuất: `~/jxser_6_bachkim` (copy từ `/home/jxser_6_bachkim` trong VM `1ClickVMFull QLSV2.0.1`).
- Mở bằng **REA / Ghidra 12.2**: mở trực tiếp file ELF `/home/serenity/jxonline-rust/re/dump/jx_linux_y` (Ghidra tự đọc full DWARF struct/field/prototype).

---

## Phần 1 — Danh sách các hàm Core C++ gốc đã xác nhận

| Hàm C++ gốc (DWARF) | Địa chỉ | Ghi chú |
|---|---|---|
| `KNpcSet::GetRelation(KPlayer*, KPlayer*)` | `0x080b63d0` | Ma trận quan hệ PK giữa 2 người chơi |
| `KNpcSet::GetRelation(int, int)` | `0x080b67f0` | Overload theo index `Npc[]` |
| `KPlayerPK::SetNormalPKState(KE_NORMALPKSTATUS, int)` | `0x080dad60` | Đổi chế độ PK (`0`/`1`/`2`) |
| `KNpcAttribModify::AddPoisonDamageV(...)` | `0x080ae820` | Handler `addpoisondamage_v` (ngoại công) |
| `KNpcAttribModify::AddPoisonMagicV(...)` | `0x080ad680` | Handler `addpoisonmagic_v` (nội công) |
| `KNpcAttribModify::PoisonEnhanceP(...)` | `0x080adb30` | Handler `poisonenhance_p` (% rút ngắn `interval`) |
| `KNpcAttribModify::MixPoisonDamage(...)` | `0x080b07f0` | Công thức trộn 2 luồng độc `(dmg, time, interval)` |
| `KMissle::ProcessCollision(int, int, int, int, int, int)` | `0x0808c950` | Xử lý va chạm đạn chính |
| `KMissle::ProcessCollision()` | `0x0808ca10` | Wrapper gọi overload 6 tham số khi `m_byClientSend == 0` |
| `KSkill::GetMissleGenerateTime(int)` | `0x08100bd0` | Tính trễ sinh đạn theo `MslsGenerate` |
| `KSkill::OnMissleEvent(unsigned short, KMissle*)` | `0x081057e0` | Chuỗi sự kiện `Start`/`Fly`/`Collide`/`Vanish` |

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
    // Đồ sát: đánh được mọi chế độ (0, 1, 2), không kể màu sắc
    // (trừ cùng đội, cùng bang hoặc khu phi chiến đấu / tân thủ camp == 0)
  } else if (pk1 == emNORMALPKSTAT_EXERCISE) {
    if (pk2 == emNORMALPKSTAT_BUTCHER) { /* kiểm tra đội/bang để tự vệ */ }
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
- **`Chiến đấu (1)` vs `Đồ sát (2)`:** **Đánh được** (trừ cùng đội / bang hội liên minh).
- **`Đồ sát (2)`:** **Đánh được bất kỳ ai (`0`, `1`, `2`) không kể màu sắc** (trừ khu phi chiến đấu `m_FightMode == 0`, tân thủ `m_CurrentCamp == 0`, cùng đội hoặc cùng bang).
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
