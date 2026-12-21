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

## Đợt 2 — Kỹ năng & đường đạn (`✅ Hoàn thành`)

| File | Class / Nhóm | Số hàm | Dòng | Mô tả |
|---|---|---:|---:|---|
| [KMissle.c](KMissle.c) | `KMissle` | 31/31 | 1.887 | Thực thể đường đạn, quỹ đạo bay, va chạm, `ProcessDamage`, `OnFly`, `Activate` |
| [KSkill.c](KSkill.c) | `KSkill` | 50/50 | 4.103 | `CanCastSkill`, `CastMissles`, `CastSpread`/`Circle`/`Wall`/`Line`/`Zone`, `OnMissleEvent`, `GetMissleGenerateTime` |
| [KSkillList.c](KSkillList.c) | `KSkillList` | 34/34 | 1.609 | Quản lý danh sách kỹ năng nhân vật, cộng/xóa/tăng cấp skill |
| [KNpcAttribModify.c](KNpcAttribModify.c) | `KNpcAttribModify` | 170/170 | 4.777 | Toàn bộ handler `MagicAttrib` (kháng, tốc đánh, độc nội/ngoại, trộn độc `MixPoisonDamage`, may mắn...) |

## Đợt 3 — Trang bị, rơi đồ, shop & giao dịch (`✅ Hoàn thành`)

> Lưu ý phạm vi **SHXT** (xem `AGENTS.md`): `jx_linux_y` là bản 6.0 Bạch Kim nên một số hàm trong `KItemGenerator.c` / `KItemList.c` có nhánh đồ Bạch Kim / tính năng đời sau — chỉ lấy phần **core & đồ Hoàng Kim Môn Phái (HKMP)**, lược bỏ phần đời sau.

| File | Class / Nhóm | Số hàm | Dòng | Mô tả |
|---|---|---:|---:|---|
| [KItemDrop.c](KItemDrop.c) | `gGenRandomItem` / `DropRate` | 4/4 | 492 | `gGenRandomItem`, `g_LoseSingleItemFromSpecifyDropRate`, `g_GenItemDropRate`, `g_GetItemDropRate` |
| [KItem.c](KItem.c) | `KItem` | 47/47 | 1.814 | Thuộc tính, độ bền, `Abrade`, `AbradePercent` của từng vật phẩm |
| [KItemSet.c](KItemSet.c) | `KItemSet` | 18/18 | 969 | Quản lý mảng `Item[]`, `GetAbradeRange`, `CheckTradeLogFilter` |
| [KItemGenerator.c](KItemGenerator.c) | `KItemGenerator` | 36/36 | 2.374 | Sinh đồ thường/xanh/hoàng kim & random thuộc tính |
| [KBuySell.c](KBuySell.c) | `KBuySell` | 30/30 | 3.384 | Hệ thống NPC shop, mua bán |
| [KItemList.c](KItemList.c) | `KItemList` | 141/141 | 8.694 | Túi đồ, trang bị, kích ngũ hành, `Abrade*`, `BackupTrade`/`RecoverTrade` |

## Đợt 4 — Player, Team, World, Task & AI (`✅ Hoàn thành`)

| File | Class / Nhóm | Số hàm | Dòng | Mô tả |
|---|---|---:|---:|---|
| [KTeam.c](KTeam.c) | `KTeam` | 23/23 | 1.013 | Toàn bộ `KTeam`: tạo/giải tán/thêm/xóa thành viên tổ đội |
| [KNpcAI.c](KNpcAI.c) | `KNpcAI` | 45/45 | 5.860 | Toàn bộ AI quái và NPC |
| [KSubWorld.c](KSubWorld.c) | `KSubWorld` | 55/55 | 3.083 | Quản lý bản đồ / SubWorld |
| [KRegion.c](KRegion.c) | `KRegion` | 50/50 | 1.898 | Quản lý Region / ô bản đồ / sync |
| [KTaskValues.c](KTaskValues.c) | `KTaskValues` | 18/18 | 847 | Lưu/đọc biến nhiệm vụ Task |
| [KTaskTimerList.c](KTaskTimerList.c) | `KTaskTimerList` | 16/16 | 606 | Timer nhiệm vụ |
| [KPlayer_exp.c](KPlayer_exp.c) | `KPlayer` (Exp/Level/Money) | 10/10 | 661 | `AddExp`, `DirectAddExp`, `LevelUp`, `AddLeadExp`, `Pay`, `Earn`... |
| [KPlayer_trade.c](KPlayer_trade.c) | `KPlayer` (Trade) | 12/12 | 1.342 | Giao dịch giữa người chơi (`TradeDecision`, `c2sTradeReplyStart`, `CancelTrade`...) |
| [KPlayer_shop.c](KPlayer_shop.c) | `KPlayer` (Shop/Stall) | 5/5 | 276 | `BuyItem`, `SellItem`, `ProcessStallProtocol`... |
| [KPlayer_save.c](KPlayer_save.c) | `KPlayer` (Save/Load/Revive) | 17/17 | 2.468 | Lưu/tải nhân vật, skill list, hồi sinh |

## Tổng kết

- **Đã hoàn thành cả 4 đợt:** **24 file `.c`**, **881/881 hàm** (0 lỗi), **53.057 dòng** pseudocode C chuẩn DWARF.
- Các phần đời sau (`KPartnerSetting`, `KFightPartner`, `KTongLogic*`, `KLeague*`, `NW_*`, phần lớn 1.109 hàm Lua chưa dùng) **cố ý không dump** theo phạm vi **SHXT** trong [AGENTS.md](../../../AGENTS.md).
