# RE.md — Tài liệu Reverse Engineering `server_start` (VNG)

Tài liệu chung ghi lại bản dump RAM, danh sách hàm/địa chỉ đã định vị và phân tích chi tiết từng tính năng từ binary C++ `~/server1/server_start` (VNG), dùng để đối chiếu với mã nguồn cổ `original-jxonline-minhphung/` khi phát triển `jxonline-rust`.

---

## Thông tin bản dump & cách tra cứu

- [re/dump/server_start_unpacked_text.bin](re/dump/server_start_unpacked_text.bin) (`2.5 MB`, image phẳng `base = 0x08048000`, `entry = 0x0804ac90` — gồm `.init`, `.plt`, `.text`, `.fini`, `.rodata`, `.gcc_except_table`).
- [re/dump/maps.txt](re/dump/maps.txt) — bản đồ vùng nhớ `/proc/<pid>/maps` lúc dump.
- [re/dump/lua_bindings.txt](re/dump/lua_bindings.txt) — danh sách đầy đủ **1.345 hàm Lua binding** (`địa_chỉ\ttên_hàm`) trích từ bảng `.data`.
- [re/dump/core_functions.txt](re/dump/core_functions.txt) — danh sách **5.070 địa chỉ hàm Core C++** trích từ `.eh_frame_hdr` (đã gắn nhãn sẵn cho các hàm `Lua::*` và các hàm core đã RE).
- [re/dump/rtti_classes.txt](re/dump/rtti_classes.txt) — **145 tên lớp C++ RTTI (`K*`)** còn giữ trong `.rodata`.
- Script tái tạo dump: `~/tools/dump_server_start.py` (cần `libuuid.so.1` i386 tại `~/tools/lib32/`, **không cần Wine**).
- Mở bằng **REA / Ghidra 12.2**: `format = "raw-binary"`, `architecture = "x86"`, `entry_point = "0x08048000"`.

---

## Phần 1 — Danh sách các hàm & địa chỉ

### 1.1 Hàm Core C++ đã xác định

| Hàm (tên suy luận theo gốc) | Địa chỉ | Ghi chú |
|---|---|---|
| `KNpcSet::GetRelation` (`FUN_0809e610`) | `0x0809e610` | Ma trận quan hệ PK giữa 2 người chơi |
| `KPlayerPK::SetNormalPKState` (`FUN_080c34a0`) | `0x080c34a0` | Đổi chế độ PK `0`/`1`/`2`, gửi packet `0x90` |
| `KPlayerPK::GetEnmityPKState` (`FUN_080c2cc0`) | `0x080c2cc0` | Đọc trạng thái cừu sát (`2` = đang cừu sát) |
| `KPlayerPK::GetEnmityPKAim` (`FUN_080c2cd0`) | `0x080c2cd0` | Đọc mục tiêu cừu sát |
| `LoadPKRateAndConfigs` (`FUN_0809f100`) | `0x0809f100` | Nạp `PKRate.ini`, `stamina.ini`, `chatcost.ini` |
| `KNpcAttribModify::AddPoisonDamageV` (`FUN_08095470`) | `0x08095470` | Handler `addpoisondamage_v` (id `125`), độc ngoại công |
| `KNpcAttribModify::AddPoisonMagicV` (`FUN_08094330`) | `0x08094330` | Handler `addpoisonmagic_v` (id `172`), độc nội công |
| `KNpcAttribModify::PoisonEnhanceP` (`FUN_08094780`) | `0x08094780` | Handler `poisonenhance_p` (id `164`), % rút ngắn `interval` |
| `KNpcAttribModify::AddFireMagicV` (`FUN_08094400`) | `0x08094400` | Handler `addfiremagic_v` (id `171`), hỏa sát nội công |
| `ApplyPoisonDamage` (`FUN_08079470`) | `0x08079470` | Áp `poisonenhance_p` và trộn độc nội/ngoại công |
| `MixPoisonDamage` (`FUN_08097860`) | `0x08097860` | Công thức trộn 2 luồng độc `(dmg, time, interval)` |
| `KMissle::InitFromTabFile` (`FUN_08071af0`) | `0x08071af0` | Nạp `Missles.txt` (thêm `MissRate`, `DmgInterval`) |
| `KMissle::ProcessCollision` (`FUN_08072cf0`) | `0x08072cf0` | Va chạm đạn: `MissRate`, `ReceiveDamage`, `nRestHitCount` |
| `KSkill::InitFromTabFile` (`FUN_080ea4e0`) | `0x080ea4e0` | Nạp `Skills.txt` (`MisslesForm`, `MslsGenerate`, `CollideEvent`, ...) |

### 1.2 Lua Binding tiêu biểu theo nhóm *(đầy đủ 1.345 hàm trong [lua_bindings.txt](re/dump/lua_bindings.txt))*

**PK / Camp / Fight**
| Hàm | Địa chỉ | Hàm | Địa chỉ |
|---|---|---|---|
| `GetPK` | `0x08107e90` | `SetPK` | `0x08107ef0` |
| `SetPKFlag` | `0x081071c0` | `ForbidChangePK` | `0x08107140` |
| `IsForbidChangePK` | `0x081070f0` | `ForbidEnmity` | `0x08105f40` |
| `GetCamp` | `0x0810acd0` | `SetCamp` | `0x0810f660` |
| `GetCurCamp` | `0x0810ad40` | `SetCurCamp` | `0x0810f5d0` |
| `RestoreCamp` | `0x0810f590` | `GetFightState` | `0x08123fb0` |
| `SetFightState` | `0x08121b70` | `SetDeathPunish_PK10` | `0x08108080` |
| `SetDeathType` | `0x08107f80` | `Death` | `0x0811be20` |

**Skill / Magic / State**
| Hàm | Địa chỉ | Hàm | Địa chỉ |
|---|---|---|---|
| `AddMagic` | `0x08129d70` | `DelMagic` | `0x08110160` |
| `AddSkillExp` | `0x0812a010` | `Add120SkillExp` | `0x081100c0` |
| `AddSkillState` | `0x081167b0` | `AddNpcSkillState` | `0x08116660` |
| `CastSkill` | `0x0812a780` | `AddTempMagic` | `0x0812a8c0` |
| `ForbitAura` | `0x08108a70` | `ForbitSkill` | `0x081128b0` |
| `AddMaxResist` | `0x08117e20` | `GetCurrentMagicLevel` | `0x0810fd60` |
| `GetAllSkillCurInc` | `0x0810fcd0` | `GetItemMagicAttrib` | `0x08120a10` |

**Player / Stats / Level**
| Hàm | Địa chỉ | Hàm | Địa chỉ |
|---|---|---|---|
| `AddStrg` | `0x0810e540` | `AddDex` | `0x0810e5c0` |
| `AddVit` | `0x0810e4c0` | `AddEng` | `0x0810e640` |
| `AddProp` | `0x08107770` | `AddExp` | `0x0810e740` |
| `AddOwnExp` | `0x08109a50` | `AddLeadExp` | `0x08107990` |
| `CalcEnhanceExp` | `0x08105bf0` | `ForbitStamina` | `0x08119e90` |

**Item / Money / Equip**
| Hàm | Địa chỉ | Hàm | Địa chỉ |
|---|---|---|---|
| `AddItem` | `0x08111e30` | `AddItemEx` | `0x08111990` |
| `AddGoldItem` | `0x081112a0` | `AddPlatinaItem` | `0x08111280` |
| `AddQualityItem` | `0x0811f030` | `AddStackItem` | `0x0811eab0` |
| `AbradeEquipments` | `0x081172b0` | `AddMoneyObj` | `0x08107a00` |
| `BindItem` | `0x08116f50` | `AddBoxMoney` | `0x0810d5f0` |

**Team / Tong**
| Hàm | Địa chỉ | Hàm | Địa chỉ |
|---|---|---|---|
| `GetTeam` | `0x0810ba20` | `GetTeamSize` | `0x0810b880` |
| `GetTeamMember` | `0x0810b930` | `BuildATeam` | `0x0811b170` |
| `CreateTong` | `0x0810f4d0` | `GetTong` | `0x0810f090` |
| `GetTongCamp` | `0x0810ac80` | `OpenTongCamp` | `0x0810abf0` |

**NPC / Map / Task**
| Hàm | Địa chỉ | Hàm | Địa chỉ |
|---|---|---|---|
| `AddNpc` | `0x08126ce0` | `AddNpcEx` | `0x0810f910` |
| `DelNpc` | `0x08128930` | `AttackNpc` | `0x0811f430` |
| `GetAroundNpcList` | `0x081068e0` | `AddMapTrap` | `0x08102730` |
| `GetTask` | `0x0810c400` | `AddTimer` | `0x081015f0` |

---

## Phần 2 — Phân tích chi tiết theo Feature

### Feature 1: Luật PK (Luyện công / Chiến đấu / Đồ sát / Cừu sát) — `ĐÃ RE`

**Hàm liên quan:** `0x0809e610` (`GetRelation`), `0x080c34a0` (`SetNormalPKState`), `0x0809f100` (`PKRate.ini`).

**Code gốc đã RE (Ghidra 12.2, `0x0809e610`):**
```c
char FUN_0809e610(int param_1, int param_2, int param_3) {
  int iVar3  = *(int *)(param_2 + 0x2591c); // team/party idx p1
  int iVar4  = *(int *)(param_2 + 0x259d4); // pk1: 0=Luyện công, 1=Chiến đấu, 2=Đồ sát
  int iVar1  = *(int *)(param_2 + 0x20404) * 0x19d0 + _DAT_083245a0; // Npc[p1]
  int iVar7  = _DAT_083245a0 + *(int *)(param_3 + 0x20404) * 0x19d0; // Npc[p2]
  int iVar5  = *(int *)(param_3 + 0x2591c); // team/party idx p2
  int iVar6  = *(int *)(param_3 + 0x259d4); // pk2

  if (*(int *)(iVar1 + 0x1610) != 0) { // m_FightMode của p1
    if (*(int *)(iVar7 + 0x1610) == 0) goto LAB_0809e6a5;
    if (FUN_080c2cc0(param_2 + 0x259d4) == 2 && iVar10 == FUN_080c2cd0(param_2 + 0x259d4)) return '\b';
    if (FUN_080c2cc0(param_3 + 0x259d4) == 2 && iVar11 == FUN_080c2cd0(param_3 + 0x259d4)) return '\b';

    if (iVar4 == 1) {
      if (iVar6 == 1) {
        if (2 < *(int *)(iVar1 + 0x210) - 1U) return '\b';
        if (2 < *(int *)(iVar7 + 0x210) - 1U) return '\b';
        if (*(int *)(iVar1 + 0x210) != *(int *)(iVar7 + 0x210)) return '\b';
        goto LAB_0809e6c5;
      }
      if (iVar6 == 2) {
        // ... kiểm tra đội / bang liên minh ...
        goto LAB_0809e6c5;
      }
    } else if (iVar4 == 2) {
      // ... đánh được 0, 1, 2 (trừ đội / bang liên minh / tân thủ) ...
      goto LAB_0809e6c5;
    } else if (iVar4 == 0) {
      if (iVar6 == 2) { /* nhánh kiểm tra khi đối phương Đồ sát */ }
      goto LAB_0809e6a5;
    }
  }
LAB_0809e6c5:
  cVar2 = m_RelationTable[kind1][kind2][camp1][camp2];
  if (cVar2 != '\b') return cVar2;
  if (fight1 == 0 || fight2 == 0 || iVar4 == 0 || iVar6 == 0)
    return '\x01'; // relation_none
  return '\b';     // relation_enemy
}
```

**Phân tích bằng ngôn ngữ tự nhiên:**
- **Cừu sát** (`GetEnmityPKState() == 2`): hai bên đang cừu sát thì đánh được nhau ở mọi chế độ.
- **Chiến đấu (`1`) vs Chiến đấu (`1`)**: cả hai phải có màu phe `1..=3` (Chính/Tà/Trung lập) và **khác màu** mới đánh được.
- **Chiến đấu (`1`) vs Luyện công (`0`)**: **KHÔNG đánh được** — rơi xuống `LAB_0809e6c5` và bị chốt `pk1 == 0 || pk2 == 0` trả về `0x01`.
- **Chiến đấu (`1`) vs Đồ sát (`2`)**: đánh được (trừ cùng đội / liên minh bang hội).
- **Đồ sát (`2`)**: đánh được bất kỳ ai (`0`, `1`, `2`), **không kể màu sắc** — chỉ trừ khu phi chiến đấu (`m_FightMode == 0`), tân thủ (`camp == 0`), cùng tổ đội hoặc bang hội liên minh.
- **Luyện công (`0`)**: không chủ động đánh được ai.
- **Khác biệt với `original-jxonline-minhphung/`:** bản Minh Phụng cổ (`KNpcSet.cpp:1182`) chỉ kiểm tra cờ PK của **người đánh** (`nId1`), nên `Chiến đấu` đánh được `Luyện công`. Bản `server_start` (VNG) kiểm tra **cả hai** (`pk1 == 0 || pk2 == 0`).

**Cấu hình thực tế (`~/server1/settings/npc/pkrate.ini`):**
`rate=20`, `FactionPKFaction=1`, `KillerPKFaction=1`, `EnmityPK=2`, `KillPartnerPK=1`, `BeKilled=-1`, `ButcherPKExercise=1`, `NotSubPKExpPercent=-50`, `NotEnmityExpPercent=-50`, `NotFightExpPercent=-80`.

---

### Feature 2: Độc sát (Nội công vs Ngoại công), `poisonenhance_p` & Trộn độc — `ĐÃ RE`

**Hàm liên quan:** `0x08095470` (`addpoisondamage_v`, id `125`), `0x08094330` (`addpoisonmagic_v`, id `172`), `0x08094780` (`poisonenhance_p`, id `164`), `0x08094400` (`addfiremagic_v`, id `171` — đối chiếu), `0x08079470` (`ApplyPoisonDamage`), `0x08097860` (`MixPoisonDamage`).

**Code gốc đã RE (Ghidra 12.2):**

1. **`addpoisondamage_v` (`0x08095470`) & `addpoisonmagic_v` (`0x08094330`):**
```c
// Ngoại công: offset +0x11ec (dmg), +0x11f0 (time), +0x11f4 (interval)
// Nội công:   offset +0x123c (dmg), +0x1240 (time), +0x1244 (interval)
int val = *(int *)(npc + off_dmg) + attr->val;
*(int *)(npc + off_dmg) = val;
if (val < 1) {
    *(int *)(npc + off_dmg) = 0;
    *(int *)(npc + off_time) = 0;
    *(int *)(npc + off_interval) = 0;
} else {
    *(int *)(npc + off_time) = 0x3c;   // 60 frames
    *(int *)(npc + off_interval) = 10; // mỗi 10 frames
}
```
2. **So sánh với Hỏa sát nội công `addfiremagic_v` (`0x08094400`):**
```c
// Hỏa/Băng/Lôi nội công chỉ là khoảng (min, max) nên cộng thẳng:
*(int *)(npc + 0x121c) += attr->val; // min
*(int *)(npc + 0x1224) += attr->val; // max
```
3. **Áp `poisonenhance_p` & tách kênh nội/ngoại (`0x08079470`):**
```c
// param_2 = độc của skill (type 0x3f = 63, [1]=dmg, [2]=time, [3]=interval)
// param_5 == 0 -> đòn NỘI CÔNG; param_5 != 0 -> đòn NGOẠI CÔNG
if (param_2->type == 0x3f && param_2->dmg > 0) {
    out->dmg = param_2->dmg;
    out->time = param_2->time;
    int interval = ((100 - npc->poison_enhance_p) * param_2->interval) / 100;
    out->interval = (interval < 1) ? 1 : interval;
    if (param_4 > 0) {
        out->dmg += (param_4 * out->dmg) / 100;
    }
}
if (param_5 == 0) {
    // Nội công: lấy kênh +0x1238 (addpoisonmagic_v) + FUN_080791c0(npc)
    // Nếu time < 1 -> mặc định 60 (0x3c); nếu interval < 1 -> mặc định 10
    MixPoisonDamage(out, &inner_poison);
} else {
    // Ngoại công: lấy kênh +0x11e8 (addpoisondamage_v / độc vũ khí)
    MixPoisonDamage(out, &outer_poison);
}
```
4. **Công thức trộn độc `MixPoisonDamage` (`0x08097860`):**
```c
// A = param_2 = (d1=A[1], t1=A[2], f1=A[3])
// B = param_3 = (d2=B[1], t2=B[2], f2=B[3])
if (f1 == 0 || d1 == 0) {
    *A = *B; // lấy nguyên B
} else if (f2 != 0 && d2 != 0) {
    int f_sum = f1 + f2;
    A[1] = ((f_sum * d2) / f2 + (f_sum * d1) / f1) / 2;
    A[2] = (t2 * d2 * f1 + t1 * d1 * f2) / (f1 * d2 + f2 * d1);
    A[3] = f_sum / 2;
}
```

**Phân tích bằng ngôn ngữ tự nhiên:**
- **Vì sao Độc nội công và ngoại công tách kênh riêng:** Hỏa/Băng/Lôi chỉ là cặp `(min, max)` nên cộng thẳng số sát thương. Độc sát là bộ ba `(dmg, time, interval)` (mỗi `interval` frame trừ `dmg` máu, trong tổng `time` frame). Vì vậy server tách 2 kênh `+0x11e8` (ngoại công: `addpoisondamage_v` + độc vũ khí) và `+0x1238` (nội công: `addpoisonmagic_v`).
- **Tác dụng thật của `poisonenhance_p` (`164`):** Là **% rút ngắn `interval`** (khoảng cách giữa 2 lần nhảy độc), tối thiểu `1` frame (`interval = (100 - poisonenhance_p) * interval / 100`). Nó **không** kéo dài tổng thời gian, mà làm độc **nhảy nhanh hơn / dày hơn** → DPS tăng mạnh.
- **Mặc định khi có `addpoisondamage_v` / `addpoisonmagic_v`:** Luôn dùng `time = 60` (`0x3c`) frame và `interval = 10` frame (nếu giá trị `< 1`).
- **Bản chất `MixPoisonDamage`:** Khi trộn 2 luồng độc `A = (d1, t1, f1)` và `B = (d2, t2, f2)`, chu kỳ mới là trung bình cộng `f_out = (f1 + f2) / 2`, sát thương mỗi nhịp mới là trung bình của 2 luồng đã quy đổi về cùng `f_out` (tức **cộng dồn DPS** chứ không lấy trung bình đơn giản), và tổng thời gian mới là trung bình có trọng số theo `dmg * interval_kia`.
- **Khác biệt với giả thuyết trước:** Trước đây từng nghi `poisonenhance_p` chỉ là thời gian hoặc `addpoisonmagic_v` không ảnh hưởng Vô Hình Độc — binary `server_start` xác nhận rõ **`addpoisonmagic_v` (`+0x123c`) áp vào mọi đòn nội công (`param_5 == 0`)**, còn **`poisonenhance_p` (`+0x13f4`) rút ngắn trực tiếp `interval` của skill độc**.

---

### Feature 3: `KMissle` & `KSkills` — `ĐÃ RE`

**Hàm liên quan:** `0x08071af0` (`KMissle::InitFromTabFile`), `0x08072cf0` (`KMissle::ProcessCollision`), `0x080ea4e0` (`KSkill::InitFromTabFile`).

**Code gốc đã RE (Ghidra 12.2, `0x08072cf0`):**
```c
// missle + 0x150 = MissRate (từ Missles.txt, 0..100)
// missle + 0x154 = nRestHitCount (số lần trúng tối đa trước khi tự hủy)
int missRate = *(int *)(missle + 0x150);
if (missRate != 0 && Random(100) < missRate) {
    // log: "Missle nMissRate = %d ... Miss"
    return 0;
}
// Lặp danh sách magic attribs (missle + 0x17c):
//   ReceiveDamage(target, ..., useAR = missle+0x0f, ...);
//   nếu trúng: áp state/duration (FUN_08085ed0) & hiệu ứng phụ (FUN_08079cc0)
if (*(int *)(missle + 0x154) != 0) {
    *(int *)(missle + 0x154) -= 1;
    if (*(int *)(missle + 0x154) == 0) {
        DoVanish(missle, 1); // FUN_08072b10
    }
    // log: "Missle nRestHitCount = %d"
}
return 1;
```

**Đối chiếu PR `feat/server-kmissle-simulation` vs Minh Phụng gốc vs `server_start` (VNG):**

- **Phần KHỚP hoàn toàn:**
  - `KMissle::InitFromTabFile` (`0x08071af0`): khớp các cột `MissleHeight` (`<< 10`), `MoveKind`, `FollowKind`, `LifeTime`, `Speed`, `ResponseSkill`, `CollidRange`, `ColVanish`, `IsRangeDmg`, `DmgRange`, `Zspeed`, `Param1..3`, `AutoExplode`, `DmgInterval`.
  - `KSkill::InitFromTabFile` (`0x080ea4e0`): khớp `MisslesForm`, `MslsGenerate`, `MslsGenerateData`, `ChildSkillNum`, `ChildSkillId`, `ChildSkillLevel`, `EventSkillLevel`, `IsUseAR`, `ByMissle`, `StartEvent`/`StartSkillId`, `FlyEvent`/`FlySkillId`/`FlyEventTime`, `CollideEvent`/`CollidSkillId` (đúng chính tả `CollideEvent`), `VanishedEvent`/`VanishedSkillId`, `WaitTime`, `ClientSend`, `StopWhenMove`, `HeelAtParent`, `PeaceCanUse`, `StateSpecialId`, `RelativePosType`, `IsExpSkill`.
  - Cờ `IsUseAR`: cả `server_start` lẫn Minh Phụng chỉ truyền đúng `m_bUseAttackRating` vào `ReceiveDamage` (không ép roll né tránh theo `is_outer`).
  - Không có cột `MaxTimes` trong `KSkill::InitFromTabFile` (`0x080ea4e0`) — khớp với `data/server/settings/Skills.txt` hiện tại.

- **Phần KHÔNG KHỚP (mới trong VNG `server_start`, chưa có ở cả Minh Phụng lẫn PR `feat/server-kmissle-simulation`):**
  1. **`MissRate` (`missle + 0x150`):** `server_start` đọc thêm cột `MissRate` từ `Missles.txt`; nếu `Random(100) < MissRate` thì hủy va chạm ngay (`return 0`, không tính `ReceiveDamage`).
  2. **`nRestHitCount` (`missle + 0x154`):** sau mỗi va chạm thành công, nếu `nRestHitCount != 0` thì giảm `1`, về `0` sẽ gọi `DoVanish` (`FUN_08072b10`).
  3. **Trường mới trong `Skills.txt` (`0x080ea4e0`):** `TargetOther` (`+0x78`), `StatePriority` (`+0x64`), `AuraSkillId` (`+0x20`).
  4. **Chênh lệch còn lại trong PR `feat/server-kmissle-simulation`:** đường `"attack"` có target vẫn giữ nhánh `PendingProjectile` cũ (chưa chuyển hết sang `spawn_skill_missiles`); `tick_missiles` hiện mới nối `spawn_skill_missiles` cho nhánh `"cast"` (`missles_form == 3`) và các sự kiện con.

---

### Feature 4: Công thức sát thương & tốc đánh — `CHỜ RE`
- Mục tiêu: `AttackFrame`, `CastFrame`, `physicsenhance_p`, `magicdamage_p`, kháng ngũ hành, hút sinh/nội lực.
- Code gốc đã RE: *(chưa)*
- Phân tích: *(chưa)*

---

### Feature 5: Phạt chết & điểm PK — `CHỜ RE`
- Mục tiêu: `PKPunish.txt`, `\script\global\pk10_deathpunish.lua`, rơi tiền/trang bị, trừ EXP.
- Code gốc đã RE: *(chưa)*
- Phân tích: *(chưa)*

---

### Feature 6: Trang bị, Ngũ hành, Độ bền & Rơi đồ — `CHỜ RE`
- Mục tiêu: kích dòng ẩn ngũ hành, bộ hoàng kim, `AbradeEquipments`, `DropRate`.
- Code gốc đã RE: *(chưa)*
- Phân tích: *(chưa)*

---

## Phần 3 — Bảng tham chiếu nhanh

### 3.1 Struct Offsets chính *(đo từ `server_start` qua Ghidra 12.2)*

| Struct | Stride / Base | Offset | Trường (suy luận) | Trạng thái |
|---|---|---|---|---|
| `KPlayer` | `stride = 0x284d8`, array `*_DAT_08b64860` | `+0x20404` | `m_nIndex` (chỉ số `Npc[]`) | Đã xác nhận |
| `KPlayer` | | `+0x2591c` | `m_cTeam` / team index | Đã xác nhận |
| `KPlayer` | | `+0x259d4` | `m_cPK` (`KPlayerPK`) | Đã xác nhận |
| `KPlayer` | | `+0x25a14` | `m_cTong` (bang hội) | Đã xác nhận |
| `KPlayer` | | `+0x25a40` | cờ liên minh / tham gia bang chiến | Đã xác nhận |
| `KPlayerPK` | `KPlayer + 0x259d4` | `+0x00` (`[0]`) | `m_nNormalPKFlag` (`0`/`1`/`2`) | Đã xác nhận |
| `KPlayerPK` | | `+0x04` (`[1]`) | `m_nPlayerIndex` | Đã xác nhận |
| `KPlayerPK` | | `+0x08` (`[2]`) | cờ khóa đổi PK (`ForbidChangePK`) | Đã xác nhận |
| `KPlayerPK` | | `+0x10` (`[4]`) | timestamp hết cooldown về Luyện công | Đã xác nhận |
| `KNpc` | `stride = 0x19d0`, array `*_DAT_083245a0` | `+0x24` | `m_Kind` | Đã xác nhận |
| `KNpc` | | `+0x210` | `m_CurrentCamp` (`0` tân thủ, `1..3` phe, `4` tự do) | Đã xác nhận |
| `KNpc` | | `+0x1170` | `m_SubWorldIndex` | Đã xác nhận |
| `KNpc` | | `+0x11e8..+0x11f4` | `m_CurrentPoisonDamage` (`type, dmg, time, interval`) — ngoại công | Đã xác nhận |
| `KNpc` | | `+0x121c, +0x1224` | `m_CurrentMagicFireDamage` (`min, max`) — hỏa nội công | Đã xác nhận |
| `KNpc` | | `+0x1238..+0x1244` | `m_CurrentMagicPoisonDamage` (`type, dmg, time, interval`) — nội công | Đã xác nhận |
| `KNpc` | | `+0x13f4` | `m_CurrentPoisonEnhance` (`poisonenhance_p`, % rút ngắn `interval`) | Đã xác nhận |
| `KNpc` | | `+0x1610` | `m_FightMode` (`0` phi chiến đấu, `!=0` chiến đấu) | Đã xác nhận |
| `KNpcSet` | global | `+0x176c` | `m_RelationTable[kind1][kind2][camp1][camp2]` | Đã xác nhận |
| `KMissle` | — | — | *(chưa RE trên `server_start`)* | Chờ RE |
| `KSkill` | — | — | *(chưa RE trên `server_start`)* | Chờ RE |

### 3.2 Packet / Protocol ID đã ghi nhận

| ID (hex) | Hướng | Nguồn xác nhận | Ý nghĩa |
|---|---|---|---|
| `0x86` | `S -> C` | `FUN_080c34a0` (size 5, `sub = 0x23`) | Thông báo lỗi / hệ thống (chưa hết cooldown đổi về Luyện công) |
| `0x90` | `S -> C` | `FUN_080c34a0` (size 2) | Đồng bộ `m_nNormalPKFlag` (`0`/`1`/`2`) xuống client |

*(Sẽ bổ sung tiếp các `c2s_*` / `s2c_*` khác khi RE các hàm xử lý mạng.)*

### 3.3 Bảng Magic Attribute trong `.rodata` (`server_start` VNG)

Trích trực tiếp **100 tên thuộc tính** từ `.rodata` (`0x08250780`):

- **Kỹ năng & Missle (`skill_*`, `missle_*`):**
  `skill_begin`, `skill_cost_v`, `skill_costtype_v`, `skill_mintimepercast_v`, `skill_mintimepercastonhorse_v`, `skill_misslenum_v`, `skill_misslesform_v`, `skill_end`, `missle_begin`, `missle_damagerange_v`, `missle_height_v`, `missle_lifetime_v`, `missle_movekind_v`, `missle_param`, `missle_radius_v`, `missle_speed_v`, `missle_vanish`, `missle_exp_begin`, `missle_exp_end`, `missle_end`.
- **Sát thương ngoại/nội công (`add*`, `physics*`, `*enhance_p`):**
  `add_damage_p`, `addphysicsdamage_v`, `addphysicsdamage_p`, `addphysicsmagic_v`, `addcolddamage_v`, `addcoldmagic_v`, `addfiredamage_v`, `addfiremagic_v`, `addlightingdamage_v`, `addlightingmagic_v`, `addpoisondamage_v`, `addpoisonmagic_v`, `physicsenhance_p`, `coldenhance_p`, `fireenhance_p`, `lightingenhance_p`, `poisonenhance_p`, `deadlystrike_p`, `deadlystrikeenhance_p`, `fireskill_v`.
- **Độc sát & phản/giảm độc:**
  `poison2decmana_p`, `poisonarmor_v`, `poisondamagereduce_v`, `poisondamagereturn_p`, `poisondamagereturn_v`, `poisonresmax_p`, `anti_poisonres_p`, `anti_poisonres_yan_p`, `anti_poisontimereduce_p`.
- **Tốc độ, chính xác, phòng thủ, kháng & may mắn:**
  `attackspeed_v`, `attackspeed_yan_v`, `castspeed_v`, `castspeed_yan_v`, `fastwalkrun_p`, `fastwalkrun_yan_p`, `attackrating_v`, `attackrating_p`, `attackratingenhance_v`, `attackratingenhance_p`, `adddefense_v`, `adddefense_p`, `allres_p`, `allresmax_p`, `physicsarmor_v`, `physicsresmax_p`, `coldarmor_v`, `coldresmax_p`, `firearmor_v`, `fireresmax_p`, `lightingarmor_v`, `lightingresmax_p`, `lucky_v`, `lucky_v_partner`.
- **Xuyên kháng / đặc biệt VNG (`anti_*`, `pk_*`, `add120*`):**
  `anti_allres_yan_p`, `anti_coldres_p`, `anti_coldres_yan_p`, `anti_fireres_p`, `anti_fireres_yan_p`, `anti_lightingres_p`, `anti_lightingres_yan_p`, `anti_physicsres_p`, `anti_physicsres_yan_p`, `anti_maxres_p`, `anti_do_hurt_p`, `anti_do_stun_p`, `anti_sorbdamage_yan_p`, `anti_stuntimereduce_p`, `pk_punish_enhance`, `pk_punish_weaken`, `add120skillexpenhance_p`.

