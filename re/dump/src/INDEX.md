# `re/dump/src/` — Mã giả C decompile từ `jx_linux_y` (6.0 Bạch Kim)

Thư mục lưu các file C pseudocode decompile bằng **REA 7.2.0 + Ghidra 12.2** từ binary gốc [re/dump/jx_linux_y](../jx_linux_y) (SHA-256: `7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c`, đầy đủ DWARF `debug_info`).

Mục đích: đọc & đối chiếu nhanh logic gốc giống như đọc `original-jxonline-minhphung/` mà không cần mở lại Ghidra mỗi lần audit.

> Lưu ý: Đây là pseudocode decompile để đối chiếu logic, không phải mã nguồn C++ gốc có thể biên dịch lại.

## Đợt 1 — Lõi combat, sát thương & PK (`✅ Hoàn thành`)

| File | Class / Nhóm | Số hàm | Dòng | Mô tả |
|---|---|---:|---:|---|
| [KNpcSet.c](KNpcSet.c) | `KNpcSet` | 27/27 | 1.608 | Toàn bộ `KNpcSet`: `GetRelation` (ma trận PK), `Add`, `Remove`, `Init`, `GenRelationTable`... |
| [KPlayerPK.c](KPlayerPK.c) | `KPlayerPK` | 18/18 | 728 | Toàn bộ `KPlayerPK`: `SetNormalPKState`, `SetPKValue`, `AddPKValue`, `EnmityPK*`, `ExercisePK*`, `CloseAll`... |
| [KNpcDeathCalcExp.c](KNpcDeathCalcExp.c) | `KNpcDeathCalcExp` | 6/6 | 464 | Toàn bộ `KNpcDeathCalcExp`: `Active`, `AddDamage`, `CalcExp`, `GetDistributeInfo`, `Clear`, `Init` |
| [KNpc_combat.c](KNpc_combat.c) | `KNpc` (Combat Core) | 18/18 | 2.100 | `CalcDamage`, `ReceiveDamage`, `SetStateSkillEffect`, `SetImmediatelySkillEffect`, `DeathCalcPKValue`, `DoDeath`, `DoAttack`, `DoMagic`, `DoJump`, `DoHurt`, `DoSkill`, `OnSkill`, `CastMeleeSkill`, `ServeMove`, `Activate`, `ModifyAttrib`, `RestoreLiveData`, `ClearNormalState` |

## Các đợt kế tiếp (`⏳ Chờ làm`)

- **Đợt 2 — Kỹ năng & đường đạn:** `KMissle.c` (31 hàm), `KSkill.c` (55 hàm), `KSkillList.c` (34 hàm), `KNpcAttribModify.c` (170 hàm).
- **Đợt 3 — Trang bị, rơi đồ, shop & giao dịch:** `KItemDrop.c`, `KItem.c` (57 hàm), `KItemSet.c` (18 hàm), `KItemGenerator.c` (36 hàm), `KBuySell.c` (30 hàm), `KItemList.c` (nhóm cốt lõi).
- **Đợt 4 — Player, Team, World & AI:** `KPlayer.c` (chia nhóm), `KTeam.c` (25 hàm), `KNpcAI.c` (45 hàm), `KSubWorld.c` (59 hàm), `KRegion.c` (54 hàm), `KTaskValues.c` (18 hàm), `KTaskTimerList.c` (16 hàm).
