/*
 * KPlayer (Shop/Stall)
 * Mua ban NPC shop, sua do, gian hang (5 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_5ea9992cf8323368114ba4b82f1a7f87ca24d5a1b79812e7a91987649349289e)
 * Functions: 5/5 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080c0430  (  78 bytes)  KPlayer::ProcessStallProtocol  [ok]
// 0x080c5e70  ( 257 bytes)  KPlayer::SellItem  [ok]
// 0x080c6aa0  ( 383 bytes)  KPlayer::BuyItem  [ok]
// 0x080c7b50  ( 397 bytes)  KPlayer::RepairGoldEquip  [ok]
// 0x080c7ce0  ( 472 bytes)  KPlayer::RepairItem  [ok]

// ============================================================================
// KPlayer::ProcessStallProtocol
// Address : 0x080c0430  |  Size: 78 bytes
// Symbol  : _ZN7KPlayer20ProcessStallProtocolEPh
// ============================================================================
/* DWARF original prototype: void ProcessStallProtocol(KPlayer * this, BYTE * pMsg) */

void __thiscall KPlayer::ProcessStallProtocol(KPlayer *this,BYTE *pMsg)

{
  BOOL BVar1;
  
  BVar1 = CheckGlobalTrade(this);
  if (BVar1 != 0) {
    BVar1 = CheckTrade(this);
    if (BVar1 != 0) {
      KPlayerStall::ProcessStallProtocol(&this->m_cStall,pMsg);
      return;
    }
  }
  return;
}

// ============================================================================
// KPlayer::SellItem
// Address : 0x080c5e70  |  Size: 257 bytes
// Symbol  : _ZN7KPlayer8SellItemEPh
// ============================================================================
/* DWARF original prototype: void SellItem(KPlayer * this, BYTE * pProtocol) */

void __thiscall KPlayer::SellItem(KPlayer *this,BYTE *pProtocol)

{
  int *piVar1;
  UINT UVar2;
  int iVar3;
  uint uVar4;
  int iVar5;
  
                    /* Unresolved local var: PLAYER_SELL_ITEM_COMMAND * pCommand@[???] */
  UVar2 = *(UINT *)(pProtocol + 1);
  (this->m_antiBotMan).m_RandomSeed = UVar2;
  uVar4 = (UVar2 * 0x7385 + 0xf25) % 0xfb;
  (this->m_antiBotMan).m_pABFlagBitTable = ::::g_arAntiBotFlagBit[uVar4];
  iVar5 = *(int *)(pProtocol + 5);
  (this->m_antiBotMan).m_nNotBotFlag =
       1 << (::::g_arAntiBotFlagBit[uVar4][1] & 0x1f) |
       1 << (::::g_arAntiBotFlagBit[uVar4][2] & 0x1f) |
       1 << (::::g_arAntiBotFlagBit[uVar4][0] & 0x1f);
  if (iVar5 == 0) {
    iVar5 = (this->m_antiBotMan).m_nClientKey;
    iVar3 = *(int *)(pProtocol + 9);
    if ((iVar5 != 0) && (iVar3 != iVar5)) {
      piVar1 = &(this->m_antiBotMan).m_nOfflineBot;
      *piVar1 = *piVar1 | 2;
      (this->m_antiBotMan).m_nClientKey_Client = iVar3;
      KAntiBotMan::StartTimer(&this->m_antiBotMan);
    }
  }
  else {
    (this->m_antiBotMan).m_nAntiBotFlag = 0;
    KAntiBotMan::StartTimer(&this->m_antiBotMan);
  }
  iVar5 = KItemList::SearchID(&this->m_ItemList,*(int *)(pProtocol + 1));
  KBuySell::Sell(&::::BuySell,this->m_nPlayerIndex,(this->m_BuyInfo).m_nBuyIdx,iVar5);
  return;
}

// ============================================================================
// KPlayer::BuyItem
// Address : 0x080c6aa0  |  Size: 383 bytes
// Symbol  : _ZN7KPlayer7BuyItemEPh
// ============================================================================
/* DWARF original prototype: void BuyItem(KPlayer * this, BYTE * pProtocol) */

void __thiscall KPlayer::BuyItem(KPlayer *this,BYTE *pProtocol)

{
  int iVar1;
  int iVar2;
  DWORD DVar3;
  int iVar4;
  int iVar5;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: PLAYER_BUY_ITEM_COMMAND * pCommand@[???] */
  if ((this->m_BuyInfo).m_bDynamicShop == 0) {
    KBuySell::Buy(&::::BuySell,this->m_nPlayerIndex,(this->m_BuyInfo).m_nBuyIdx,
                  *(int *)(pProtocol + 4),(uint)pProtocol[3],(uint)pProtocol[2],(uint)pProtocol[1]);
  }
  else {
                    /* Unresolved local var: int nShopIdx@[???]
                       Unresolved local var: int nCurSubworld@[???]
                       Unresolved local var: int nCurMapX@[???]
                       Unresolved local var: int nCurMapY@[???]
                       Unresolved local var: int nNowMapX@[???]
                       Unresolved local var: int nNowMapY@[???] */
    iVar1 = this->m_nIndex;
    if ((::::Npc[iVar1].m_FightMode == 0) && (iVar2 = (this->m_BuyInfo).m_nBuyIdx, -1 < iVar2)) {
      DVar3 = (this->m_BuyInfo).m_SubWorldID;
      iVar4 = (this->m_BuyInfo).m_nMpsX;
      iVar5 = (this->m_BuyInfo).m_nMpsY;
      local_14 = 0;
      local_18 = 0;
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar1].m_SubWorldIndex,::::Npc[iVar1].m_RegionIndex,
                         ::::Npc[iVar1].m_MapX,::::Npc[iVar1].m_MapY,::::Npc[iVar1].m_OffX,
                         ::::Npc[iVar1].m_OffY,&local_14,&local_18);
      if ((local_14 == iVar4) &&
         ((local_18 == iVar5 && (::::Npc[this->m_nIndex].m_SubWorldIndex == DVar3)))) {
        FormatCallNotReturn(this,"\\script\\item\\dynamic_shop\\dynamic_shop_gs.lua",
                            "DynamicShop:Buy","dd",iVar2 + 1,*(undefined4 *)(pProtocol + 4));
      }
    }
  }
  return;
}

// ============================================================================
// KPlayer::RepairGoldEquip
// Address : 0x080c7b50  |  Size: 397 bytes
// Symbol  : _ZN7KPlayer15RepairGoldEquipEm
// ============================================================================
/* DWARF original prototype: BOOL RepairGoldEquip(KPlayer * this, DWORD dwItemID) */

BOOL __thiscall KPlayer::RepairGoldEquip(KPlayer *this,DWORD dwItemID)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  BOOL BVar8;
  int iVar9;
  KItem *pKVar10;
  int iVar11;
  DWORD dwScriptId;
  undefined1 local_1d;
  DWORD local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nQuality@[???]
                       Unresolved local var: BOOL bOk@[???] */
  if ((-1 < (this->m_BuyInfo).m_nBuyIdx) &&
     (iVar7 = KItemList::SearchID(&this->m_ItemList,dwItemID), 0 < iVar7)) {
    BVar8 = KItem::CanBeRepaired(::::Item + iVar7);
    if (BVar8 != 0) {
      iVar1 = ::::Item[iVar7].m_CommonAttrib.nItemQuality;
      if ((iVar1 == 1) || (iVar1 == 4)) {
        iVar9 = KItem::GetPrice(::::Item + iVar7);
        pKVar10 = ::::Item + iVar7;
        iVar1 = pKVar10->m_nCurrentDur;
        iVar2 = pKVar10->m_nMaxDurability;
        iVar11 = KItem::GetOrgMaxDurability(pKVar10);
        pKVar10 = ::::Item + iVar7;
        iVar3 = (pKVar10->m_CommonAttrib).nParticularType;
        iVar4 = (pKVar10->m_CommonAttrib).nDetailType;
        iVar5 = (pKVar10->m_CommonAttrib).nItemQuality;
        iVar6 = (pKVar10->m_CommonAttrib).nItemGenre;
        dwScriptId = g_FileName2Id("\\script\\item\\repairitem.lua");
        BVar8 = ExecuteScript(this,dwScriptId,"repair_goldequip",1,"ddddddddd",iVar7,iVar6,iVar5,
                              iVar4,iVar3,iVar11,iVar2,iVar1,iVar9);
        if ((BVar8 == 0) || (this->m_nNetConnectIdx < 0)) {
          return 1;
        }
        local_1d = 0x9b;
        local_1c = dwItemID;
        local_18 = ::::Item[iVar7].m_nMaxDurability;
        local_14 = ::::Item[iVar7].m_nCurrentDur;
        SendData(this,&local_1d,0xd);
        return 1;
      }
    }
  }
                    /* Unresolved local var: ITEM_DURABILITY_CHANGE IDC@[???] */
  return 0;
}

// ============================================================================
// KPlayer::RepairItem
// Address : 0x080c7ce0  |  Size: 472 bytes
// Symbol  : _ZN7KPlayer10RepairItemEm
// ============================================================================
/* DWARF original prototype: void RepairItem(KPlayer * this, DWORD dwItemID) */

void __thiscall KPlayer::RepairItem(KPlayer *this,DWORD dwItemID)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  BOOL BVar7;
  int iVar8;
  KItem *pKVar9;
  int iVar10;
  DWORD dwScriptId;
  int iVar11;
  undefined1 local_1d;
  DWORD local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: BOOL bOk@[???] */
  if ((-1 < (this->m_BuyInfo).m_nBuyIdx) &&
     (iVar6 = KItemList::SearchID(&this->m_ItemList,dwItemID), 0 < iVar6)) {
    BVar7 = KItem::CanBeRepaired(::::Item + iVar6);
    if (BVar7 != 0) {
      iVar8 = KItem::GetPrice(::::Item + iVar6);
      pKVar9 = ::::Item + iVar6;
      iVar11 = pKVar9->m_nCurrentDur;
      iVar1 = pKVar9->m_nMaxDurability;
      iVar10 = KItem::GetOrgMaxDurability(pKVar9);
      pKVar9 = ::::Item + iVar6;
      iVar2 = (pKVar9->m_CommonAttrib).nItemQuality;
      iVar3 = (pKVar9->m_CommonAttrib).nParticularType;
      iVar4 = (pKVar9->m_CommonAttrib).nDetailType;
      iVar5 = (pKVar9->m_CommonAttrib).nItemGenre;
      dwScriptId = g_FileName2Id("\\script\\item\\repairitem.lua");
      BVar7 = ExecuteScript(this,dwScriptId,"repair_equip",1,"ddddddddd",iVar6,iVar5,iVar2,iVar4,
                            iVar3,iVar10,iVar1,iVar11,iVar8);
      if ((BVar7 == 0) || (this->m_nScriptResult == -1)) {
                    /* Unresolved local var: int nCost@[???] */
        iVar11 = KItem::GetRepairPrice(::::Item + iVar6);
        if (iVar11 == 0) {
          return;
        }
        BVar7 = Pay(this,iVar11);
        if (BVar7 == 0) {
          return;
        }
        iVar11 = ::::Item[iVar6].m_nMaxDurability;
        if (0xffff < iVar11) {
          iVar11 = 0xffff;
        }
        ::::Item[iVar6].m_nCurrentDur = iVar11;
      }
      if (-1 < this->m_nNetConnectIdx) {
                    /* Unresolved local var: ITEM_DURABILITY_CHANGE IDC@[???] */
        local_1d = 0x9b;
        local_1c = dwItemID;
        local_18 = ::::Item[iVar6].m_nMaxDurability;
        local_14 = ::::Item[iVar6].m_nCurrentDur;
        SendData(this,&local_1d,0xd);
      }
    }
  }
  return;
}
