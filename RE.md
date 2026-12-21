# RE.md — Tài liệu Reverse Engineering `server_start` (VNG)

Tài liệu chung ghi lại bản dump RAM, danh sách hàm/địa chỉ đã định vị và phân tích chi tiết từng tính năng từ binary C++ `~/server1/server_start` (VNG), dùng để đối chiếu với mã nguồn cổ `original-jxonline-minhphung/` khi phát triển `jxonline-rust`.

---

## Thông tin bản dump & cách tra cứu

- [re/dump/server_start_unpacked_text.bin](re/dump/server_start_unpacked_text.bin) (`2.5 MB`, image phẳng `base = 0x08048000`, `entry = 0x0804ac90` — gồm `.init`, `.plt`, `.text`, `.fini`, `.rodata`, `.gcc_except_table`).
- [re/dump/maps.txt](re/dump/maps.txt) — bản đồ vùng nhớ `/proc/<pid>/maps` lúc dump.
- [re/dump/lua_bindings.txt](re/dump/lua_bindings.txt) — danh sách đầy đủ **1.345 hàm Lua binding** (`địa_chỉ\ttên_hàm`) trích từ bảng `.data`.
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

### Feature 2: Độc sát & Trộn độc — `CHỜ RE`
- Mục tiêu: `addpoisonmagic_v`, `MixPoisonDamage`, `AntiPoisonResYan`, `NpcPoisonDamageMax`, `PlayerPoisonDamageMax`, `PoisonReturnPercent`.
- Code gốc đã RE: *(chưa)*
- Phân tích: *(chưa)*

---

### Feature 3: `KMissle` & `KSkills` — `CHỜ RE`
- Mục tiêu: `CastCircle` (`141` Liệt Hỏa Tình Thiên), `CastWall`, `CastLine`, `CastSpread`, `IsUseAR`, `DmgInterval`, `StartEvent`/`FlyEvent`/`CollideEvent`/`VanishedEvent`.
- Code gốc đã RE: *(chưa)*
- Phân tích: *(chưa)*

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

