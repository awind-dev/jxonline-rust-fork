/*
 * KItemList
 * Tui do, trang bi, kich dong ngu hanh, Abrade, backup trade (toan bo 141 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_cea2b4bb66c982af6b643afcca0b19878dfcf84ef613a66887292fcd1e568b00)
 * Functions: 141/141 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x08075210  (  35 bytes)  KItemList::GetWeaponType  [ok]
// 0x08075340  (  36 bytes)  KItemList::FindFree  [ok]
// 0x08075370  (  82 bytes)  KItemList::FindSame  [ok]
// 0x080753d0  ( 298 bytes)  KItemList::LoadMaterial  [ok]
// 0x08075500  ( 325 bytes)  KItemList::UnloadMaterial  [ok]
// 0x08075650  ( 129 bytes)  KItemList::GetEquipPlace  [ok]
// 0x080756e0  ( 170 bytes)  KItemList::Fit  [ok]
// 0x08075790  (  43 bytes)  KItemList::Fit  [ok]
// 0x080757c0  ( 127 bytes)  KItemList::SearchID  [ok]
// 0x08075840  (  14 bytes)  KItemList::GetEquipmentMoney  [ok]
// 0x08075850  (  33 bytes)  KItemList::SetRoomMoney  [ok]
// 0x08075880  ( 284 bytes)  KItemList::CheckCanPlaceInEquipment  [ok]
// 0x080759a0  ( 315 bytes)  KItemList::GetItemCount_SameGDPL  [ok]
// 0x08075ae0  (  62 bytes)  KItemList::GetItemCount_SameGDP  [ok]
// 0x08075b20  (  55 bytes)  KItemList::GetItemCount_SameGD  [ok]
// 0x08075b60  (  48 bytes)  KItemList::GetItemCount_SameG  [ok]
// 0x08075b90  (  71 bytes)  KItemList::GetEquipmentCoin  [ok]
// 0x08075be0  (  10 bytes)  KItemList::_CheckImmediaSkill  [ok]
// 0x08075bf0  (   7 bytes)  KItemList::_SetHandIconRef  [ok]
// 0x08075cb0  ( 140 bytes)  KItemList::_CheckIsImmediaItemSkill  [ok]
// 0x08075d40  ( 140 bytes)  KItemList::SyncBoxParam  [ok]
// 0x08075dd0  (  77 bytes)  KItemList::SendMoneySync  [ok]
// 0x08075e20  (  28 bytes)  KItemList::TradeMoveMoney  [ok]
// 0x08075e40  ( 137 bytes)  KItemList::_CheckImmediaSameGDPItem  [ok]
// 0x08075ed0  ( 124 bytes)  KItemList::_CheckImmediaExchange  [ok]
// 0x08075f50  ( 376 bytes)  KItemList::SetImmediaObj  [ok]
// 0x080760d0  ( 182 bytes)  KItemList::_OnImmediaItemRemove  [ok]
// 0x08076190  ( 512 bytes)  KItemList::AutoMoveMedicine  [ok]
// 0x08076390  ( 178 bytes)  KItemList::SyncItemBindState  [ok]
// 0x08076450  ( 392 bytes)  KItemList::WriteLog  [ok]
// 0x080765e0  ( 110 bytes)  KItemList::GMLock  [ok]
// 0x08076650  ( 120 bytes)  KItemList::GMCanclePassword  [ok]
// 0x080766d0  ( 107 bytes)  KItemList::GMSetPassword  [ok]
// 0x08076740  ( 198 bytes)  KItemList::SearchPosition  [ok]
// 0x08076810  ( 288 bytes)  KItemList::FindItemToStack  [ok]
// 0x08076930  ( 490 bytes)  KItemList::TradeCheckCanPlace  [ok]
// 0x08076b20  (  20 bytes)  KItemList::FindSameParticularInEquipment  [ok]
// 0x08076b40  ( 751 bytes)  KItemList::BackupTrade  [ok]
// 0x08076e30  (  35 bytes)  KItemList::ClearRoom  [ok]
// 0x08076e60  (  56 bytes)  KItemList::StartTrade  [ok]
// 0x08076ea0  (  95 bytes)  KItemList::CostMoney  [ok]
// 0x08076f00  (  80 bytes)  KItemList::AddMoney  [ok]
// 0x08076f50  ( 230 bytes)  KItemList::ExchangeMoney  [ok]
// 0x08077040  ( 133 bytes)  KItemList::EquipSuitExtSkill  [ok]
// 0x080770d0  ( 337 bytes)  KItemList::CheckGoldEquipSuite  [ok]
// 0x08077230  ( 170 bytes)  KItemList::ActivateExtMagicAttrib  [ok]
// 0x080772e0  ( 113 bytes)  KItemList::NotifyExtSuiteChange  [ok]
// 0x08077360  ( 111 bytes)  KItemList::EquipPlatinaSkill  [ok]
// 0x080773d0  (  34 bytes)  KItemList::UnEquipSuitExtSkill  [ok]
// 0x08077400  (   9 bytes)  KItemList::UnequipPlatinaSkill  [ok]
// 0x08077410  ( 236 bytes)  KItemList::GetFeatureType  [ok]
// 0x08077500  ( 202 bytes)  KItemList::EquipResForNPC  [ok]
// 0x080775d0  ( 510 bytes)  KItemList::EnoughAttrib  [ok]
// 0x080777d0  ( 231 bytes)  KItemList::CanEquip  [ok]
// 0x080778c0  (  43 bytes)  KItemList::CanEquip  [ok]
// 0x080778f0  ( 669 bytes)  KItemList::Init  [ok]
// 0x08077b90  ( 236 bytes)  KItemList::GetItemIndexFromPlace  [ok]
// 0x08077c80  ( 153 bytes)  KItemList::GetItemFromPlace  [ok]
// 0x08077d20  (  72 bytes)  KItemList::GetFeatureType  [ok]
// 0x08077d70  ( 287 bytes)  KItemList::GetWeaponDamage  [ok]
// 0x08077e90  (  35 bytes)  KItemList::GetWeaponParticular  [ok]
// 0x08077ec0  (  87 bytes)  KItemList::IsMyItem  [ok]
// 0x08077f20  ( 175 bytes)  KItemList::GetTaskItemLifeTime  [ok]
// 0x08077fd0  ( 139 bytes)  KItemList::GetTaskItemNumEx  [ok]
// 0x08078060  ( 127 bytes)  KItemList::IsItemExist  [ok]
// 0x080780e0  ( 114 bytes)  KItemList::GetTaskItemNum  [ok]
// 0x08078160  ( 106 bytes)  KItemList::IsTaskItemExist  [ok]
// 0x080781d0  (  65 bytes)  KItemList::GetNextItem  [ok]
// 0x08078220  (  52 bytes)  KItemList::GetFirstItem  [ok]
// 0x08078260  ( 112 bytes)  KItemList::FindNext  [ok]
// 0x080782d0  (  32 bytes)  KItemList::GetEquipMantleLevel  [ok]
// 0x080782f0  ( 246 bytes)  KItemList::GetNextItemIndexInRoom_SameGDPL  [ok]
// 0x080783f0  ( 364 bytes)  KItemList::GetTradeRoomItemInfo  [ok]
// 0x08078560  ( 141 bytes)  KItemList::CheckEquipHoldStatus  [ok]
// 0x080785f0  (  20 bytes)  KItemList::GetMoneyAmount  [ok]
// 0x08078610  ( 168 bytes)  KItemList::DecMoney  [ok]
// 0x080786c0  ( 283 bytes)  KItemList::SyncItem  [ok]
// 0x080787e0  (  49 bytes)  KItemList::SetMoney  [ok]
// 0x08078820  ( 154 bytes)  KItemList::FindScriptItemParam2  [ok]
// 0x080788c0  ( 172 bytes)  KItemList::FindScriptItem  [ok]
// 0x08078970  ( 178 bytes)  KItemList::PlayerSetPassword  [ok]
// 0x08078a30  ( 105 bytes)  KItemList::PlayerLock  [ok]
// 0x08078aa0  ( 437 bytes)  KItemList::GetItemCount_SameGDPLSQ  [ok]
// 0x08078c60  ( 236 bytes)  KItemList::GetExtActiveCount  [ok]
// 0x08078d50  ( 351 bytes)  KItemList::CheckExtEquipSuite  [ok]
// 0x08078eb0  (  98 bytes)  KItemList::CompareItems  [ok]
// 0x08078f20  ( 259 bytes)  KItemList::GetEquipEnhance  [ok]
// 0x08079030  (  56 bytes)  KItemList::GetActiveAttribNum  [ok]
// 0x08079070  ( 208 bytes)  KItemList::ActiveAllEquipHiddenAttrib  [ok]
// 0x08079140  ( 164 bytes)  KItemList::EquipMagicForSuite  [ok]
// 0x080791f0  ( 268 bytes)  KItemList::InfectionNextEquip  [ok]
// 0x08079300  ( 202 bytes)  KItemList::SetItemMask  [ok]
// 0x080793d0  ( 262 bytes)  KItemList::UnEquipMagicForSuite  [ok]
// 0x080794e0  ( 909 bytes)  KItemList::ActivateEquip  [ok]
// 0x08079870  ( 112 bytes)  KItemList::ConfirmActivation  [ok]
// 0x080798e0  ( 248 bytes)  KItemList::Equip  [ok]
// 0x080799e0  ( 532 bytes)  KItemList::CanUnEquip  [ok]
// 0x08079c00  ( 397 bytes)  KItemList::KItemList  [ok]
// 0x08079d90  ( 178 bytes)  KItemList::~KItemList  [ok]
// 0x08079e50  ( 141 bytes)  KItemList::GMUnlock  [ok]
// 0x08079ee0  ( 462 bytes)  KItemList::CheckRoomItems  [ok]
// 0x0807a0b0  ( 132 bytes)  KItemList::GetRoomItems  [ok]
// 0x0807a140  ( 488 bytes)  KItemList::RecoverTrade  [ok]
// 0x0807a330  ( 178 bytes)  KItemList::~KItemList  [ok]
// 0x0807a3f0  ( 397 bytes)  KItemList::KItemList  [ok]
// 0x0807a580  ( 497 bytes)  KItemList::CheckPassWord  [ok]
// 0x0807a780  ( 148 bytes)  KItemList::PlayerUnlock  [ok]
// 0x0807a820  ( 209 bytes)  KItemList::PlayerChangePassword  [ok]
// 0x0807a900  ( 224 bytes)  KItemList::PlayerCanclePassword  [ok]
// 0x0807a9e0  (1132 bytes)  KItemList::DeactivateEquip  [ok]
// 0x0807ae50  (  99 bytes)  KItemList::ConfirmDeactivation  [ok]
// 0x0807aec0  ( 149 bytes)  KItemList::Unequip  [ok]
// 0x0807af60  (1194 bytes)  KItemList::Remove  [ok]
// 0x0807b410  ( 262 bytes)  KItemList::SetItemCount  [ok]
// 0x0807b520  ( 530 bytes)  KItemList::ConsumeItem  [ok]
// 0x0807b740  ( 102 bytes)  KItemList::PayCoin  [ok]
// 0x0807b7b0  ( 646 bytes)  KItemList::ConsumeItem_SameGDPLSQ  [ok]
// 0x0807ba40  ( 623 bytes)  KItemList::StackItem  [ok]
// 0x0807bcb0  ( 325 bytes)  KItemList::AutoStackInRoom  [ok]
// 0x0807be00  ( 218 bytes)  KItemList::RemoveTaskItemEx  [ok]
// 0x0807bee0  ( 234 bytes)  KItemList::RemoveItem  [ok]
// 0x0807bfd0  ( 202 bytes)  KItemList::RemoveTaskItem  [ok]
// 0x0807c0a0  ( 225 bytes)  KItemList::RemoveAll  [ok]
// 0x0807c190  (1688 bytes)  KItemList::EatMecidine  [ok]
// 0x0807c830  ( 389 bytes)  KItemList::EatMecidine  [ok]
// 0x0807c9c0  (1838 bytes)  KItemList::Add  [ok]
// 0x0807d0f0  ( 158 bytes)  KItemList::Mantle  [ok]
// 0x0807d190  ( 469 bytes)  KItemList::Add_AutoStack  [ok]
// 0x0807d370  ( 929 bytes)  KItemList::DivideItem  [ok]
// 0x0807d720  ( 258 bytes)  KItemList::ReActivateExtEquip  [ok]
// 0x0807d830  (1014 bytes)  KItemList::Abrade  [ok]
// 0x0807dc30  ( 968 bytes)  KItemList::AbradePercentInAllEquip  [ok]
// 0x0807e000  ( 175 bytes)  KItemList::ConfirmDeactivation  [ok]
// 0x0807e0b0  ( 198 bytes)  KItemList::UnequipRemove  [ok]
// 0x0807e180  (4630 bytes)  KItemList::ExchangeItemHand  [ok]
// 0x0807f3a0  (  25 bytes)  KItemList::ExchangeItem  [ok]
// 0x0807f3c0  ( 426 bytes)  KItemList::AutoEquip  [ok]
// 0x0807f570  (1780 bytes)  KItemList::AutoLoseItemFromEquipmentRoom  [ok]
// 0x0807fc70  (1592 bytes)  KItemList::AutoLoseEquip  [ok]
// 0x080802b0  (1790 bytes)  KItemList::ConstantLoseItemFromEquipmentRoom  [ok]
// 0x080809b0  (3876 bytes)  KItemList::ThrowAwayAllMedicine  [ok]

// ============================================================================
// KItemList::GetWeaponType
// Address : 0x08075210  |  Size: 35 bytes
// Symbol  : _ZN9KItemList13GetWeaponTypeEv
// ============================================================================
/* DWARF original prototype: int GetWeaponType(KItemList * this) */

int __thiscall KItemList::GetWeaponType(KItemList *this)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int nItemIndex@[???] */
  iVar1 = this->m_EquipItem[3].nItemIndex;
  iVar2 = -1;
  if (0 < iVar1) {
    iVar2 = ::::Item[iVar1].m_CommonAttrib.nDetailType;
  }
  return iVar2;
}

// ============================================================================
// KItemList::FindFree
// Address : 0x08075340  |  Size: 36 bytes
// Symbol  : _ZN9KItemList8FindFreeEv
// ============================================================================
/* DWARF original prototype: int FindFree(KItemList * this) */

int __thiscall KItemList::FindFree(KItemList *this)

{
  KLinkNode *pKVar1;
  
  if (((this->m_FreeIdx).m_nSize < 1) ||
     (pKVar1 = (this->m_FreeIdx).pNode, pKVar1 == (KLinkNode *)0x0)) {
    return 0;
  }
  return pKVar1->nNext;
}

// ============================================================================
// KItemList::FindSame
// Address : 0x08075370  |  Size: 82 bytes
// Symbol  : _ZN9KItemList8FindSameEi
// ============================================================================
/* DWARF original prototype: int FindSame(KItemList * this, int nGameIdx) */

int __thiscall KItemList::FindSame(KItemList *this,int nGameIdx)

{
  KLinkNode *pKVar1;
  int iVar2;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg2(EDX)] */
  iVar2 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar2) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) break;
    iVar2 = pKVar1[iVar2].nNext;
    if ((iVar2 == 0) || (this->m_Items[iVar2].nIdx == nGameIdx)) {
      return iVar2;
    }
    if (iVar2 < 0) {
      return 0;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::LoadMaterial
// Address : 0x080753d0  |  Size: 298 bytes
// Symbol  : _ZN9KItemList12LoadMaterialEiii
// ============================================================================
/* DWARF original prototype: BOOL LoadMaterial(KItemList * this, int nIdx, int OperatePos, int
   nPlace) */

BOOL __thiscall KItemList::LoadMaterial(KItemList *this,int nIdx,int OperatePos,int nPlace)

{
  bool bVar1;
  int iVar2;
  BOOL BVar3;
  
                    /* Unresolved local var: int nNpcIdx@[???]
                       Unresolved local var: int nItemListIdx@[???] */
  if ((((this->m_PlayerIdx < 1) || (nIdx < 1)) || (::::Player[this->m_PlayerIdx].m_nIndex < 1)) ||
     ((nPlace < 0 || (iVar2 = FindSame(this,nIdx), iVar2 == 0)))) {
LAB_08075460:
    BVar3 = 0;
  }
  else {
    if ((OperatePos == 0xd) || ((OperatePos == 0xf || (OperatePos == 0xe)))) {
      bVar1 = false;
      if (2 < nPlace) goto LAB_08075442;
      this->m_OreItem[nPlace] = nIdx;
    }
    else {
      bVar1 = nPlace < 3;
      if (OperatePos == 0x10) {
        if (bVar1) {
          this->m_DistillItem[nPlace] = nIdx;
          goto LAB_08075482;
        }
LAB_08075456:
        if ((OperatePos != 0x15) || (7 < nPlace)) goto LAB_08075460;
        this->m_AtlasItem[nPlace] = nIdx;
      }
      else {
LAB_08075442:
        if ((OperatePos == 0x12) && (nPlace < 2)) {
          this->m_ForgeItem[nPlace] = nIdx;
        }
        else {
          if ((!bVar1) || (OperatePos != 0x13)) goto LAB_08075456;
          this->m_EnchaseItem[nPlace] = nIdx;
        }
      }
    }
LAB_08075482:
    this->m_Items[iVar2].nPlace = OperatePos;
    this->m_Items[iVar2].nY = 0;
    this->m_Items[iVar2].nX = nPlace;
    this->m_Items[iVar2].nItemPrice = -1;
    BVar3 = 1;
  }
  return BVar3;
}

// ============================================================================
// KItemList::UnloadMaterial
// Address : 0x08075500  |  Size: 325 bytes
// Symbol  : _ZN9KItemList14UnloadMaterialEiii
// ============================================================================
/* DWARF original prototype: BOOL UnloadMaterial(KItemList * this, int nIdx, int OperatePos, int
   nPlace) */

BOOL __thiscall KItemList::UnloadMaterial(KItemList *this,int nIdx,int OperatePos,int nPlace)

{
  bool bVar1;
  
                    /* Unresolved local var: int nNpcIdx@[???] */
  if (this->m_PlayerIdx < 1) {
    return 0;
  }
  if (nIdx < 1) {
    return 0;
  }
  if (::::Player[this->m_PlayerIdx].m_nIndex < 1) {
    return 0;
  }
  if (nPlace < 0) {
    return 0;
  }
  if (((OperatePos == 0xd) || (OperatePos == 0xf)) || (OperatePos == 0xe)) {
    bVar1 = false;
    if (nPlace < 3) {
      if (this->m_OreItem[nPlace] == nIdx) {
        this->m_OreItem[nPlace] = 0;
        return 1;
      }
      return 0;
    }
  }
  else {
    bVar1 = nPlace < 3;
    if (OperatePos == 0x10) {
      if (bVar1) {
        if (this->m_DistillItem[nPlace] == nIdx) {
          this->m_DistillItem[nPlace] = 0;
          return 1;
        }
        return 0;
      }
      goto LAB_0807556f;
    }
  }
  if ((OperatePos == 0x12) && (nPlace < 2)) {
    if (this->m_ForgeItem[nPlace] == nIdx) {
      this->m_ForgeItem[nPlace] = 0;
      return 1;
    }
    return 0;
  }
  if ((bVar1) && (OperatePos == 0x13)) {
    if (this->m_EnchaseItem[nPlace] == nIdx) {
      this->m_EnchaseItem[nPlace] = 0;
      return 1;
    }
    return 0;
  }
LAB_0807556f:
  if (((OperatePos == 0x15) && (nPlace < 8)) && (this->m_AtlasItem[nPlace] == nIdx)) {
    this->m_AtlasItem[nPlace] = 0;
    return 1;
  }
  return 0;
}

// ============================================================================
// KItemList::GetEquipPlace
// Address : 0x08075650  |  Size: 129 bytes
// Symbol  : _ZN9KItemList13GetEquipPlaceEi
// ============================================================================
int KItemList::GetEquipPlace(int nType)

{
  int iVar1;
  
                    /* Unresolved local var: int nRet@[???] */
  iVar1 = -1;
  switch(nType) {
  case 0:
  case 1:
    return 3;
  case 2:
    return 1;
  case 3:
    return 7;
  case 4:
    return 6;
  case 5:
    return 4;
  case 6:
    return 2;
  case 7:
    return 0;
  case 8:
    return 5;
  case 9:
    return 9;
  case 10:
    return 10;
  case 0xb:
    return 0xb;
  case 0xc:
    return 0xc;
  case 0xd:
    iVar1 = 0xd;
    break;
  case 0xe:
    return 0xe;
  }
  return iVar1;
}

// ============================================================================
// KItemList::Fit
// Address : 0x080756e0  |  Size: 170 bytes
// Symbol  : _ZN9KItemList3FitEP5KItemi
// ============================================================================
/* DWARF original prototype: BOOL Fit(KItemList * this, KItem * pItem, int nPlace) */

BOOL __thiscall KItemList::Fit(KItemList *this,KItem *pItem,int nPlace)

{
  uint uVar1;
  
                    /* Unresolved local var: BOOL bRet@[???] */
  uVar1 = 0;
  switch((pItem->m_CommonAttrib).nDetailType) {
  case 0:
  case 1:
    return (uint)(nPlace == 3);
  case 2:
    return (uint)(nPlace == 1);
  case 3:
    return (uint)(nPlace - 7U < 2);
  case 4:
    return (uint)(nPlace == 6);
  case 5:
    return (uint)(nPlace == 4);
  case 6:
    return (uint)(nPlace == 2);
  case 7:
    return (uint)(nPlace == 0);
  case 8:
    return (uint)(nPlace == 5);
  case 9:
    return (uint)(nPlace == 9);
  case 10:
    return (uint)(nPlace == 10);
  case 0xb:
    return (uint)(nPlace == 0xb);
  case 0xc:
    return (uint)(nPlace == 0xc);
  case 0xd:
    return (uint)(nPlace == 0xd);
  case 0xe:
    uVar1 = (uint)(nPlace == 0xe);
  }
  return uVar1;
}

// ============================================================================
// KItemList::Fit
// Address : 0x08075790  |  Size: 43 bytes
// Symbol  : _ZN9KItemList3FitEii
// ============================================================================
/* DWARF original prototype: BOOL Fit(KItemList * this, int nIdx, int nPlace) */

BOOL __thiscall KItemList::Fit(KItemList *this,int nIdx,int nPlace)

{
  BOOL BVar1;
  
  if ((nIdx < 1) || (::::g_GlobalSetting.m_nMaxItemCount <= nIdx)) {
    return 0;
  }
  BVar1 = Fit(this,::::Item + nIdx,nPlace);
  return BVar1;
}

// ============================================================================
// KItemList::SearchID
// Address : 0x080757c0  |  Size: 127 bytes
// Symbol  : _ZN9KItemList8SearchIDEi
// ============================================================================
/* DWARF original prototype: int SearchID(KItemList * this, int nID) */

int __thiscall KItemList::SearchID(KItemList *this,int nID)

{
  KLinkNode *pKVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg1(ECX)] */
  if (0 < this->m_PlayerIdx) {
    iVar3 = 0;
    do {
      if ((this->m_UseIdx).m_nSize <= iVar3) {
        return 0;
      }
      pKVar1 = (this->m_UseIdx).pNode;
      if (pKVar1 == (KLinkNode *)0x0) {
        return 0;
      }
      iVar3 = pKVar1[iVar3].nNext;
      if (iVar3 == 0) {
        return 0;
      }
      iVar2 = this->m_Items[iVar3].nIdx;
      if (::::Item[iVar2].m_dwID == nID) {
        return iVar2;
      }
    } while (-1 < iVar3);
  }
  return 0;
}

// ============================================================================
// KItemList::GetEquipmentMoney
// Address : 0x08075840  |  Size: 14 bytes
// Symbol  : _ZN9KItemList17GetEquipmentMoneyEv
// ============================================================================
/* DWARF original prototype: int GetEquipmentMoney(KItemList * this) */

int __thiscall KItemList::GetEquipmentMoney(KItemList *this)

{
  return this->m_Room[0].m_nMoney;
}

// ============================================================================
// KItemList::SetRoomMoney
// Address : 0x08075850  |  Size: 33 bytes
// Symbol  : _ZN9KItemList12SetRoomMoneyEii
// ============================================================================
/* DWARF original prototype: void SetRoomMoney(KItemList * this, int nRoom, int nMoney) */

void __thiscall KItemList::SetRoomMoney(KItemList *this,int nRoom,int nMoney)

{
  if (((uint)nRoom < 0xf) && (-1 < nMoney)) {
    this->m_Room[nRoom].m_nMoney = nMoney;
  }
  return;
}

// ============================================================================
// KItemList::CheckCanPlaceInEquipment
// Address : 0x08075880  |  Size: 284 bytes
// Symbol  : _ZN9KItemList24CheckCanPlaceInEquipmentEiiPiS0_
// ============================================================================
/* DWARF original prototype: BOOL CheckCanPlaceInEquipment(KItemList * this, int nWidth, int
   nHeight, int * pnX, int * pnY) */

BOOL __thiscall
KItemList::CheckCanPlaceInEquipment(KItemList *this,int nWidth,int nHeight,int *pnX,int *pnY)

{
  int *piVar1;
  int iVar2;
  int *piVar3;
  int *piVar4;
  int iVar5;
  int iVar6;
  int j;
  LPINT pnTempRoom;
  int i;
  
                    /* Unresolved local var: int a@[???]
                       Unresolved local var: int b@[???]
                       Unresolved local var: int nNext@[???] */
  if ((((0 < nWidth) && (0 < nHeight)) && (pnX != (int *)0x0)) && (pnY != (int *)0x0)) {
    piVar3 = this->m_Room[0].m_pArray;
    if (0 < 0xb - nHeight) {
      i = 0;
      do {
        if (0 < 7 - nWidth) {
          if (nHeight < 1) {
            j = 0;
LAB_08075949:
            *pnX = j;
            *pnY = i;
            return 1;
          }
          iVar6 = 0;
          j = 0;
LAB_08075905:
          while (nWidth < 1) {
LAB_08075941:
            iVar6 = iVar6 + 1;
            if (nHeight <= iVar6) goto LAB_08075949;
          }
          iVar2 = j + (iVar6 + i) * 6;
          piVar4 = piVar3 + iVar2;
          iVar5 = 0;
          iVar2 = piVar3[iVar2];
          while (iVar2 == 0) {
            iVar5 = iVar5 + 1;
            if (iVar5 == nWidth) goto LAB_08075941;
            piVar1 = piVar4 + 1;
            piVar4 = piVar4 + 1;
            iVar2 = *piVar1;
          }
          j = j + 1;
          if (j < 7 - nWidth) {
            iVar6 = 0;
            goto LAB_08075905;
          }
        }
        i = i + 1;
      } while (i != 0xb - nHeight);
    }
  }
  return 0;
}

// ============================================================================
// KItemList::GetItemCount_SameGDPL
// Address : 0x080759a0  |  Size: 315 bytes
// Symbol  : _ZN9KItemList21GetItemCount_SameGDPLEiiii13ITEM_POSITIONi
// ============================================================================
/* DWARF original prototype: int GetItemCount_SameGDPL(KItemList * this, int nGenre, int
   nDetailType, int nParticular, int nLevel, ITEM_POSITION pos, BOOL bCountStack) */

int __thiscall
KItemList::GetItemCount_SameGDPL
          (KItemList *this,int nGenre,int nDetailType,int nParticular,int nLevel,ITEM_POSITION pos,
          BOOL bCountStack)

{
  KLinkNode *pKVar1;
  KItem *pKVar2;
  int iVar3;
  int iVar4;
  int nCount;
  int nCount_1;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg2(EDX)] */
                    /* Unresolved local var: int nGameIdx@[???] */
  iVar4 = 0;
  nCount = 0;
  do {
    if ((this->m_UseIdx).m_nSize <= iVar4) {
      return nCount;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return nCount;
    }
    iVar4 = pKVar1[iVar4].nNext;
    if (iVar4 == 0) {
      return nCount;
    }
    iVar3 = this->m_Items[iVar4].nIdx;
    if ((((nLevel < 0) || (nLevel == ::::Item[iVar3].m_CommonAttrib.nLevel)) &&
        ((nParticular < 0 || (nParticular == ::::Item[iVar3].m_CommonAttrib.nParticularType)))) &&
       ((((nDetailType < 0 || (nDetailType == ::::Item[iVar3].m_CommonAttrib.nDetailType)) &&
         (pKVar2 = ::::Item + iVar3, (pKVar2->m_CommonAttrib).nItemGenre == nGenre)) &&
        (((int)pos < 0 || (pos == this->m_Items[iVar4].nPlace)))))) {
      if ((bCountStack == 0) || ((pKVar2->m_CommonAttrib).bStack == 0)) {
        nCount = nCount + 1;
      }
      else {
        nCount_1 = pKVar2->m_nCurrentDur;
        if (nCount_1 < 1) {
LAB_08075a97:
          nCount_1 = 1;
        }
        else {
          iVar3 = pKVar2->m_nMaxDurability;
          if (iVar3 < 1) {
            iVar3 = 1;
          }
          if (iVar3 < nCount_1) goto LAB_08075a97;
        }
        nCount = nCount + nCount_1;
      }
    }
    if (iVar4 < 0) {
      return nCount;
    }
  } while( true );
}

// ============================================================================
// KItemList::GetItemCount_SameGDP
// Address : 0x08075ae0  |  Size: 62 bytes
// Symbol  : _ZN9KItemList20GetItemCount_SameGDPEiii13ITEM_POSITIONi
// ============================================================================
/* DWARF original prototype: int GetItemCount_SameGDP(KItemList * this, int nGenre, int nDetailType,
   int nParticular, ITEM_POSITION pos, BOOL bCountStack) */

int __thiscall
KItemList::GetItemCount_SameGDP
          (KItemList *this,int nGenre,int nDetailType,int nParticular,ITEM_POSITION pos,
          BOOL bCountStack)

{
  int iVar1;
  
  iVar1 = GetItemCount_SameGDPL(this,nGenre,nDetailType,nParticular,-1,pos,bCountStack);
  return iVar1;
}

// ============================================================================
// KItemList::GetItemCount_SameGD
// Address : 0x08075b20  |  Size: 55 bytes
// Symbol  : _ZN9KItemList19GetItemCount_SameGDEii13ITEM_POSITIONi
// ============================================================================
/* DWARF original prototype: int GetItemCount_SameGD(KItemList * this, int nGenre, int nDetailType,
   ITEM_POSITION pos, BOOL bCountStack) */

int __thiscall
KItemList::GetItemCount_SameGD
          (KItemList *this,int nGenre,int nDetailType,ITEM_POSITION pos,BOOL bCountStack)

{
  int iVar1;
  
  iVar1 = GetItemCount_SameGDP(this,nGenre,nDetailType,-1,pos,bCountStack);
  return iVar1;
}

// ============================================================================
// KItemList::GetItemCount_SameG
// Address : 0x08075b60  |  Size: 48 bytes
// Symbol  : _ZN9KItemList18GetItemCount_SameGEi13ITEM_POSITIONi
// ============================================================================
/* DWARF original prototype: int GetItemCount_SameG(KItemList * this, int nGenre, ITEM_POSITION pos,
   BOOL bCountStack) */

int __thiscall
KItemList::GetItemCount_SameG(KItemList *this,int nGenre,ITEM_POSITION pos,BOOL bCountStack)

{
  int iVar1;
  
  iVar1 = GetItemCount_SameGD(this,nGenre,-1,pos,bCountStack);
  return iVar1;
}

// ============================================================================
// KItemList::GetEquipmentCoin
// Address : 0x08075b90  |  Size: 71 bytes
// Symbol  : _ZN9KItemList16GetEquipmentCoinEv
// ============================================================================
/* DWARF original prototype: int GetEquipmentCoin(KItemList * this) */

int __thiscall KItemList::GetEquipmentCoin(KItemList *this)

{
  int iVar1;
  
  iVar1 = GetItemCount_SameGDPL
                    (this,::::g_GlobalSetting.nCoinParam[0],::::g_GlobalSetting.nCoinParam[1],
                     ::::g_GlobalSetting.nCoinParam[2],::::g_GlobalSetting.nCoinParam[3],
                     pos_equiproom,1);
  return iVar1;
}

// ============================================================================
// KItemList::_CheckImmediaSkill
// Address : 0x08075be0  |  Size: 10 bytes
// Symbol  : _ZN9KItemList18_CheckImmediaSkillEii
// ============================================================================
/* DWARF original prototype: BOOL _CheckImmediaSkill(KItemList * this, int nSkillId, BOOL bNotify)
    */

BOOL __thiscall KItemList::_CheckImmediaSkill(KItemList *this,int nSkillId,BOOL bNotify)

{
  return 1;
}

// ============================================================================
// KItemList::_SetHandIconRef
// Address : 0x08075bf0  |  Size: 7 bytes
// Symbol  : _ZN9KItemList15_SetHandIconRefEv
// ============================================================================
/* DWARF original prototype: int _SetHandIconRef(KItemList * this) */

int __thiscall KItemList::_SetHandIconRef(KItemList *this)

{
  return 0;
}

// ============================================================================
// KItemList::_CheckIsImmediaItemSkill
// Address : 0x08075cb0  |  Size: 140 bytes
// Symbol  : _ZN9KItemList24_CheckIsImmediaItemSkillEiii
// ============================================================================
/* DWARF original prototype: BOOL _CheckIsImmediaItemSkill(KItemList * this, int nType, int
   nItemSkillId, BOOL bNotify) */

BOOL __thiscall
KItemList::_CheckIsImmediaItemSkill(KItemList *this,int nType,int nItemSkillId,BOOL bNotify)

{
  int iVar1;
  KItem *pKVar2;
  undefined1 local_5;
  
                    /* Unresolved local var: int nHand@[???]
                       Unresolved local var: BOOL bHandSkill@[???] */
  if (nItemSkillId == 0) {
    return 1;
  }
  pKVar2 = ::::Item + nItemSkillId;
  if (((pKVar2->m_CommonAttrib).nWidth < 2) && ((pKVar2->m_CommonAttrib).nHeight < 2)) {
    iVar1 = (pKVar2->m_CommonAttrib).nItemGenre;
    if (iVar1 == 1) {
      return 1;
    }
    if (iVar1 == 5) {
      return 1;
    }
    if (iVar1 == 6) {
      return (uint)(pKVar2->m_aryBaseAttrib[4].nValue[0] != 0);
    }
  }
  else {
                    /* Unresolved local var: BYTE byFinished@[???] */
    if (::::g_pServer != (IServer *)0x0) {
      local_5 = 0x8e;
      KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_5,1);
      return 0;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::SyncBoxParam
// Address : 0x08075d40  |  Size: 140 bytes
// Symbol  : _ZN9KItemList12SyncBoxParamEii
// ============================================================================
/* DWARF original prototype: void SyncBoxParam(KItemList * this, int nParam, int nParam1) */

void __thiscall KItemList::SyncBoxParam(KItemList *this,int nParam,int nParam1)

{
  undefined1 local_9;
  byte local_8;
  undefined1 local_7;
  undefined1 local_6;
  undefined1 local_5;
  
                    /* Unresolved local var: BOX_INFO_SYNC sSync@[???] */
  local_9 = 0xa6;
  local_6 = (undefined1)nParam;
  local_5 = (undefined1)nParam1;
  local_8 = this->m_Room[7].m_nGainFlag != 0;
  if (this->m_Room[8].m_nGainFlag != 0) {
    local_8 = local_8 | 2;
  }
  if (this->m_Room[9].m_nGainFlag != 0) {
    local_8 = local_8 | 4;
  }
  local_7 = 0;
  if ((this->m_nSetPassword != 0) && (local_7 = 1, this->m_nLockFlag != 0)) {
    local_7 = 3;
  }
  KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_9,5);
  return;
}

// ============================================================================
// KItemList::SendMoneySync
// Address : 0x08075dd0  |  Size: 77 bytes
// Symbol  : _ZN9KItemList13SendMoneySyncEv
// ============================================================================
/* DWARF original prototype: void SendMoneySync(KItemList * this) */

void __thiscall KItemList::SendMoneySync(KItemList *this)

{
  undefined1 local_11;
  int local_10;
  int local_c;
  int local_8;
  
                    /* Unresolved local var: PLAYER_MONEY_SYNC sMoney@[???] */
  local_11 = 0x61;
  local_10 = this->m_Room[0].m_nMoney;
  local_c = this->m_Room[1].m_nMoney;
  local_8 = this->m_Room[2].m_nMoney;
  KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_11,0xd);
  return;
}

// ============================================================================
// KItemList::TradeMoveMoney
// Address : 0x08075e20  |  Size: 28 bytes
// Symbol  : _ZN9KItemList14TradeMoveMoneyEi
// ============================================================================
/* DWARF original prototype: void TradeMoveMoney(KItemList * this, int nMoney) */

void __thiscall KItemList::TradeMoveMoney(KItemList *this,int nMoney)

{
  if (-1 < nMoney) {
    this->m_Room[2].m_nMoney = nMoney;
  }
  SendMoneySync(this);
  return;
}

// ============================================================================
// KItemList::_CheckImmediaSameGDPItem
// Address : 0x08075e40  |  Size: 137 bytes
// Symbol  : _ZN9KItemList24_CheckImmediaSameGDPItemEii
// ============================================================================
/* DWARF original prototype: BOOL _CheckImmediaSameGDPItem(KItemList * this, int nItemIndex, BOOL
   bNotify) */

BOOL __thiscall KItemList::_CheckImmediaSameGDPItem(KItemList *this,int nItemIndex,BOOL bNotify)

{
  int iVar1;
  int iVar2;
  int iVar3;
  KItem *pKVar4;
  uint uVar5;
  int nX;
  int nD;
  int nP;
  
                    /* Unresolved local var: int nG@[???] */
  nX = 0;
  pKVar4 = ::::Item + nItemIndex;
  iVar1 = (pKVar4->m_CommonAttrib).nDetailType;
  iVar2 = (pKVar4->m_CommonAttrib).nItemGenre;
  iVar3 = (pKVar4->m_CommonAttrib).nParticularType;
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int nOldIdx@[???] */
  while ((((uVar5 = KInventory::FindItem(this->m_Room + 5,nX,0), uVar5 == 0 ||
           ((uVar5 & 0x4000000) != 0)) ||
          (pKVar4 = ::::Item + uVar5, iVar2 != (pKVar4->m_CommonAttrib).nItemGenre)) ||
         ((iVar1 != (pKVar4->m_CommonAttrib).nDetailType ||
          (iVar3 != (pKVar4->m_CommonAttrib).nParticularType))))) {
    nX = nX + 1;
    if (nX == 9) {
      return 0;
    }
  }
  return 1;
}

// ============================================================================
// KItemList::_CheckImmediaExchange
// Address : 0x08075ed0  |  Size: 124 bytes
// Symbol  : _ZN9KItemList21_CheckImmediaExchangeEP7ItemPosS1_
// ============================================================================
/* DWARF original prototype: BOOL _CheckImmediaExchange(KItemList * this, anon_struct.dwarf_236924 *
   SrcPos, anon_struct.dwarf_236924 * DesPos) */

BOOL __thiscall
KItemList::_CheckImmediaExchange
          (KItemList *this,anon_struct_dwarf_236924 *SrcPos,anon_struct_dwarf_236924 *DesPos)

{
  int nItemSkillId;
  BOOL BVar1;
  
                    /* Unresolved local var: int nHand@[???]
                       Unresolved local var: int nType@[???] */
  BVar1 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx);
  if (BVar1 == 0) {
    nItemSkillId = this->m_Hand;
    BVar1 = _CheckIsImmediaItemSkill(this,5,nItemSkillId,1);
    if (BVar1 != 0) {
      BVar1 = _CheckImmediaSameGDPItem(this,nItemSkillId,1);
      return (uint)(BVar1 == 0);
    }
  }
  return 0;
}

// ============================================================================
// KItemList::SetImmediaObj
// Address : 0x08075f50  |  Size: 376 bytes
// Symbol  : _ZN9KItemList13SetImmediaObjEiii
// ============================================================================
/* DWARF original prototype: void SetImmediaObj(KItemList * this, int nIdx, int nType, int nId) */

void __thiscall KItemList::SetImmediaObj(KItemList *this,int nIdx,int nType,int nId)

{
  int iVar1;
  BOOL BVar2;
  int iVar3;
  KInventory *this_00;
  
                    /* Unresolved local var: int nOldIdx@[???]
                       Unresolved local var: BOOL bPickUp@[???]
                       Unresolved local var: BOOL bPlace@[???] */
  if ((uint)nIdx < 9) {
    if (nType == 5) {
      if ((nId != 0) && (iVar1 = FindSame(this,nId), iVar1 < 1)) {
        return;
      }
    }
    else if (nType == 4) {
      BVar2 = _CheckImmediaSkill(this,nId,0);
      if (BVar2 == 0) {
        return;
      }
      if (0 < nId) {
        nId = nId | 0x4000000;
      }
    }
    this_00 = this->m_Room + 5;
    iVar1 = KInventory::FindItem(this_00,nIdx,0);
    BVar2 = KInventory::PickUpItem(this_00,iVar1,nIdx,0,1,1);
                    /* Unresolved local var: int nSelfIdx@[???] */
    if (((BVar2 == 0) || (iVar3 = FindSame(this,iVar1), iVar3 < 1)) ||
       (this->m_Items[iVar3].nPlace != 7)) {
      if (0 < nId) {
        KInventory::PlaceItem(this_00,nIdx,0,nId,1,1,1);
      }
    }
    else {
      KInventory::PlaceItem(this_00,nIdx,0,iVar1,1,1,1);
    }
  }
  return;
}

// ============================================================================
// KItemList::_OnImmediaItemRemove
// Address : 0x080760d0  |  Size: 182 bytes
// Symbol  : _ZN9KItemList20_OnImmediaItemRemoveEii
// ============================================================================
/* DWARF original prototype: BOOL _OnImmediaItemRemove(KItemList * this, int nOldItemId, int
   nReplaceItemId) */

BOOL __thiscall KItemList::_OnImmediaItemRemove(KItemList *this,int nOldItemId,int nReplaceItemId)

{
  int iVar1;
  int iVar2;
  int nYpos;
  int nXpos;
  
                    /* Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: int nMaxLoop@[???] */
  iVar1 = 0;
  iVar2 = 999;
  nXpos = 0;
  nYpos = 0;
  while( true ) {
    iVar1 = KInventory::GetNextItem(this->m_Room + 5,iVar1,nXpos,nYpos,&nXpos,&nYpos);
    if (iVar1 == 0) {
      return 0;
    }
    if (iVar1 == nOldItemId) break;
    iVar2 = iVar2 + -1;
    if (iVar2 == 0) {
      return 0;
    }
  }
  if (nReplaceItemId == 0) {
    nReplaceItemId = 0;
    iVar1 = 0;
  }
  else {
    iVar1 = 5;
  }
  SetImmediaObj(this,nXpos,iVar1,nReplaceItemId);
  return 1;
}

// ============================================================================
// KItemList::AutoMoveMedicine
// Address : 0x08076190  |  Size: 512 bytes
// Symbol  : _ZN9KItemList16AutoMoveMedicineEiiiii
// ============================================================================
/* DWARF original prototype: BOOL AutoMoveMedicine(KItemList * this, int nItemIdx, int nSrcX, int
   nSrcY, int nDestX, int nDestY) */

BOOL __thiscall
KItemList::AutoMoveMedicine(KItemList *this,int nItemIdx,int nSrcX,int nSrcY,int nDestX,int nDestY)

{
  int *piVar1;
  int *piVar2;
  int iVar3;
  BOOL BVar4;
  int iVar5;
  undefined1 local_17;
  undefined1 local_16;
  undefined1 local_15;
  undefined1 local_14;
  undefined1 local_13;
  undefined1 local_12;
  undefined1 local_11;
  
                    /* Unresolved local var: int nListIdx@[???]
                       Unresolved local var: ITEM_AUTO_MOVE_SYNC sMove@[???] */
  piVar1 = this->m_Room[0].m_pArray;
  if (((((piVar1 != (int *)0x0) && (piVar2 = this->m_Room[5].m_pArray, piVar2 != (int *)0x0)) &&
       (-1 < nSrcX)) &&
      ((((iVar5 = this->m_Room[0].m_nWidth, nSrcX < iVar5 && (-1 < nSrcY)) &&
        ((nSrcY < this->m_Room[0].m_nHeight &&
         ((-1 < nDestX && (iVar3 = this->m_Room[5].m_nWidth, nDestX < iVar3)))))) && (-1 < nDestY)))
      ) && (((nDestY < this->m_Room[5].m_nHeight &&
             (iVar5 = piVar1[iVar5 * nSrcY + nSrcX], iVar5 == nItemIdx)) &&
            (piVar2[nDestY * iVar3 + nDestX] == 0)))) {
    BVar4 = KInventory::PickUpItem
                      (this->m_Room,iVar5,nSrcX,nSrcY,::::Item[iVar5].m_CommonAttrib.nWidth,
                       ::::Item[iVar5].m_CommonAttrib.nHeight);
    if (BVar4 != 0) {
      BVar4 = KInventory::PlaceItem
                        (this->m_Room + 5,nDestX,nDestY,iVar5,::::Item[iVar5].m_CommonAttrib.nWidth,
                         ::::Item[iVar5].m_CommonAttrib.nHeight,1);
      if (BVar4 == 0) {
        KInventory::PlaceItem
                  (this->m_Room,nSrcX,nSrcY,iVar5,::::Item[iVar5].m_CommonAttrib.nWidth,
                   ::::Item[iVar5].m_CommonAttrib.nHeight,1);
        return 0;
      }
      iVar5 = FindSame(this,iVar5);
      this->m_Items[iVar5].nX = nDestX;
      this->m_Items[iVar5].nPlace = 7;
      this->m_Items[iVar5].nY = nDestY;
      local_13 = (undefined1)nSrcX;
      local_17 = 0x8d;
      local_14 = 3;
      local_16 = (undefined1)nSrcY;
      local_12 = (undefined1)nDestX;
      local_11 = 7;
      local_15 = (undefined1)nDestY;
      KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_17,7);
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::SyncItemBindState
// Address : 0x08076390  |  Size: 178 bytes
// Symbol  : _ZN9KItemList17SyncItemBindStateEi
// ============================================================================
/* DWARF original prototype: void SyncItemBindState(KItemList * this, int nItem) */

void __thiscall KItemList::SyncItemBindState(KItemList *this,int nItem)

{
  int iVar1;
  time_t tVar2;
  undefined1 local_11;
  DWORD local_10;
  int local_c;
  
                    /* Unresolved local var: ITEM_BIND_SYNC data@[???] */
  if ((0 < nItem) && (nItem < ::::g_GlobalSetting.m_nMaxItemCount)) {
    local_11 = 0xca;
    iVar1 = ::::Item[nItem].m_nBindState;
    local_10 = ::::Item[nItem].m_dwID;
    if (iVar1 < 1) {
      local_c = iVar1;
    }
    else {
      tVar2 = time((time_t *)0x0);
      local_c = (iVar1 + 0xa8) - (tVar2 + -0x386cd300) / 0xe10;
      if (local_c < 0) {
        local_c = 0;
      }
    }
    KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_11,9);
  }
  return;
}

// ============================================================================
// KItemList::WriteLog
// Address : 0x08076450  |  Size: 392 bytes
// Symbol  : _ZN9KItemList8WriteLogEPKcz
// ============================================================================
void __thiscall KItemList::WriteLog(KItemList *this,LPCSTR msg,...)

{
  char *pcVar1;
  FILE *__s;
  uint *puVar2;
  uint *puVar3;
  uint uVar4;
  uint uVar5;
  uint local_87c [256];
  char local_47c [1020];
  char acStack_80 [4];
  uint local_7c [25];
  time_t local_18;
  va_list va;
  
                    /* Unresolved local var: int nMsgLen@[???]
                       Unresolved local var: char[1024] szMsg@[???]
                       Unresolved local var: time_t t@[???]
                       Unresolved local var: char[100] szTime@[???]
                       Unresolved local var: char[1024] szWrite@[???]
                       Unresolved local var: FILE * fLog@[???] */
  va = (va_list)&msg;
  vsprintf(local_47c,(char *)this,va);
  time(&local_18);
  pcVar1 = ctime(&local_18);
  strcpy((char *)local_7c,pcVar1);
  puVar2 = local_7c;
  do {
    puVar3 = puVar2;
    puVar2 = puVar3 + 1;
    uVar4 = *puVar3 + 0xfefefeff & ~*puVar3;
    uVar5 = uVar4 & 0x80808080;
  } while (uVar5 == 0);
  if ((uVar4 & 0x8080) == 0) {
    uVar5 = uVar5 >> 0x10;
    puVar2 = (uint *)((int)puVar3 + 6);
  }
  *(char *)((int)puVar2 +
           (int)(acStack_80 + (-(int)local_7c - (uint)CARRY1((byte)uVar5,(byte)uVar5)))) = '\0';
  local_87c[0]._0_2_ = 0x5b;
  strcat((char *)local_87c,(char *)local_7c);
  puVar2 = local_87c;
  do {
    puVar3 = puVar2;
    puVar2 = puVar3 + 1;
    uVar4 = *puVar3 + 0xfefefeff & ~*puVar3;
    uVar5 = uVar4 & 0x80808080;
  } while (uVar5 == 0);
  if ((uVar4 & 0x8080) == 0) {
    uVar5 = uVar5 >> 0x10;
    puVar2 = (uint *)((int)puVar3 + 6);
  }
  pcVar1 = (char *)((int)puVar2 + (-3 - (uint)CARRY1((byte)uVar5,(byte)uVar5)));
  pcVar1[0] = ']';
  pcVar1[1] = '\0';
  strcat((char *)local_87c,local_47c);
  puVar2 = local_87c;
  do {
    puVar3 = puVar2;
    puVar2 = puVar3 + 1;
    uVar4 = *puVar3 + 0xfefefeff & ~*puVar3;
    uVar5 = uVar4 & 0x80808080;
  } while (uVar5 == 0);
  if ((uVar4 & 0x8080) == 0) {
    uVar5 = uVar5 >> 0x10;
    puVar2 = (uint *)((int)puVar3 + 6);
  }
  pcVar1 = (char *)((int)puVar2 + (-3 - (uint)CARRY1((byte)uVar5,(byte)uVar5)));
  pcVar1[0] = '\r';
  pcVar1[1] = '\n';
  pcVar1[2] = '\0';
  __s = fopen("Logs/ItemList.log","a+b");
  if (__s != (FILE *)0x0) {
    puVar2 = local_87c;
    do {
      puVar3 = puVar2;
      puVar2 = puVar3 + 1;
      uVar4 = *puVar3 + 0xfefefeff & ~*puVar3;
      uVar5 = uVar4 & 0x80808080;
    } while (uVar5 == 0);
    if ((uVar4 & 0x8080) == 0) {
      uVar5 = uVar5 >> 0x10;
      puVar2 = (uint *)((int)puVar3 + 6);
    }
    fwrite(local_87c,1,
           (size_t)((int)puVar2 + ((-3 - (uint)CARRY1((byte)uVar5,(byte)uVar5)) - (int)local_87c)),
           __s);
    fclose(__s);
  }
  return;
}

// ============================================================================
// KItemList::GMLock
// Address : 0x080765e0  |  Size: 110 bytes
// Symbol  : _ZN9KItemList6GMLockEv
// ============================================================================
/* DWARF original prototype: void GMLock(KItemList * this) */

void __thiscall KItemList::GMLock(KItemList *this)

{
  if (this->m_nSetPassword != 0) {
    this->m_nLockFlag = 1;
    SyncBoxParam(this,5,0);
    WriteLog((KItemList *)::::L_ItemList_12,::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name);
  }
  return;
}

// ============================================================================
// KItemList::GMCanclePassword
// Address : 0x08076650  |  Size: 120 bytes
// Symbol  : _ZN9KItemList16GMCanclePasswordEv
// ============================================================================
/* DWARF original prototype: void GMCanclePassword(KItemList * this) */

void __thiscall KItemList::GMCanclePassword(KItemList *this)

{
  this->m_dwPassword = 0;
  this->m_nSetPassword = 0;
  this->m_nLockFlag = 0;
  SyncBoxParam(this,5,0);
  WriteLog((KItemList *)::::L_ItemList_10,::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name);
  return;
}

// ============================================================================
// KItemList::GMSetPassword
// Address : 0x080766d0  |  Size: 107 bytes
// Symbol  : _ZN9KItemList13GMSetPasswordEm
// ============================================================================
/* DWARF original prototype: void GMSetPassword(KItemList * this, DWORD dwPassword) */

void __thiscall KItemList::GMSetPassword(KItemList *this,DWORD dwPassword)

{
  this->m_nSetPassword = 1;
  this->m_dwPassword = dwPassword;
  SyncBoxParam(this,5,0);
  WriteLog((KItemList *)::::L_ItemList_8,::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name);
  return;
}

// ============================================================================
// KItemList::SearchPosition
// Address : 0x08076740  |  Size: 198 bytes
// Symbol  : _ZN9KItemList14SearchPositionEiiP7ItemPos
// ============================================================================
/* DWARF original prototype: BOOL SearchPosition(KItemList * this, int nWidth, int nHeight,
   anon_struct.dwarf_236924 * pPos) */

BOOL __thiscall
KItemList::SearchPosition(KItemList *this,int nWidth,int nHeight,anon_struct_dwarf_236924 *pPos)

{
  BOOL BVar1;
  POINT local_18;
  
                    /* Unresolved local var: POINT pPt@[???] */
  if (((nWidth < 1) || (nHeight < 1)) || (pPos == (anon_struct_dwarf_236924 *)0x0)) {
LAB_080767b0:
    BVar1 = 0;
  }
  else {
    BVar1 = KInventory::FindRoom(this->m_Room,nWidth,nHeight,&local_18);
    if (BVar1 == 0) {
      BVar1 = KInventory::FindRoom(this->m_Room + 0xe,nWidth,nHeight,&local_18);
      if (BVar1 == 0) {
        if (this->m_Hand == 0) {
          pPos->nPlace = 1;
          pPos->nX = 0;
          pPos->nY = 0;
          return 1;
        }
        goto LAB_080767b0;
      }
      pPos->nPlace = 0x17;
    }
    else {
      pPos->nPlace = 3;
    }
    pPos->nX = local_18.x;
    pPos->nY = local_18.y;
    BVar1 = 1;
  }
  return BVar1;
}

// ============================================================================
// KItemList::FindItemToStack
// Address : 0x08076810  |  Size: 288 bytes
// Symbol  : _ZN9KItemList15FindItemToStackEi14INVENTORY_ROOMiiPiS1_i
// ============================================================================
/* DWARF original prototype: BOOL FindItemToStack(KItemList * this, int nItemGameIdx, INVENTORY_ROOM
   eRoom, int nStartX, int nStartY, int * pnDesX, int * pnDesY, BOOL bIncludeMaxStack) */

BOOL __thiscall
KItemList::FindItemToStack
          (KItemList *this,int nItemGameIdx,INVENTORY_ROOM eRoom,int nStartX,int nStartY,int *pnDesX
          ,int *pnDesY,BOOL bIncludeMaxStack)

{
  int nStartIdx;
  BOOL BVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int local_18;
  int local_14;
  
  if (((room_partnerbag < eRoom) || (pnDesX == (int *)0x0)) || (pnDesY == (int *)0x0)) {
    return 0;
  }
                    /* Unresolved local var: int nCurItemIdx@[???]
                       Unresolved local var: int nCurX@[???]
                       Unresolved local var: int nCurY@[???] */
  local_14 = nStartX;
  local_18 = nStartY;
  nStartIdx = nItemGameIdx;
  do {
    do {
      nStartIdx = KInventory::GetNextItem
                            (this->m_Room + eRoom,nStartIdx,local_14,local_18,&local_14,&local_18);
      if (nStartIdx == 0) {
        return 0;
      }
      BVar1 = KItem::IsSameForStackWith(::::Item + nStartIdx,::::Item + nItemGameIdx);
    } while (BVar1 == 0);
    if (bIncludeMaxStack != 0) break;
                    /* Unresolved local var: int nCount@[???] */
    if ((::::Item[nStartIdx].m_CommonAttrib.bStack == 0) ||
       (iVar4 = ::::Item[nStartIdx].m_nCurrentDur, iVar4 < 1)) {
      iVar2 = ::::Item[nStartIdx].m_nMaxDurability;
LAB_08076919:
      iVar4 = 1;
    }
    else {
      iVar2 = ::::Item[nStartIdx].m_nMaxDurability;
      iVar3 = iVar2;
      if (iVar2 < 1) {
        iVar3 = 1;
      }
      if (iVar3 < iVar4) goto LAB_08076919;
    }
    if (iVar2 < 1) {
      iVar2 = 1;
    }
  } while (iVar2 <= iVar4);
  *pnDesX = local_14;
  *pnDesY = local_18;
  return nStartIdx;
}

// ============================================================================
// KItemList::TradeCheckCanPlace
// Address : 0x08076930  |  Size: 490 bytes
// Symbol  : _ZN9KItemList18TradeCheckCanPlaceEv
// ============================================================================
/* DWARF original prototype: BOOL TradeCheckCanPlace(KItemList * this) */

BOOL __thiscall KItemList::TradeCheckCanPlace(KItemList *this)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  anon_struct_dwarf_b6116 *paVar6;
  int *piVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  anon_struct_dwarf_b6116 *local_120;
  anon_struct_dwarf_b6116 *local_11c;
  int i;
  int local_108;
  int local_100 [60];
  
                    /* Unresolved local var: int[60] pnTempRoom@[???]
                       Unresolved local var: int nPos@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int a@[???]
                       Unresolved local var: int b@[???]
                       Unresolved local var: int nFind@[???]
                       Unresolved local var: int nNext@[???] */
  memcpy(local_100,this->m_Room[0].m_pArray,0xf0);
  local_108 = 0;
  local_11c = ::::ItemSet.m_psItemInfo;
  local_120 = ::::ItemSet.m_psItemInfo;
  do {
    paVar6 = ::::ItemSet.m_psItemInfo;
    if (local_120->m_nIdx == 0) {
      return 1;
    }
    iVar4 = local_120->m_nHeight;
    if (0xb - iVar4 < 1) {
      return 0;
    }
    iVar5 = local_120->m_nWidth;
    i = 0;
LAB_080769cf:
    if (7 - iVar5 < 1) {
LAB_08076af6:
      i = i + 1;
      if (i == 0xb - iVar4) {
        return 0;
      }
      goto LAB_080769cf;
    }
    if (0 < iVar4) {
      iVar9 = 0;
      iVar10 = 0;
LAB_080769f0:
      while (iVar5 < 1) {
LAB_08076a35:
        iVar9 = iVar9 + 1;
        if (iVar4 <= iVar9) goto LAB_08076a40;
      }
      iVar8 = 0;
      iVar2 = iVar10 + (iVar9 + i) * 6;
      piVar7 = local_100 + iVar2;
      iVar2 = local_100[iVar2];
      while (iVar2 == 0) {
        iVar8 = iVar8 + 1;
        if (iVar8 == iVar5) goto LAB_08076a35;
        piVar1 = piVar7 + 1;
        piVar7 = piVar7 + 1;
        iVar2 = *piVar1;
      }
      iVar10 = iVar10 + 1;
      if (iVar10 < 7 - iVar5) {
        iVar9 = 0;
        goto LAB_080769f0;
      }
      goto LAB_08076af6;
    }
    iVar10 = 0;
LAB_08076a40:
    local_120->m_nX = iVar10;
    *(int *)((int)&paVar6->m_nY + local_108) = i;
    iVar4 = local_11c->m_nHeight;
    if (0 < iVar4) {
      iVar10 = iVar10 + i * 6;
      iVar9 = 0;
      iVar5 = local_11c->m_nWidth;
      do {
        if (0 < iVar5) {
          iVar8 = 0;
          iVar2 = local_11c->m_nIdx;
          do {
            iVar3 = iVar8 + iVar10;
            iVar8 = iVar8 + 1;
            local_100[iVar3] = iVar2;
          } while (iVar8 != iVar5);
        }
        iVar9 = iVar9 + 1;
        iVar10 = iVar10 + 6;
      } while (iVar9 != iVar4);
    }
    local_108 = local_108 + 0x14;
    local_120 = local_120 + 1;
    local_11c = local_11c + 1;
    if (local_108 == 0x280) {
      return 1;
    }
  } while( true );
}

// ============================================================================
// KItemList::FindSameParticularInEquipment
// Address : 0x08076b20  |  Size: 20 bytes
// Symbol  : _ZN9KItemList29FindSameParticularInEquipmentEiiiPiS0_S0_
// ============================================================================
/* DWARF original prototype: BOOL FindSameParticularInEquipment(KItemList * this, int nGenre, int
   nDetail, int nParticular, int * pnIdx, int * pnX, int * pnY) */

BOOL __thiscall
KItemList::FindSameParticularInEquipment
          (KItemList *this,int nGenre,int nDetail,int nParticular,int *pnIdx,int *pnX,int *pnY)

{
  BOOL BVar1;
  
  BVar1 = KInventory::FindSameParticularType(this->m_Room,nGenre,nDetail,nParticular,pnIdx,pnX,pnY);
  return BVar1;
}

// ============================================================================
// KItemList::BackupTrade
// Address : 0x08076b40  |  Size: 751 bytes
// Symbol  : _ZN9KItemList11BackupTradeEv
// ============================================================================
/* DWARF original prototype: void BackupTrade(KItemList * this) */

void __thiscall KItemList::BackupTrade(KItemList *this)

{
  KLinkNode *pKVar1;
  int iVar2;
  int iVar3;
  int param4;
  int iVar4;
  int param2;
  int param3;
  tm *ptVar5;
  FILE *__s;
  size_t __n;
  int iVar6;
  int param4_00;
  char local_193 [254];
  undefined1 local_95;
  char local_94 [64];
  char local_54 [64];
  time_t local_14;
  
                    /* Unresolved local var: int nSizeEquipment@[???]
                       Unresolved local var: int nIdx@[???] */
  if (this->m_Room[3].m_pArray == (int *)0x0) {
    KInventory::Init(this->m_Room + 3,this->m_Room[0].m_nWidth + this->m_Room[0xe].m_nWidth,
                     this->m_Room[0].m_nHeight + this->m_Room[0xe].m_nHeight);
  }
  param4_00 = 0;
  iVar6 = this->m_Room[0].m_nHeight * this->m_Room[0].m_nWidth;
  memcpy(this->m_Room[3].m_pArray,this->m_Room[0].m_pArray,iVar6 * 4);
  memcpy(this->m_Room[3].m_pArray + iVar6,this->m_Room[0xe].m_pArray,
         this->m_Room[0xe].m_nWidth * this->m_Room[0xe].m_nHeight * 4);
  memcpy(this->m_sBackItems,this->m_Items,0x2594);
  do {
    if ((((this->m_UseIdx).m_nSize <= param4_00) ||
        (pKVar1 = (this->m_UseIdx).pNode, pKVar1 == (KLinkNode *)0x0)) ||
       (param4_00 = pKVar1[param4_00].nNext, param4_00 == 0)) break;
    iVar6 = this->m_Items[param4_00].nIdx;
    if (this->m_Items[param4_00].nPlace == 5) {
      time(&local_14);
      ptVar5 = localtime(&local_14);
      iVar2 = ptVar5->tm_hour;
      iVar3 = ptVar5->tm_min;
      param4 = ptVar5->tm_mday;
      iVar4 = ptVar5->tm_sec;
      param2 = ptVar5->tm_year;
      param3 = ptVar5->tm_mon;
      sprintf(local_54,"Logs/trade_%d%d%d.log",param2,param3,param4);
      sprintf(local_94,::::L_PLAYER_14,param2,param3,param4,iVar2,iVar3,iVar4);
      __s = fopen(local_54,"a+b");
      if (__s != (FILE *)0x0) {
                    /* Unresolved local var: char[255] buffer@[???]
                       Unresolved local var: LPCSTR pszErr@[???] */
        fwrite("trade back itemlist error!!!\n",1,0x1d,__s);
        snprintf(local_193,0xfe,
                 "%s\nItemList Index:%d\nItem Index:%d\nItem ID:%lu\nItem Place:%d  \n",
                 ::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name,param4_00,iVar6,
                 ::::Item[iVar6].m_dwID,this->m_Items[param4_00].nPlace);
        local_95 = 0;
        __n = strlen(local_193);
        fwrite(local_193,1,__n,__s);
        fclose(__s);
      }
    }
                    /* Unresolved local var: int nItemIndex@[???]
                       Unresolved local var: char[64] szFile@[???]
                       Unresolved local var: char[64] szTime@[???]
                       Unresolved local var: time_t ltime@[???]
                       Unresolved local var: tm tmStruct@[???]
                       Unresolved local var: FILE * fLog@[???] */
  } while (-1 < param4_00);
  this->m_nBackHand = this->m_Hand;
  return;
}

// ============================================================================
// KItemList::ClearRoom
// Address : 0x08076e30  |  Size: 35 bytes
// Symbol  : _ZN9KItemList9ClearRoomEi
// ============================================================================
/* DWARF original prototype: void ClearRoom(KItemList * this, int nRoom) */

void __thiscall KItemList::ClearRoom(KItemList *this,int nRoom)

{
  if ((uint)nRoom < 0xf) {
    KInventory::Clear(this->m_Room + nRoom);
    return;
  }
  return;
}

// ============================================================================
// KItemList::StartTrade
// Address : 0x08076e60  |  Size: 56 bytes
// Symbol  : _ZN9KItemList10StartTradeEv
// ============================================================================
/* DWARF original prototype: void StartTrade(KItemList * this) */

void __thiscall KItemList::StartTrade(KItemList *this)

{
  BackupTrade(this);
  ClearRoom(this,2);
  ClearRoom(this,4);
  return;
}

// ============================================================================
// KItemList::CostMoney
// Address : 0x08076ea0  |  Size: 95 bytes
// Symbol  : _ZN9KItemList9CostMoneyEi
// ============================================================================
/* DWARF original prototype: BOOL CostMoney(KItemList * this, int nMoney) */

BOOL __thiscall KItemList::CostMoney(KItemList *this,int nMoney)

{
  int iVar1;
  BOOL BVar2;
  
  iVar1 = GetEquipmentMoney(this);
  if (nMoney <= iVar1) {
    BVar2 = KInventory::AddMoney(this->m_Room,-nMoney);
    if (BVar2 != 0) {
      SendMoneySync(this);
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::AddMoney
// Address : 0x08076f00  |  Size: 80 bytes
// Symbol  : _ZN9KItemList8AddMoneyEii
// ============================================================================
/* DWARF original prototype: BOOL AddMoney(KItemList * this, int nRoom, int nMoney) */

BOOL __thiscall KItemList::AddMoney(KItemList *this,int nRoom,int nMoney)

{
  BOOL BVar1;
  
  if ((uint)nRoom < 0xf) {
    BVar1 = KInventory::AddMoney(this->m_Room + nRoom,nMoney);
    if (BVar1 != 0) {
      SendMoneySync(this);
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::ExchangeMoney
// Address : 0x08076f50  |  Size: 230 bytes
// Symbol  : _ZN9KItemList13ExchangeMoneyEiii
// ============================================================================
/* DWARF original prototype: void ExchangeMoney(KItemList * this, int pos1, int pos2, int nMoney) */

void __thiscall KItemList::ExchangeMoney(KItemList *this,int pos1,int pos2,int nMoney)

{
  BOOL BVar1;
  
  if (((((-1 < pos1) && (-1 < pos2)) && (pos1 < 3)) &&
      ((pos2 < 3 && (::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].m_FightMode == 0)))) &&
     (((pos1 != 1 || ((pos2 != 0 || (this->m_nSetPassword == 0)))) || (this->m_nLockFlag == 0)))) {
    BVar1 = KInventory::AddMoney(this->m_Room + pos1,-nMoney);
    if (BVar1 != 0) {
      BVar1 = KInventory::AddMoney(this->m_Room + pos2,nMoney);
      if (BVar1 == 0) {
        KInventory::AddMoney(this->m_Room + pos1,nMoney);
      }
      SendMoneySync(this);
      return;
    }
  }
  return;
}

// ============================================================================
// KItemList::EquipSuitExtSkill
// Address : 0x08077040  |  Size: 133 bytes
// Symbol  : _ZN9KItemList17EquipSuitExtSkillEiii
// ============================================================================
/* DWARF original prototype: void EquipSuitExtSkill(KItemList * this, int nSkillID, int nSkillLevel,
   int nNpcIdx) */

void __thiscall
KItemList::EquipSuitExtSkill(KItemList *this,int nSkillID,int nSkillLevel,int nNpcIdx)

{
  KSkill *this_00;
  
                    /* Unresolved local var: KSkill * pSkill@[???] */
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if ((((nSkillID - 1U < 1999) && (0 < nSkillLevel)) && (nSkillLevel < 0x40)) &&
     ((this_00 = *(KSkill **)
                  (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                  (nSkillID * 0x40 + nSkillLevel) * 4 + 0xc), this_00 != (KSkill *)0x0 ||
      (this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,nSkillID,nSkillLevel),
      this_00 != (KSkill *)0x0)))) {
    KSkill::Cast(this_00,nNpcIdx,-1,nNpcIdx,0,SKILL_SLT_Npc,0);
  }
  return;
}

// ============================================================================
// KItemList::CheckGoldEquipSuite
// Address : 0x080770d0  |  Size: 337 bytes
// Symbol  : _ZN9KItemList19CheckGoldEquipSuiteEv
// ============================================================================
/* DWARF original prototype: int CheckGoldEquipSuite(KItemList * this) */

int __thiscall KItemList::CheckGoldEquipSuite(KItemList *this)

{
  KItem *pKVar1;
  int iVar2;
  int iVar3;
  TRingInfo *pTVar4;
  uint uVar5;
  int local_250;
  int nGoldEquipCount;
  TRingInfo local_238 [32];
  TRingInfo local_30 [2];
  
  iVar2 = 0;
  pTVar4 = local_30;
                    /* Unresolved local var: int nIdxCount@[???]
                       Unresolved local var: KEquipPropTblIdx[65] aryGoldEquipRecordIdx@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: TRingInfo[2] Rings@[???] */
  for (iVar3 = 8; iVar3 != 0; iVar3 = iVar3 + -1) {
    (pTVar4->tblidx).nRecordIdx = 0;
    pTVar4 = (TRingInfo *)&(pTVar4->tblidx).nQuality;
  }
  do {
    (&local_238[0].tblidx)[iVar2].nRecordIdx = -1;
    iVar2 = iVar2 + 1;
  } while (iVar2 != 0x41);
                    /* Unresolved local var: KItem * pCurItem@[???]
                       Unresolved local var: int nQuality@[???] */
  uVar5 = 0xfffffff9;
  nGoldEquipCount = 0;
  local_250 = 0;
  do {
    pKVar1 = ::::Item + this->m_EquipItem[uVar5 + 7].nItemIndex;
    if (((pKVar1->m_CommonAttrib).nItemGenre == 0) &&
       ((iVar2 = (pKVar1->m_CommonAttrib).nItemQuality, iVar2 == 1 || (iVar2 == 4)))) {
      if ((pKVar1->m_CommonAttrib).nDetailType == 3) {
        if (1 < uVar5) goto joined_r0x0807714d;
        local_30[uVar5].nEquipPlace =
             (pKVar1->m_CommonAttrib).nLevel + 0xe + (pKVar1->m_CommonAttrib).nSeries * 10;
        pTVar4 = local_30 + uVar5;
      }
      else {
        pTVar4 = (TRingInfo *)((int)&local_238[0].tblidx.nRecordIdx + local_250);
      }
      nGoldEquipCount = nGoldEquipCount + 1;
      (pTVar4->tblidx).nRecordIdx = (pKVar1->m_CommonAttrib).nRecordIndex;
      (pTVar4->tblidx).nQuality = iVar2;
    }
joined_r0x0807714d:
    local_250 = local_250 + 8;
    uVar5 = uVar5 + 1;
    if (uVar5 == 8) {
      iVar2 = -1;
      if (0 < nGoldEquipCount) {
        iVar2 = KItemGenerator::GetGoldEquipSuiteID
                          (::::g_pItemGen + ::::g_SubWorldSet.m_nGameVersion,&local_238[0].tblidx,
                           0x41,local_30);
      }
      return iVar2;
    }
  } while( true );
}

// ============================================================================
// KItemList::ActivateExtMagicAttrib
// Address : 0x08077230  |  Size: 170 bytes
// Symbol  : _ZN9KItemList22ActivateExtMagicAttribEPK5KItemii
// ============================================================================
/* DWARF original prototype: void ActivateExtMagicAttrib(KItemList * this, KItem * pItem, int
   nActivateCount_Old, int nActivateCount_New) */

void __thiscall
KItemList::ActivateExtMagicAttrib
          (KItemList *this,KItem *pItem,int nActivateCount_Old,int nActivateCount_New)

{
  bool bVar1;
  bool bActivate;
  uint uVar2;
  uint uVar3;
  bool bVar4;
  int local_18;
  
                    /* Unresolved local var: bool bActive@[???]
                       Unresolved local var: int nValue@[???]
                       Unresolved local var: int nAttribNo@[???]
                       Unresolved local var: int nAttribEndNo@[???] */
  if (nActivateCount_Old != nActivateCount_New) {
    bActivate = nActivateCount_Old < nActivateCount_New;
    if (bActivate) {
      local_18 = 1;
    }
    else {
      nActivateCount_Old = nActivateCount_Old - 1;
      nActivateCount_New = nActivateCount_New - 1;
      local_18 = -1;
    }
    if (((uint)nActivateCount_Old < 2) && (nActivateCount_New != nActivateCount_Old)) {
      uVar2 = nActivateCount_Old + local_18;
      uVar3 = uVar2;
      while( true ) {
        KItem::ActivateExtMagicAttrib
                  (pItem,::::Player[this->m_PlayerIdx].m_nIndex,nActivateCount_Old,bActivate);
        bVar1 = 1 < uVar2;
        bVar4 = nActivateCount_New == uVar2;
        uVar2 = uVar2 + local_18;
        if (bVar4 || bVar1) break;
        nActivateCount_Old = uVar3;
        uVar3 = uVar3 + local_18;
      }
    }
  }
  return;
}

// ============================================================================
// KItemList::NotifyExtSuiteChange
// Address : 0x080772e0  |  Size: 113 bytes
// Symbol  : _ZN9KItemList20NotifyExtSuiteChangeEiii
// ============================================================================
/* DWARF original prototype: void NotifyExtSuiteChange(KItemList * this, int nSuiteId, int
   nActiveCount_Old, int nActiveCount_New) */

void __thiscall
KItemList::NotifyExtSuiteChange
          (KItemList *this,int nSuiteId,int nActiveCount_Old,int nActiveCount_New)

{
  int iVar1;
  KItem *pItem;
  int iVar2;
  
  iVar2 = 1;
  do {
    iVar1 = this->m_EquipItem[iVar2 + -1].nItemIndex;
    if (0 < iVar1) {
      pItem = ::::Item + iVar1;
      iVar1 = (pItem->m_CommonAttrib).nItemGenre;
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nItemIndex@[???]
                       Unresolved local var: KItem * pCurItem@[???]
                       Unresolved local var: int nQuality@[???] */
      if (((iVar1 == 0) || (iVar1 == 7)) &&
         ((iVar1 = (pItem->m_CommonAttrib).nItemQuality, iVar1 == 1 || (iVar1 == 4)))) {
        ActivateExtMagicAttrib(this,pItem,nActiveCount_Old,nActiveCount_New);
      }
    }
    iVar2 = iVar2 + 1;
  } while (iVar2 != 0x10);
  return;
}

// ============================================================================
// KItemList::EquipPlatinaSkill
// Address : 0x08077360  |  Size: 111 bytes
// Symbol  : _ZN9KItemList17EquipPlatinaSkillEiiit
// ============================================================================
/* DWARF original prototype: void EquipPlatinaSkill(KItemList * this, int nSkillID, int nNpcIdx, int
   nSkillLevel, WORD wSkillIdx) */

void __thiscall
KItemList::EquipPlatinaSkill
          (KItemList *this,int nSkillID,int nNpcIdx,int nSkillLevel,WORD wSkillIdx)

{
  KSkill *this_00;
  
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if (nSkillLevel == 0) {
    nSkillLevel = 1;
  }
  this_00 = KSkillManager::GetPlatinaSkill(&::::g_SkillManager,nSkillID,nSkillLevel,wSkillIdx);
  if (this_00 != (KSkill *)0x0) {
    KSkill::Cast(this_00,nNpcIdx,-1,nNpcIdx,0,SKILL_SLT_Npc,0);
  }
  return;
}

// ============================================================================
// KItemList::UnEquipSuitExtSkill
// Address : 0x080773d0  |  Size: 34 bytes
// Symbol  : _ZN9KItemList19UnEquipSuitExtSkillEii
// ============================================================================
/* DWARF original prototype: void UnEquipSuitExtSkill(KItemList * this, int nSkillID, int nNpcIdx)
    */

void __thiscall KItemList::UnEquipSuitExtSkill(KItemList *this,int nSkillID,int nNpcIdx)

{
  KNpc::RemoveStateSkillEffect(::::Npc + nNpcIdx,nSkillID,1);
  return;
}

// ============================================================================
// KItemList::UnequipPlatinaSkill
// Address : 0x08077400  |  Size: 9 bytes
// Symbol  : _ZN9KItemList19UnequipPlatinaSkillEii
// ============================================================================
/* DWARF original prototype: void UnequipPlatinaSkill(KItemList * this, int nSkillID, int nNpcIdx)
    */

void __thiscall KItemList::UnequipPlatinaSkill(KItemList *this,int nSkillID,int nNpcIdx)

{
  UnEquipSuitExtSkill(this,nSkillID,nNpcIdx);
  return;
}

// ============================================================================
// KItemList::GetFeatureType
// Address : 0x08077410  |  Size: 236 bytes
// Symbol  : _ZN9KItemList14GetFeatureTypeEP5KItem9ITEM_PART
// ============================================================================
/* WARNING: Enum "ITEM_PART": Some values do not have unique names */
/* DWARF original prototype: int GetFeatureType(KItemList * this, KItem * pItem, ITEM_PART nPlace)
    */

int __thiscall KItemList::GetFeatureType(KItemList *this,KItem *pItem,ITEM_PART nPlace)

{
  anon_enum_dwarf_1f0360 nPartPos;
  int iVar1;
  
                    /* Unresolved local var: int nFeatureType@[???]
                       Unresolved local var: anon_enum.dwarf_2398cf partPos@[???] */
  nPartPos = gItemPartToEquipResPartPos(nPlace);
  if (pItem == (KItem *)0x0) {
    iVar1 = KItemChangeRes::GetDefaultRes(&::::g_ItemChangeRes,0,0,0,nPlace);
  }
  else {
    iVar1 = pItem->m_dwNewFeatureNo - 1;
    if (iVar1 == -1) {
                    /* Unresolved local var: int nQuality@[???] */
      iVar1 = (pItem->m_CommonAttrib).nItemQuality;
      if (iVar1 == 1) {
        iVar1 = KItemChangeRes::GetGoldEquipRes
                          (&::::g_ItemChangeRes,(pItem->m_CommonAttrib).nRecordIndex,nPartPos);
        return iVar1;
      }
      if (iVar1 != 4) {
        iVar1 = KItemChangeRes::GetDefaultRes
                          (&::::g_ItemChangeRes,(pItem->m_CommonAttrib).nDetailType,
                           (pItem->m_CommonAttrib).nParticularType,(pItem->m_CommonAttrib).nLevel,
                           nPlace);
        return iVar1;
      }
      iVar1 = KItemChangeRes::GetPlatinaEquipRes
                        (&::::g_ItemChangeRes,(pItem->m_CommonAttrib).nRecordIndex,nPartPos,
                         (uint)pItem->m_arybtExParam[0]);
    }
  }
  return iVar1;
}

// ============================================================================
// KItemList::EquipResForNPC
// Address : 0x08077500  |  Size: 202 bytes
// Symbol  : _ZN9KItemList14EquipResForNPCEiii
// ============================================================================
/* DWARF original prototype: BOOL EquipResForNPC(KItemList * this, int nNpcIdx, int nItemIdx, int
   nEquipPlace) */

BOOL __thiscall KItemList::EquipResForNPC(KItemList *this,int nNpcIdx,int nItemIdx,int nEquipPlace)

{
  int iVar1;
  
                    /* Unresolved local var: KItem * pItem@[???]
                       Unresolved local var: int nFeature@[???] */
  iVar1 = ::::Item[nItemIdx].m_dwNewFeatureNo - 1;
  if (iVar1 == -1) {
    iVar1 = GetFeatureType(this,::::Item + nItemIdx,nEquipPlace);
  }
  switch(nEquipPlace) {
  case 0:
    ::::Npc[nNpcIdx].m_Feature.m_nHelmType = iVar1;
    break;
  case 1:
    ::::Npc[nNpcIdx].m_Feature.m_nArmorType = iVar1;
    break;
  case 3:
    ::::Npc[nNpcIdx].m_Feature.m_nWeaponType = iVar1;
    break;
  case 10:
    ::::Npc[nNpcIdx].m_Feature.m_nHorseType = iVar1;
    break;
  case 0xc:
    ::::Npc[nNpcIdx].m_Feature.m_nMantleType = iVar1;
  }
  return 1;
}

// ============================================================================
// KItemList::EnoughAttrib
// Address : 0x080775d0  |  Size: 510 bytes
// Symbol  : _ZN9KItemList12EnoughAttribEPK12KMagicAttrib
// ============================================================================
/* WARNING: Removing unreachable block (ram,0x080777bb) */
/* DWARF original prototype: BOOL EnoughAttrib(KItemList * this, KMagicAttrib * pData) */

BOOL __thiscall KItemList::EnoughAttrib(KItemList *this,KMagicAttrib *pData)

{
  uint uVar1;
  INT64 IVar2;
  
  switch(pData->nAttribType) {
  case 0x20:
    uVar1 = (uint)(pData->nValue[0] <= ::::Player[this->m_PlayerIdx].m_nCurStrength);
    break;
  case 0x21:
    uVar1 = (uint)(pData->nValue[0] <= ::::Player[this->m_PlayerIdx].m_nCurDexterity);
    break;
  case 0x22:
    uVar1 = (uint)(pData->nValue[0] <= ::::Player[this->m_PlayerIdx].m_nCurVitality);
    break;
  case 0x23:
    uVar1 = (uint)(pData->nValue[0] <= ::::Player[this->m_PlayerIdx].m_nCurEngergy);
    break;
  case 0x24:
    uVar1 = (uint)(pData->nValue[0] <= ::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].m_Level);
    break;
  case 0x25:
    uVar1 = (uint)(::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].m_Series == pData->nValue[0]);
    break;
  case 0x26:
    uVar1 = (uint)(::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].m_nSex == pData->nValue[0]);
    break;
  case 0x27:
    if (::::Player[this->m_PlayerIdx].m_cFaction.m_nCurFaction != pData->nValue[0]) {
      return (uint)(pData->nValue[0] == ::::Player[this->m_PlayerIdx].m_cFaction.m_nLastAddFaction);
    }
  default:
switchD_080775ef_caseD_28:
    uVar1 = 1;
    break;
  case 0x2d:
    if (::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].m_Level < pData->nValue[0]) {
      return (uint)(::::Player[this->m_PlayerIdx].m_byRenascenceCount != '\0');
    }
    goto switchD_080775ef_caseD_28;
  case 0x2e:
    uVar1 = (uint)((uint)pData->nValue[0] <= (uint)::::Player[this->m_PlayerIdx].m_byRenascenceCount
                  );
    break;
  case 0x2f:
    IVar2 = KPlayer::GetAllEquipValue(::::Player + this->m_PlayerIdx);
    uVar1 = IVar2 < pData->nValue[0] ^ 1;
  }
  return uVar1;
}

// ============================================================================
// KItemList::CanEquip
// Address : 0x080777d0  |  Size: 231 bytes
// Symbol  : _ZN9KItemList8CanEquipEP5KItemi
// ============================================================================
/* DWARF original prototype: BOOL CanEquip(KItemList * this, KItem * pItem, int nPlace) */

BOOL __thiscall KItemList::CanEquip(KItemList *this,KItem *pItem,int nPlace)

{
  uint uVar1;
  BOOL BVar2;
  KMagicAttrib *pData;
  int nReq;
  
                    /* Unresolved local var: int nNpcIdx@[???]
                       Unresolved local var: int nCount@[???] */
  if (((this->m_PlayerIdx < 1) || (pItem == (KItem *)0x0)) ||
     ((pItem->m_CommonAttrib).nItemGenre != 0)) {
LAB_080777ef:
    uVar1 = 0;
  }
  else {
    if (nPlace != -1) {
      BVar2 = Fit(this,pItem,nPlace);
      if (BVar2 == 0) goto LAB_080777ef;
    }
    nReq = 0;
    while( true ) {
      pData = KItem::GetRequirement(pItem,nReq);
      if (pData == (KMagicAttrib *)0x0) break;
                    /* Unresolved local var: KMagicAttrib * pData@[???] */
      BVar2 = EnoughAttrib(this,pData);
      if (BVar2 == 0) goto LAB_080777ef;
      nReq = nReq + 1;
    }
    if ((nPlace != 0xb) || ((pItem->m_CommonAttrib).nDetailType != 0xb)) {
      return 1;
    }
    KPlayer::ExecuteScript
              (::::Player + this->m_PlayerIdx,"\\script\\item\\mask.lua","CanEquip",1,"u",
               (pItem->m_CommonAttrib).nParticularType);
    uVar1 = (uint)(::::Player[this->m_PlayerIdx].m_nScriptResult != 0);
  }
  return uVar1;
}

// ============================================================================
// KItemList::CanEquip
// Address : 0x080778c0  |  Size: 43 bytes
// Symbol  : _ZN9KItemList8CanEquipEii
// ============================================================================
/* DWARF original prototype: BOOL CanEquip(KItemList * this, int nIdx, int nPlace) */

BOOL __thiscall KItemList::CanEquip(KItemList *this,int nIdx,int nPlace)

{
  BOOL BVar1;
  
  if ((nIdx < 1) || (::::g_GlobalSetting.m_nMaxItemCount <= nIdx)) {
    return 0;
  }
  BVar1 = CanEquip(this,::::Item + nIdx,nPlace);
  return BVar1;
}

// ============================================================================
// KItemList::Init
// Address : 0x080778f0  |  Size: 669 bytes
// Symbol  : _ZN9KItemList4InitEi
// ============================================================================
/* DWARF original prototype: int Init(KItemList * this, int nPlayerIdx) */

int __thiscall KItemList::Init(KItemList *this,int nPlayerIdx)

{
  _Rb_tree_node_base *p_Var1;
  int iVar2;
  int nIdx;
  int *piVar3;
  
                    /* Unresolved local var: int i@[???] */
  this->m_Hand = 0;
  this->m_PlayerIdx = nPlayerIdx;
  this->m_nBackHand = 0;
  KInventory::Init(this->m_Room,6,10);
  KInventory::Init(this->m_Room + 0xe,6,10);
  KInventory::Init(this->m_Room + 1,6,10);
  KInventory::Init(this->m_Room + 2,8,4);
  KInventory::Init(this->m_Room + 3,0xc,0x14);
  KInventory::Init(this->m_Room + 5,9,1);
  KInventory::Init(this->m_Room + 7,6,10);
  KInventory::Init(this->m_Room + 8,6,10);
  KInventory::Init(this->m_Room + 9,6,10);
  this->m_nSetPassword = 0;
  this->m_nLockFlag = 0;
  this->m_dwPassword = 0;
  memset(this->m_EquipItem,0,0x78);
  piVar3 = this->m_anExtActived;
  for (iVar2 = 0xf; iVar2 != 0; iVar2 = iVar2 + -1) {
    *piVar3 = 0;
    piVar3 = piVar3 + 1;
  }
  memset(this->m_Items,0,0x2594);
  this->m_OreItem[0] = 0;
  this->m_OreItem[1] = 0;
  this->m_OreItem[2] = 0;
  this->m_DistillItem[0] = 0;
  this->m_DistillItem[1] = 0;
  this->m_DistillItem[2] = 0;
  this->m_ForgeItem[0] = 0;
  this->m_ForgeItem[1] = 0;
  this->m_EnchaseItem[0] = 0;
  this->m_EnchaseItem[1] = 0;
  this->m_EnchaseItem[2] = 0;
  nIdx = 0x1e0;
  piVar3 = this->m_AtlasItem;
  for (iVar2 = 8; iVar2 != 0; iVar2 = iVar2 + -1) {
    *piVar3 = 0;
    piVar3 = piVar3 + 1;
  }
  this->m_nListCurIdx = 0;
  KLinkArray::Init(&this->m_FreeIdx,0x1e1);
  KLinkArray::Init(&this->m_UseIdx,0x1e1);
  do {
    KLinkArray::Insert(&this->m_FreeIdx,nIdx);
    nIdx = nIdx + -1;
  } while (nIdx != 0);
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&(this->m_mapExtSuiteCount)._M_t,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)
             (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_parent);
  p_Var1 = &(this->m_mapExtSuiteCount)._M_t._M_impl._M_header;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_node_count = 0;
  return 1;
}

// ============================================================================
// KItemList::GetItemIndexFromPlace
// Address : 0x08077b90  |  Size: 236 bytes
// Symbol  : _ZN9KItemList21GetItemIndexFromPlaceEP7ItemPos
// ============================================================================
/* DWARF original prototype: int GetItemIndexFromPlace(KItemList * this, anon_struct.dwarf_236924 *
   pPos) */

int __thiscall KItemList::GetItemIndexFromPlace(KItemList *this,anon_struct_dwarf_236924 *pPos)

{
  KInventory *this_00;
  uint uVar1;
  uint uVar2;
  
                    /* Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: int nPlace@[???]
                       Unresolved local var: int nX@[???]
                       Unresolved local var: int nY@[???] */
  uVar1 = pPos->nX;
  switch(pPos->nPlace) {
  default:
    return 0;
  case 1:
    return ~(this->m_Hand >> 0x1f) & this->m_Hand;
  case 2:
    uVar2 = 0;
    if (uVar1 < 0xf) {
      uVar2 = this->m_EquipItem[uVar1].nItemIndex;
      uVar2 = ~((int)uVar2 >> 0x1f) & uVar2;
    }
    return uVar2;
  case 3:
    this_00 = this->m_Room;
    break;
  case 4:
    this_00 = this->m_Room + 1;
    break;
  case 5:
    this_00 = this->m_Room + 2;
    break;
  case 7:
    this_00 = this->m_Room + 5;
    break;
  case 9:
    this_00 = this->m_Room + 7;
    break;
  case 10:
    this_00 = this->m_Room + 8;
    break;
  case 0xb:
    this_00 = this->m_Room + 9;
    break;
  case 0x17:
    this_00 = this->m_Room + 0xe;
  }
  uVar1 = KInventory::FindItem(this_00,uVar1,pPos->nY);
  return ~((int)uVar1 >> 0x1f) & uVar1;
}

// ============================================================================
// KItemList::GetItemFromPlace
// Address : 0x08077c80  |  Size: 153 bytes
// Symbol  : _ZN9KItemList16GetItemFromPlaceEP7ItemPos
// ============================================================================
/* DWARF original prototype: KItem * GetItemFromPlace(KItemList * this, anon_struct.dwarf_236924 *
   pPos) */

KItem * __thiscall KItemList::GetItemFromPlace(KItemList *this,anon_struct_dwarf_236924 *pPos)

{
  uint nX;
  int iVar1;
  
                    /* Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: int nPlace@[???]
                       Unresolved local var: int nX@[???]
                       Unresolved local var: int nY@[???] */
  nX = pPos->nX;
  iVar1 = pPos->nY;
  switch(pPos->nPlace) {
  default:
    goto switchD_08077c9a_caseD_0;
  case 1:
    iVar1 = this->m_Hand;
    break;
  case 2:
    if (0xe < nX) {
      return (KItem *)0x0;
    }
    iVar1 = this->m_EquipItem[nX].nItemIndex;
    break;
  case 3:
    iVar1 = KInventory::FindItem(this->m_Room,nX,iVar1);
    break;
  case 7:
    iVar1 = KInventory::FindItem(this->m_Room + 5,nX,iVar1);
    break;
  case 0x17:
    iVar1 = KInventory::FindItem(this->m_Room + 0xe,nX,iVar1);
  }
  if (0 < iVar1) {
    return ::::Item + iVar1;
  }
switchD_08077c9a_caseD_0:
  return (KItem *)0x0;
}

// ============================================================================
// KItemList::GetFeatureType
// Address : 0x08077d20  |  Size: 72 bytes
// Symbol  : _ZN9KItemList14GetFeatureTypeE9ITEM_PART
// ============================================================================
/* WARNING: Enum "ITEM_PART": Some values do not have unique names */
/* DWARF original prototype: int GetFeatureType(KItemList * this, ITEM_PART nPlace) */

int __thiscall KItemList::GetFeatureType(KItemList *this,ITEM_PART nPlace)

{
  int iVar1;
  
                    /* Unresolved local var: int nItemIdx@[???] */
  iVar1 = this->m_EquipItem[nPlace].nItemIndex;
  if (iVar1 < 1) {
    iVar1 = GetFeatureType(this,(KItem *)0x0,nPlace);
    return iVar1;
  }
                    /* Unresolved local var: KItem * pItem@[???] */
  iVar1 = GetFeatureType(this,::::Item + iVar1,nPlace);
  return iVar1;
}

// ============================================================================
// KItemList::GetWeaponDamage
// Address : 0x08077d70  |  Size: 287 bytes
// Symbol  : _ZN9KItemList15GetWeaponDamageEPiS0_
// ============================================================================
/* DWARF original prototype: void GetWeaponDamage(KItemList * this, int * nMin, int * nMax) */

void __thiscall KItemList::GetWeaponDamage(KItemList *this,int *nMin,int *nMax)

{
  int iVar1;
  int iVar2;
  int iVar3;
  KPlayer *pKVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  
                    /* Unresolved local var: int nWeaponIdx@[???] */
  pKVar4 = ::::Player;
  iVar1 = this->m_EquipItem[3].nItemIndex;
  if (iVar1 == 0) {
    *nMin = ::::Player[this->m_PlayerIdx].m_nCurStrength / 5 + 1;
    *nMax = pKVar4[this->m_PlayerIdx].m_nCurStrength / 5 + 1;
    return;
  }
                    /* Unresolved local var: int nMinDamage@[???]
                       Unresolved local var: int nMaxDamage@[???]
                       Unresolved local var: int nEnhance@[???]
                       Unresolved local var: int nDamageMinBase@[???]
                       Unresolved local var: int nDamageMaxBase@[???] */
  iVar8 = 0;
  iVar7 = 0;
  iVar6 = 0;
  iVar2 = ::::Item[iVar1].m_aryBaseAttrib[1].nValue[0];
  iVar5 = 0;
  do {
    while (iVar3 = *(int *)((int)::::Item[iVar1].m_aryMagicAttrib[0].nValue + iVar5 + -4),
          iVar3 == 0x1d) {
      iVar7 = iVar7 + *(int *)((int)::::Item[iVar1].m_aryMagicAttrib[0].nValue + iVar5);
      iVar5 = iVar5 + 0x10;
      if (iVar5 == 0x60) goto LAB_08077de1;
    }
                    /* Unresolved local var: int i@[???] */
    if (iVar3 == 0x28) {
      iVar6 = iVar6 + *(int *)((int)::::Item[iVar1].m_aryMagicAttrib[0].nValue + iVar5);
    }
    else if (iVar3 == 0x1c) {
      iVar8 = iVar8 + *(int *)((int)::::Item[iVar1].m_aryMagicAttrib[0].nValue + iVar5);
    }
    iVar5 = iVar5 + 0x10;
  } while (iVar5 != 0x60);
LAB_08077de1:
  *nMin = ((iVar8 + ::::Item[iVar1].m_aryBaseAttrib[0].nValue[0]) * (iVar6 + 100)) / 100;
  *nMax = ((iVar7 + iVar2) * (iVar6 + 100)) / 100;
  return;
}

// ============================================================================
// KItemList::GetWeaponParticular
// Address : 0x08077e90  |  Size: 35 bytes
// Symbol  : _ZN9KItemList19GetWeaponParticularEv
// ============================================================================
/* DWARF original prototype: int GetWeaponParticular(KItemList * this) */

int __thiscall KItemList::GetWeaponParticular(KItemList *this)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int nItemIndex@[???] */
  iVar1 = this->m_EquipItem[3].nItemIndex;
  iVar2 = -1;
  if (0 < iVar1) {
    iVar2 = ::::Item[iVar1].m_CommonAttrib.nParticularType;
  }
  return iVar2;
}

// ============================================================================
// KItemList::IsMyItem
// Address : 0x08077ec0  |  Size: 87 bytes
// Symbol  : _ZN9KItemList8IsMyItemEi
// ============================================================================
/* DWARF original prototype: BOOL IsMyItem(KItemList * this, int nItemIndex) */

BOOL __thiscall KItemList::IsMyItem(KItemList *this,int nItemIndex)

{
  KLinkNode *pKVar1;
  int iVar2;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg2(EDX)]
                       Unresolved local var: int nCount@[???] */
  if (nItemIndex != 0) {
                    /* Unresolved local var: int nGameIdx@[???] */
    iVar2 = 0;
    do {
      if ((this->m_UseIdx).m_nSize <= iVar2) {
        return 0;
      }
      pKVar1 = (this->m_UseIdx).pNode;
      if (pKVar1 == (KLinkNode *)0x0) {
        return 0;
      }
      iVar2 = pKVar1[iVar2].nNext;
      if (iVar2 == 0) {
        return 0;
      }
      if (this->m_Items[iVar2].nIdx == nItemIndex) {
        return 1;
      }
    } while (-1 < iVar2);
  }
  return 0;
}

// ============================================================================
// KItemList::GetTaskItemLifeTime
// Address : 0x08077f20  |  Size: 175 bytes
// Symbol  : _ZN9KItemList19GetTaskItemLifeTimeEi
// ============================================================================
/* DWARF original prototype: int GetTaskItemLifeTime(KItemList * this, int nDetailType) */

int __thiscall KItemList::GetTaskItemLifeTime(KItemList *this,int nDetailType)

{
  KLinkNode *pKVar1;
  int iVar2;
  int iVar3;
  int local_14;
  
                    /* Unresolved local var: int nIdx@[???] */
                    /* Unresolved local var: int nGameIdx@[???] */
  iVar3 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return -1;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return -1;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return -1;
    }
    iVar2 = this->m_Items[iVar3].nIdx;
    if (((::::Item[iVar2].m_CommonAttrib.nItemGenre == 4) &&
        (::::Item[iVar2].m_CommonAttrib.nDetailType == nDetailType)) &&
       (this->m_Items[iVar3].nPlace == 3)) break;
    if (iVar3 < 0) {
      return -1;
    }
  }
                    /* Unresolved local var: time_t tt@[???] */
  time(&local_14);
  return (int)(local_14 - ::::Item[iVar2].m_dwGenTime) / 0x3c;
}

// ============================================================================
// KItemList::GetTaskItemNumEx
// Address : 0x08077fd0  |  Size: 139 bytes
// Symbol  : _ZN9KItemList16GetTaskItemNumExEi
// ============================================================================
/* DWARF original prototype: int GetTaskItemNumEx(KItemList * this, int nDetailType) */

int __thiscall KItemList::GetTaskItemNumEx(KItemList *this,int nDetailType)

{
  KLinkNode *pKVar1;
  BOOL BVar2;
  KItem *this_00;
  int iVar3;
  int nNo;
  
                    /* Unresolved local var: int nIdx@[???] */
  iVar3 = 0;
  nNo = 0;
  do {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return nNo;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return nNo;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return nNo;
    }
                    /* Unresolved local var: KItem * item@[???] */
    this_00 = ::::Item + this->m_Items[iVar3].nIdx;
    if ((((this_00->m_CommonAttrib).nItemGenre == 4) &&
        (BVar2 = KItem::ForBitForDupedItem(this_00), BVar2 == 0)) &&
       ((this_00->m_CommonAttrib).nDetailType == nDetailType)) {
      nNo = nNo + (uint)(this->m_Items[iVar3].nPlace == 3);
    }
  } while (-1 < iVar3);
  return nNo;
}

// ============================================================================
// KItemList::IsItemExist
// Address : 0x08078060  |  Size: 127 bytes
// Symbol  : _ZN9KItemList11IsItemExistEiii
// ============================================================================
/* DWARF original prototype: BOOL IsItemExist(KItemList * this, int nGenreType, int nDetailType, int
   nParticularType) */

BOOL __thiscall
KItemList::IsItemExist(KItemList *this,int nGenreType,int nDetailType,int nParticularType)

{
  KLinkNode *pKVar1;
  KItem *pKVar2;
  int iVar3;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg2(EDX)] */
                    /* Unresolved local var: int nGameIdx@[???] */
  iVar3 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return 0;
    }
    pKVar2 = ::::Item + this->m_Items[iVar3].nIdx;
    if ((((pKVar2->m_CommonAttrib).nItemGenre == nGenreType) &&
        ((nDetailType == -1 || (nDetailType == (pKVar2->m_CommonAttrib).nDetailType)))) &&
       ((nParticularType == -1 || (nParticularType == (pKVar2->m_CommonAttrib).nParticularType))))
    break;
    if (iVar3 < 0) {
      return 0;
    }
  }
  return 1;
}

// ============================================================================
// KItemList::GetTaskItemNum
// Address : 0x080780e0  |  Size: 114 bytes
// Symbol  : _ZN9KItemList14GetTaskItemNumEi
// ============================================================================
/* DWARF original prototype: int GetTaskItemNum(KItemList * this, int nDetailType) */

int __thiscall KItemList::GetTaskItemNum(KItemList *this,int nDetailType)

{
  KLinkNode *pKVar1;
  int iVar2;
  int nNo;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg2(EDX)] */
  iVar2 = 0;
  nNo = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar2) {
      return nNo;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) break;
    iVar2 = pKVar1[iVar2].nNext;
    if (iVar2 == 0) {
      return nNo;
    }
    if (::::Item[this->m_Items[iVar2].nIdx].m_CommonAttrib.nItemGenre == 4) {
      nNo = nNo + (uint)(::::Item[this->m_Items[iVar2].nIdx].m_CommonAttrib.nDetailType ==
                        nDetailType);
      if (iVar2 < 0) {
        return nNo;
      }
    }
    else if (iVar2 < 0) {
      return nNo;
    }
  }
  return nNo;
}

// ============================================================================
// KItemList::IsTaskItemExist
// Address : 0x08078160  |  Size: 106 bytes
// Symbol  : _ZN9KItemList15IsTaskItemExistEi
// ============================================================================
/* DWARF original prototype: BOOL IsTaskItemExist(KItemList * this, int nDetailType) */

BOOL __thiscall KItemList::IsTaskItemExist(KItemList *this,int nDetailType)

{
  KLinkNode *pKVar1;
  int iVar2;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg2(EDX)] */
                    /* Unresolved local var: int nGameIdx@[???] */
  iVar2 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar2) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar2 = pKVar1[iVar2].nNext;
    if (iVar2 == 0) {
      return 0;
    }
    if ((::::Item[this->m_Items[iVar2].nIdx].m_CommonAttrib.nItemGenre == 4) &&
       (::::Item[this->m_Items[iVar2].nIdx].m_CommonAttrib.nDetailType == nDetailType)) break;
    if (iVar2 < 0) {
      return 0;
    }
  }
  return 1;
}

// ============================================================================
// KItemList::GetNextItem
// Address : 0x080781d0  |  Size: 65 bytes
// Symbol  : _ZN9KItemList11GetNextItemEv
// ============================================================================
/* DWARF original prototype: PlayerItem * GetNextItem(KItemList * this) */

PlayerItem * __thiscall KItemList::GetNextItem(KItemList *this)

{
  KLinkNode *pKVar1;
  PlayerItem *pPVar2;
  int iVar3;
  
  pPVar2 = (PlayerItem *)0x0;
  iVar3 = this->m_nListCurIdx;
  if (iVar3 != 0) {
    if (((iVar3 < 0) || ((this->m_UseIdx).m_nSize <= iVar3)) ||
       (pKVar1 = (this->m_UseIdx).pNode, pKVar1 == (KLinkNode *)0x0)) {
      iVar3 = 0;
    }
    else {
      iVar3 = pKVar1[iVar3].nNext;
    }
    this->m_nListCurIdx = iVar3;
    pPVar2 = this->m_Items + iVar3;
  }
  return pPVar2;
}

// ============================================================================
// KItemList::GetFirstItem
// Address : 0x08078220  |  Size: 52 bytes
// Symbol  : _ZN9KItemList12GetFirstItemEv
// ============================================================================
/* DWARF original prototype: PlayerItem * GetFirstItem(KItemList * this) */

PlayerItem * __thiscall KItemList::GetFirstItem(KItemList *this)

{
  KLinkNode *pKVar1;
  int iVar2;
  
  if (((this->m_UseIdx).m_nSize < 1) ||
     (pKVar1 = (this->m_UseIdx).pNode, pKVar1 == (KLinkNode *)0x0)) {
    iVar2 = 0;
  }
  else {
    iVar2 = pKVar1->nNext;
  }
  this->m_nListCurIdx = iVar2;
  return this->m_Items + iVar2;
}

// ============================================================================
// KItemList::FindNext
// Address : 0x08078260  |  Size: 112 bytes
// Symbol  : _ZN9KItemList8FindNextERiS0_
// ============================================================================
/* DWARF original prototype: BOOL FindNext(KItemList * this, int * nIdx, int * nItemIdx) */

BOOL __thiscall KItemList::FindNext(KItemList *this,int *nIdx,int *nItemIdx)

{
  int iVar1;
  KLinkNode *pKVar2;
  
                    /* Unresolved local var: int nNextIdx@[???] */
  iVar1 = *nIdx;
  if ((((iVar1 < 0) || ((this->m_UseIdx).m_nSize <= iVar1)) ||
      (pKVar2 = (this->m_UseIdx).pNode, pKVar2 == (KLinkNode *)0x0)) ||
     (iVar1 = pKVar2[iVar1].nNext, iVar1 == 0)) {
    *nItemIdx = 0;
    *nIdx = 0;
    return 0;
  }
  *nItemIdx = this->m_Items[iVar1].nIdx;
  *nIdx = iVar1;
  return 1;
}

// ============================================================================
// KItemList::GetEquipMantleLevel
// Address : 0x080782d0  |  Size: 32 bytes
// Symbol  : _ZN9KItemList19GetEquipMantleLevelEv
// ============================================================================
/* DWARF original prototype: int GetEquipMantleLevel(KItemList * this) */

int __thiscall KItemList::GetEquipMantleLevel(KItemList *this)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int nIndex@[???]
                       Unresolved local var: int nRet@[???] */
  iVar1 = this->m_EquipItem[0xc].nItemIndex;
  iVar2 = 0;
  if (0 < iVar1) {
    iVar2 = ::::Item[iVar1].m_CommonAttrib.nLevel;
  }
  return iVar2;
}

// ============================================================================
// KItemList::GetNextItemIndexInRoom_SameGDPL
// Address : 0x080782f0  |  Size: 246 bytes
// Symbol  : _ZN9KItemList31GetNextItemIndexInRoom_SameGDPLERiiiii13ITEM_POSITION
// ============================================================================
/* DWARF original prototype: int GetNextItemIndexInRoom_SameGDPL(KItemList * this, int * nIdx, int
   nGenre, int nDetailType, int nParticular, int nLevel, ITEM_POSITION pos) */

int __thiscall
KItemList::GetNextItemIndexInRoom_SameGDPL
          (KItemList *this,int *nIdx,int nGenre,int nDetailType,int nParticular,int nLevel,
          ITEM_POSITION pos)

{
  int iVar1;
  KLinkNode *pKVar2;
  int iVar3;
  KItem *pKVar4;
  int nGameIdx;
  
  pKVar4 = ::::Item;
  do {
    iVar1 = *nIdx;
    while( true ) {
      if (((iVar1 < 0) || ((this->m_UseIdx).m_nSize <= iVar1)) ||
         (pKVar2 = (this->m_UseIdx).pNode, pKVar2 == (KLinkNode *)0x0)) {
        *nIdx = 0;
        return -1;
      }
      iVar1 = pKVar2[iVar1].nNext;
      *nIdx = iVar1;
      if (iVar1 == 0) {
        return -1;
      }
      iVar3 = this->m_Items[iVar1].nIdx;
      if (((((-1 < (int)pos) && (pos != this->m_Items[iVar1].nPlace)) ||
           ((-1 < nLevel && (nLevel != pKVar4[iVar3].m_CommonAttrib.nLevel)))) ||
          ((-1 < nParticular && (nParticular != pKVar4[iVar3].m_CommonAttrib.nParticularType)))) ||
         ((-1 < nDetailType && (nDetailType != pKVar4[iVar3].m_CommonAttrib.nDetailType)))) break;
      if (pKVar4[iVar3].m_CommonAttrib.nItemGenre == nGenre) {
        return iVar3;
      }
      iVar1 = *nIdx;
    }
  } while( true );
}

// ============================================================================
// KItemList::GetTradeRoomItemInfo
// Address : 0x080783f0  |  Size: 364 bytes
// Symbol  : _ZN9KItemList20GetTradeRoomItemInfoEv
// ============================================================================
/* DWARF original prototype: void GetTradeRoomItemInfo(KItemList * this) */

void __thiscall KItemList::GetTradeRoomItemInfo(KItemList *this)

{
  undefined4 *puVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  KItem *pKVar6;
  anon_struct_dwarf_b6116 *paVar7;
  int iVar8;
  int iVar9;
  undefined4 *puVar10;
  int nPos;
  int i;
  int j;
  int nYpos;
  int nXpos;
  
                    /* Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: anon_struct.dwarf_234584 sTemp@[???] */
  iVar9 = 0;
  iVar8 = 0;
  memset(::::ItemSet.m_psItemInfo,0,0x280);
  nXpos = 0;
  nYpos = 0;
  nPos = 0;
  while (iVar8 = KInventory::GetNextItem(this->m_Room + 2,iVar8,nXpos,nYpos,&nXpos,&nYpos),
        paVar7 = ::::ItemSet.m_psItemInfo, iVar8 != 0) {
    nPos = nPos + 1;
    *(int *)((int)&(::::ItemSet.m_psItemInfo)->m_nIdx + iVar9) = iVar8;
    pKVar6 = ::::Item;
    *(int *)((int)&paVar7->m_nWidth + iVar9) = ::::Item[iVar8].m_CommonAttrib.nWidth;
    *(int *)((int)&paVar7->m_nHeight + iVar9) = pKVar6[iVar8].m_CommonAttrib.nHeight;
    iVar9 = iVar9 + 0x14;
  }
  i = nPos + -1;
  if (-1 < i) {
    do {
      paVar7 = ::::ItemSet.m_psItemInfo;
      if (0 < i) {
        iVar8 = 0;
        j = 0;
        do {
          puVar10 = (undefined4 *)((int)&paVar7->m_nIdx + iVar8);
          iVar9 = puVar10[3];
          iVar2 = puVar10[4];
          puVar1 = (undefined4 *)((int)&paVar7[1].m_nIdx + iVar8);
          if (iVar9 * iVar2 < (int)(puVar1[4] * puVar1[3])) {
            uVar3 = puVar10[1];
            uVar4 = puVar10[2];
            uVar5 = *puVar10;
            *puVar10 = *puVar1;
            puVar10[1] = puVar1[1];
            puVar10[2] = puVar1[2];
            puVar10[3] = puVar1[3];
            puVar10[4] = puVar1[4];
            puVar1[4] = iVar2;
            puVar1[2] = uVar4;
            puVar1[3] = iVar9;
            puVar1[1] = uVar3;
            *puVar1 = uVar5;
          }
          j = j + 1;
          iVar8 = iVar8 + 0x14;
        } while (j != i);
      }
      i = i + -1;
    } while (i != -1);
  }
  return;
}

// ============================================================================
// KItemList::CheckEquipHoldStatus
// Address : 0x08078560  |  Size: 141 bytes
// Symbol  : _ZN9KItemList20CheckEquipHoldStatusEii
// ============================================================================
/* DWARF original prototype: ItemHoldStatus CheckEquipHoldStatus(KItemList * this, int nRecordIndex,
   int nQuality) */

ItemHoldStatus __thiscall
KItemList::CheckEquipHoldStatus(KItemList *this,int nRecordIndex,int nQuality)

{
  KItem *pKVar1;
  int iVar2;
  
                    /* Unresolved local var: int i@[???] */
                    /* Unresolved local var: KItem * curItem@[???] */
  iVar2 = 0;
  while (((pKVar1 = ::::Item + this->m_EquipItem[iVar2].nItemIndex,
          (pKVar1->m_CommonAttrib).nItemGenre != 0 ||
          (nQuality != (pKVar1->m_CommonAttrib).nItemQuality)) ||
         (nRecordIndex != (pKVar1->m_CommonAttrib).nRecordIndex))) {
    iVar2 = iVar2 + 1;
    if (iVar2 == 0xf) {
      iVar2 = 0;
                    /* Unresolved local var: KItem * curItem@[???] */
      while (((pKVar1 = ::::Item + *(int *)((int)&this->m_Items[0].nIdx + iVar2),
              (pKVar1->m_CommonAttrib).nItemGenre != 0 ||
              ((pKVar1->m_CommonAttrib).nItemQuality != nQuality)) ||
             ((pKVar1->m_CommonAttrib).nRecordIndex != nRecordIndex))) {
        iVar2 = iVar2 + 0x14;
        if (iVar2 == 0x2594) {
          return ItemHS_Not;
        }
      }
      return ItemHS_Room;
    }
  }
  return ItemHS_Equip;
}

// ============================================================================
// KItemList::GetMoneyAmount
// Address : 0x080785f0  |  Size: 20 bytes
// Symbol  : _ZN9KItemList14GetMoneyAmountEv
// ============================================================================
/* DWARF original prototype: int GetMoneyAmount(KItemList * this) */

int __thiscall KItemList::GetMoneyAmount(KItemList *this)

{
  return this->m_Room[0].m_nMoney + this->m_Room[1].m_nMoney;
}

// ============================================================================
// KItemList::DecMoney
// Address : 0x08078610  |  Size: 168 bytes
// Symbol  : _ZN9KItemList8DecMoneyEi
// ============================================================================
/* DWARF original prototype: BOOL DecMoney(KItemList * this, int nMoney) */

BOOL __thiscall KItemList::DecMoney(KItemList *this,int nMoney)

{
  BOOL BVar1;
  int iVar2;
  
  BVar1 = 0;
  if (-1 < nMoney) {
    iVar2 = this->m_Room[0].m_nMoney;
    if (iVar2 < nMoney) {
      iVar2 = nMoney - iVar2;
      SetRoomMoney(this,0,0);
      if (this->m_Room[1].m_nMoney < iVar2) {
        SetRoomMoney(this,1,0);
      }
      else {
        AddMoney(this,1,-iVar2);
      }
    }
    else {
      AddMoney(this,0,-nMoney);
    }
    SendMoneySync(this);
    BVar1 = 1;
  }
  return BVar1;
}

// ============================================================================
// KItemList::SyncItem
// Address : 0x080786c0  |  Size: 283 bytes
// Symbol  : _ZN9KItemList8SyncItemEi
// ============================================================================
/* DWARF original prototype: void SyncItem(KItemList * this, int nGameItemIdx) */

void __thiscall KItemList::SyncItem(KItemList *this,int nGameItemIdx)

{
  int iVar1;
  KItem *pKVar2;
  undefined1 local_60;
  SViewItemInfo local_5f;
  undefined2 local_1f;
  undefined2 local_1d;
  undefined1 local_1b;
  undefined1 local_1a;
  undefined1 local_19;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nPos@[???] */
  iVar1 = FindSame(this,nGameItemIdx);
  if (iVar1 != 0) {
                    /* Unresolved local var: ITEM_SYNC sItem@[???] */
    local_60 = 0x5f;
    gMakeSyncItem_Info(&local_5f,::::Item + nGameItemIdx);
    pKVar2 = ::::Item + nGameItemIdx;
    local_1f = (undefined2)pKVar2->m_nMaxDurability;
    local_1d = (undefined2)pKVar2->m_nCurrentDur;
    local_5f.m_btExParam0 = pKVar2->m_arybtExParam[0];
    local_5f.m_btExParam1 = pKVar2->m_arybtExParam[1];
    local_18 = (pKVar2->m_CommonAttrib).nWidth;
    local_14 = (pKVar2->m_CommonAttrib).nHeight;
    if (((pKVar2->m_CommonAttrib).nItemGenre == 0) && ((pKVar2->m_CommonAttrib).nDetailType == 0xb))
    {
                    /* Unresolved local var: DWORD dwLeftUsageTime@[???] */
      if (pKVar2->m_dwLeftUsageTime != 0xffffffff) {
        local_1d = 0xffff;
        local_1f = (undefined2)pKVar2->m_dwLeftUsageTime;
      }
      if (pKVar2->m_aryBaseAttrib[6].nAttribType == 0xbb) {
        local_5f.m_MagicLevel[0] = pKVar2->m_aryBaseAttrib[0].nValue[0];
        local_5f.m_MagicLevel[1] = pKVar2->m_aryBaseAttrib[6].nValue[0];
      }
    }
    local_1b = (undefined1)this->m_Items[iVar1].nPlace;
    local_19 = (undefined1)this->m_Items[iVar1].nX;
    local_1a = (undefined1)this->m_Items[iVar1].nY;
    KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_60,0x50);
  }
  return;
}

// ============================================================================
// KItemList::SetMoney
// Address : 0x080787e0  |  Size: 49 bytes
// Symbol  : _ZN9KItemList8SetMoneyEiii
// ============================================================================
/* DWARF original prototype: void SetMoney(KItemList * this, int nMoney1, int nMoney2, int nMoney3)
    */

void __thiscall KItemList::SetMoney(KItemList *this,int nMoney1,int nMoney2,int nMoney3)

{
  if (-1 < nMoney1) {
    this->m_Room[0].m_nMoney = nMoney1;
  }
  if (-1 < nMoney2) {
    this->m_Room[1].m_nMoney = nMoney2;
  }
  if (-1 < nMoney3) {
    this->m_Room[2].m_nMoney = nMoney3;
  }
  return;
}

// ============================================================================
// KItemList::FindScriptItemParam2
// Address : 0x08078820  |  Size: 154 bytes
// Symbol  : _ZN9KItemList20FindScriptItemParam2Eiiii
// ============================================================================
/* DWARF original prototype: int FindScriptItemParam2(KItemList * this, int nDetailType, int
   nParticualType, int nParam1, int nParam2) */

int __thiscall
KItemList::FindScriptItemParam2
          (KItemList *this,int nDetailType,int nParticualType,int nParam1,int nParam2)

{
  KLinkNode *pKVar1;
  int iVar2;
  KItem *pKVar3;
  int iVar4;
  
                    /* Unresolved local var: int nResultItem@[???]
                       Unresolved local var: int nIdx@[DW_OP_reg2(EDX)] */
                    /* Unresolved local var: int nGameIdx@[???] */
  iVar4 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar4) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar4 = pKVar1[iVar4].nNext;
    if (iVar4 == 0) {
      return 0;
    }
    iVar2 = this->m_Items[iVar4].nIdx;
    pKVar3 = ::::Item + iVar2;
    if (((((pKVar3->m_CommonAttrib).nItemGenre == 6) &&
         ((pKVar3->m_CommonAttrib).nDetailType == nDetailType)) &&
        (this->m_Items[iVar4].nPlace == 3)) &&
       ((((pKVar3->m_CommonAttrib).nParticularType == nParticualType &&
         ((pKVar3->m_GeneratorParam).nGeneratorLevel[0] == nParam1)) &&
        ((pKVar3->m_GeneratorParam).nGeneratorLevel[1] == nParam2)))) break;
    if (iVar4 < 0) {
      return 0;
    }
  }
  return iVar2;
}

// ============================================================================
// KItemList::FindScriptItem
// Address : 0x080788c0  |  Size: 172 bytes
// Symbol  : _ZN9KItemList14FindScriptItemEiiii
// ============================================================================
/* DWARF original prototype: int FindScriptItem(KItemList * this, int nDetailType, int
   nParticualType, int nParam1, int nNo) */

int __thiscall
KItemList::FindScriptItem(KItemList *this,int nDetailType,int nParticualType,int nParam1,int nNo)

{
  KLinkNode *pKVar1;
  int iVar2;
  KItem *pKVar3;
  int iVar4;
  int nCount;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg2(EDX)] */
  if (0 < nNo) {
                    /* Unresolved local var: int nGameIdx@[???] */
    iVar4 = 0;
    nCount = 0;
    do {
      if ((this->m_UseIdx).m_nSize <= iVar4) {
        return 0;
      }
      pKVar1 = (this->m_UseIdx).pNode;
      if (pKVar1 == (KLinkNode *)0x0) {
        return 0;
      }
      iVar4 = pKVar1[iVar4].nNext;
      if (iVar4 == 0) {
        return 0;
      }
      iVar2 = this->m_Items[iVar4].nIdx;
      pKVar3 = ::::Item + iVar2;
      if (((((pKVar3->m_CommonAttrib).nItemGenre == 6) &&
           ((pKVar3->m_CommonAttrib).nDetailType == nDetailType)) &&
          (this->m_Items[iVar4].nPlace == 3)) &&
         ((((pKVar3->m_CommonAttrib).nParticularType == nParticualType &&
           ((pKVar3->m_GeneratorParam).nGeneratorLevel[0] == nParam1)) &&
          (nCount = nCount + 1, nCount == nNo)))) {
        return iVar2;
      }
    } while (-1 < iVar4);
  }
  return 0;
}

// ============================================================================
// KItemList::PlayerSetPassword
// Address : 0x08078970  |  Size: 178 bytes
// Symbol  : _ZN9KItemList17PlayerSetPasswordEm
// ============================================================================
/* DWARF original prototype: BOOL PlayerSetPassword(KItemList * this, DWORD dwPassword) */

BOOL __thiscall KItemList::PlayerSetPassword(KItemList *this,DWORD dwPassword)

{
  if ((this->m_Room[7].m_nGainFlag == 0) || (this->m_nSetPassword != 0)) {
    SyncBoxParam(this,0,1);
    return 0;
  }
  this->m_nSetPassword = 1;
  this->m_nLockFlag = 0;
  this->m_dwPassword = dwPassword;
  SyncBoxParam(this,0,0);
  WriteLog((KItemList *)::::L_ItemList_7,::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name);
  return 1;
}

// ============================================================================
// KItemList::PlayerLock
// Address : 0x08078a30  |  Size: 105 bytes
// Symbol  : _ZN9KItemList10PlayerLockEv
// ============================================================================
/* DWARF original prototype: BOOL PlayerLock(KItemList * this) */

BOOL __thiscall KItemList::PlayerLock(KItemList *this)

{
  if ((this->m_Room[7].m_nGainFlag == 0) || (this->m_nSetPassword == 0)) {
    SyncBoxParam(this,3,1);
    return 0;
  }
  this->m_nLockFlag = 1;
  SyncBoxParam(this,3,0);
  return 1;
}

// ============================================================================
// KItemList::GetItemCount_SameGDPLSQ
// Address : 0x08078aa0  |  Size: 437 bytes
// Symbol  : _ZN9KItemList23GetItemCount_SameGDPLSQEiiiiii13ITEM_POSITIONi
// ============================================================================
/* DWARF original prototype: int GetItemCount_SameGDPLSQ(KItemList * this, int nGenre, int
   nDetailType, int nParticular, int nLevel, int nSeries, int nQuality, ITEM_POSITION pos, BOOL
   bCountStack) */

int __thiscall
KItemList::GetItemCount_SameGDPLSQ
          (KItemList *this,int nGenre,int nDetailType,int nParticular,int nLevel,int nSeries,
          int nQuality,ITEM_POSITION pos,BOOL bCountStack)

{
  KLinkNode *pKVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int nCount;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg1(ECX)] */
                    /* Unresolved local var: int nGameIdx@[???] */
  iVar3 = 0;
  nCount = 0;
  do {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return nCount;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return nCount;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return nCount;
    }
    iVar2 = this->m_Items[iVar3].nIdx;
    if ((nQuality == 1) || (nQuality == 4)) {
      if (((nQuality == ::::Item[iVar2].m_CommonAttrib.nItemQuality) &&
          ((nDetailType < 0 || (::::Item[iVar2].m_CommonAttrib.nRecordIndex == nDetailType + -1))))
         && ((nQuality != 4 || ((nLevel < 0 || ((uint)::::Item[iVar2].m_arybtExParam[0] == nLevel)))
             ))) goto LAB_08078b79;
    }
    else if (((((nSeries < 0) || (nSeries == ::::Item[iVar2].m_CommonAttrib.nSeries)) &&
              ((nLevel < 0 || (nLevel == ::::Item[iVar2].m_CommonAttrib.nLevel)))) &&
             ((nParticular < 0 || (nParticular == ::::Item[iVar2].m_CommonAttrib.nParticularType))))
            && (((nDetailType < 0 || (nDetailType == ::::Item[iVar2].m_CommonAttrib.nDetailType)) &&
                (::::Item[iVar2].m_CommonAttrib.nItemGenre == nGenre)))) {
LAB_08078b79:
      if (((int)pos < 0) || (pos == this->m_Items[iVar3].nPlace)) {
        if ((bCountStack == 0) || (::::Item[iVar2].m_CommonAttrib.bStack == 0)) {
          nCount = nCount + 1;
        }
        else {
                    /* Unresolved local var: int nCount@[???] */
          iVar4 = ::::Item[iVar2].m_nCurrentDur;
          if (iVar4 < 1) {
LAB_08078bcc:
            iVar4 = 1;
          }
          else {
            iVar2 = ::::Item[iVar2].m_nMaxDurability;
            if (iVar2 < 1) {
              iVar2 = 1;
            }
            if (iVar2 < iVar4) goto LAB_08078bcc;
          }
          nCount = nCount + iVar4;
        }
      }
    }
    if (iVar3 < 0) {
      return nCount;
    }
  } while( true );
}

// ============================================================================
// KItemList::GetExtActiveCount
// Address : 0x08078c60  |  Size: 236 bytes
// Symbol  : _ZN9KItemList17GetExtActiveCountEv
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int GetExtActiveCount(KItemList * this) */

int __thiscall KItemList::GetExtActiveCount(KItemList *this)

{
  _Rb_tree_color _Var1;
  _Rb_tree_node_base *p_Var2;
  KItemGenerator *pKVar3;
  int iVar4;
  _Rb_tree_node_base *p_Var5;
  _Rb_tree_node_base *p_Var6;
  less<int> *this_00;
  int iVar7;
  int iVar8;
  int nMaxActiveCount;
  int nExtSuiteNo;
  int nCurEqCount;
  _Rb_tree_node_base *local_28;
  _Rb_tree_const_iterator<std::pair<const_int,_int>_> local_24 [4];
  _Rb_tree_color local_14;
  
  iVar4 = ::::g_SubWorldSet.m_nGameVersion;
                    /* Unresolved local var: KLibOfBPT * pBPTLib@[???]
                       Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                        */
  pKVar3 = ::::g_pItemGen;
  nMaxActiveCount = 0;
  local_28 = (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_left;
  p_Var5 = &(this->m_mapExtSuiteCount)._M_t._M_impl._M_header;
  if (local_28 != p_Var5) {
    do {
      iVar7 = 0;
      iVar8 = 0;
      _Var1 = local_28[1]._M_color;
      p_Var2 = local_28[1]._M_parent;
      do {
        this_00 = &pKVar3[iVar4].m_BPTLib.m_BPTSuiteActivateCount_Ext.m_mapActiviteCount[0]._M_t.
                   _M_impl._M_key_compare + iVar8;
        local_14 = _Var1;
        std::
        _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
        ::find(local_24,(_Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                         *)this_00,(int *)&local_14);
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nEqCount@[???]
                       Unresolved local var: _Rb_tree_const_iterator<std::pair<const_int,_int>_>
                       iter@[???] */
        if (((_Rb_tree_node_base *)((int)this_00 + 4U) == local_24[0]._M_node) ||
           (p_Var6 = local_24[0]._M_node[1]._M_parent, (int)p_Var6 < 1)) {
          p_Var6 = (_Rb_tree_node_base *)&DAT_0000000a;
        }
        if ((int)p_Var6 <= (int)p_Var2) {
          if (nMaxActiveCount < iVar7 + 1) {
            nMaxActiveCount = iVar7 + 1;
          }
        }
        if (1 < nMaxActiveCount) {
          return 2;
        }
        iVar7 = iVar7 + 1;
        iVar8 = iVar8 + 0x18;
      } while (iVar7 != 2);
      local_28 = (_Rb_tree_node_base *)std::_Rb_tree_increment(local_28);
    } while (local_28 != p_Var5);
  }
  return nMaxActiveCount;
}

// ============================================================================
// KItemList::CheckExtEquipSuite
// Address : 0x08078d50  |  Size: 351 bytes
// Symbol  : _ZN9KItemList18CheckExtEquipSuiteEPK5KItemi
// ============================================================================
/* DWARF original prototype: void CheckExtEquipSuite(KItemList * this, KItem * pItem, BOOL bIsEquip)
    */

void __thiscall KItemList::CheckExtEquipSuite(KItemList *this,KItem *pItem,BOOL bIsEquip)

{
  _Rb_tree_node_base *p_Var1;
  int iVar2;
  int nActiveCount_New;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_28;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_24 [2];
  pair<const_int,int> local_1c;
  int local_14;
  
                    /* Unresolved local var: int nQuality@[???] */
  iVar2 = (pItem->m_CommonAttrib).nItemGenre;
  if ((iVar2 != 0) && (iVar2 != 7)) {
    return;
  }
  iVar2 = (pItem->m_CommonAttrib).nItemQuality;
  if ((iVar2 != 1) && (iVar2 != 4)) {
    return;
  }
                    /* Unresolved local var: int nActiveCount_Old@[???]
                       Unresolved local var: int nSuiteId@[???]
                       Unresolved local var: int nActiveCount_New@[???] */
  iVar2 = GetExtActiveCount(this);
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_14 = pItem->m_nExtSuiteID;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(local_24,&(this->m_mapExtSuiteCount)._M_t,&local_14);
  if ((local_24[0]._M_node == &(this->m_mapExtSuiteCount)._M_t._M_impl._M_header) ||
     (local_14 < (int)local_24[0]._M_node[1]._M_color)) {
    local_1c.first = local_14;
    local_1c.second = 0;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_28,&(this->m_mapExtSuiteCount)._M_t,local_24[0],&local_1c);
    p_Var1 = local_28._M_node[1]._M_parent;
  }
  else {
    p_Var1 = local_24[0]._M_node[1]._M_parent;
    local_28._M_node = local_24[0]._M_node;
  }
  if (bIsEquip == 0) {
    local_28._M_node[1]._M_parent = (_Rb_tree_node_base *)((int)&p_Var1[-1]._M_right + 3);
    nActiveCount_New = GetExtActiveCount(this);
  }
  else {
    local_28._M_node[1]._M_parent = (_Rb_tree_node_base *)((int)&p_Var1->_M_color + 1);
    nActiveCount_New = GetExtActiveCount(this);
    ActivateExtMagicAttrib(this,pItem,0,iVar2);
  }
  if (iVar2 != nActiveCount_New) {
    NotifyExtSuiteChange(this,local_14,iVar2,nActiveCount_New);
  }
  if (bIsEquip == 0) {
    ActivateExtMagicAttrib(this,pItem,nActiveCount_New,0);
  }
  return;
}

// ============================================================================
// KItemList::CompareItems
// Address : 0x08078eb0  |  Size: 98 bytes
// Symbol  : _ZN9KItemList12CompareItemsERKSt3setIiSt4lessIiESaIiEES6_
// ============================================================================
/* DWARF original prototype: BOOL CompareItems(KItemList * this,
   set<int,std::less<int>,std::allocator<int>_> * lhs, set<int,std::less<int>,std::allocator<int>_>
   * rhs) */

BOOL __thiscall
KItemList::CompareItems
          (KItemList *this,set<int,std::less<int>,std::allocator<int>_> *lhs,
          set<int,std::less<int>,std::allocator<int>_> *rhs)

{
  _Rb_tree_color _Var1;
  _Rb_tree_node_base *p_Var2;
  _Rb_tree_node_base *p_Var3;
  _Rb_tree_node_base *p_Var4;
  _Rb_tree_node_base *p_Var5;
  
                    /* Unresolved local var: _Rb_tree_const_iterator<int> it1@[???]
                       Unresolved local var: _Rb_tree_const_iterator<int> it2@[???] */
  if ((lhs->_M_t)._M_impl._M_node_count == (rhs->_M_t)._M_impl._M_node_count) {
    p_Var4 = (lhs->_M_t)._M_impl._M_header._M_left;
    p_Var5 = (rhs->_M_t)._M_impl._M_header._M_left;
    while( true ) {
      if (p_Var4 == &(lhs->_M_t)._M_impl._M_header) {
        return 1;
      }
                    /* Unresolved local var: void anon_var.dwarf_245d3f@[???] */
      p_Var2 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var4);
      _Var1 = p_Var4[1]._M_color;
                    /* Unresolved local var: void anon_var.dwarf_245d54@[???] */
      p_Var3 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var5);
      if (_Var1 != p_Var5[1]._M_color) break;
      p_Var4 = p_Var2;
      p_Var5 = p_Var3;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::GetEquipEnhance
// Address : 0x08078f20  |  Size: 259 bytes
// Symbol  : _ZNK9KItemList15GetEquipEnhanceEii
// ============================================================================
/* DWARF original prototype: int GetEquipEnhance(KItemList * this, int nPlace, BOOL bIgnoreSuite) */

int __thiscall KItemList::GetEquipEnhance(KItemList *this,int nPlace,BOOL bIgnoreSuite)

{
  INT nDesSeries;
  int iVar1;
  BOOL BVar2;
  uint uVar3;
  int *piVar4;
  int local_14;
  
                    /* Unresolved local var: int nNpcIdx@[???]
                       Unresolved local var: int nCount@[???]
                       Unresolved local var: int nSeries@[???] */
  if (0 < this->m_PlayerIdx) {
    if (((bIgnoreSuite == 0) && (this->m_nGoldEquipSuiteID != -1)) || (nPlace - 10U < 5)) {
      return 3;
    }
    if ((uint)nPlace < 0xf) {
      piVar4 = ms_ActivedEquip[nPlace];
      nDesSeries = ::::Item[this->m_EquipItem[nPlace].nItemIndex].m_CommonAttrib.nSeries;
      BVar2 = g_InternalIsAccrueConquer
                        (::::g_nAccrueSeries,
                         ::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].m_Series,nDesSeries);
      local_14 = 0;
      uVar3 = (uint)(BVar2 != 0);
      do {
                    /* Unresolved local var: int nActivedEquip@[???] */
        iVar1 = this->m_EquipItem[*piVar4].nItemIndex;
        if (iVar1 != 0) {
          BVar2 = g_InternalIsAccrueConquer
                            (::::g_nAccrueSeries,::::Item[iVar1].m_CommonAttrib.nSeries,nDesSeries);
          uVar3 = (uVar3 + 1) - (uint)(BVar2 == 0);
        }
        local_14 = local_14 + 1;
        piVar4 = piVar4 + 1;
      } while (local_14 != 2);
      return uVar3;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::GetActiveAttribNum
// Address : 0x08079030  |  Size: 56 bytes
// Symbol  : _ZN9KItemList18GetActiveAttribNumEi
// ============================================================================
/* DWARF original prototype: int GetActiveAttribNum(KItemList * this, int nIdx) */

int __thiscall KItemList::GetActiveAttribNum(KItemList *this,int nIdx)

{
  int iVar1;
  
  iVar1 = 0;
  do {
                    /* Unresolved local var: int i@[???] */
    if (this->m_EquipItem[iVar1].nItemIndex == nIdx) {
      iVar1 = GetEquipEnhance(this,iVar1,0);
      return iVar1;
    }
    iVar1 = iVar1 + 1;
  } while (iVar1 != 0xf);
  return 0;
}

// ============================================================================
// KItemList::ActiveAllEquipHiddenAttrib
// Address : 0x08079070  |  Size: 208 bytes
// Symbol  : _ZN9KItemList26ActiveAllEquipHiddenAttribEP4KNpcii
// ============================================================================
/* DWARF original prototype: void ActiveAllEquipHiddenAttrib(KItemList * this, KNpc * pNpc, int
   nEquipPlace, int nItemIdx) */

void __thiscall
KItemList::ActiveAllEquipHiddenAttrib(KItemList *this,KNpc *pNpc,int nEquipPlace,int nItemIdx)

{
  int iVar1;
  int iVar2;
  KItem *this_00;
  int nPlace;
  
                    /* Unresolved local var: int nActiveNum@[???] */
  nPlace = 0;
  this->m_EquipItem[nEquipPlace].nItemIndex = 0;
  this->m_EquipItem[nEquipPlace].bActive = 0;
  do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nItemIndex@[???]
                       Unresolved local var: KItem * curItem@[???] */
    iVar1 = this->m_EquipItem[nPlace].nItemIndex;
    if (0 < iVar1) {
      this_00 = ::::Item + iVar1;
      iVar1 = GetEquipEnhance(this,nPlace,1);
                    /* Unresolved local var: int j@[???] */
      iVar1 = iVar1 + 1;
      if (iVar1 < 4) {
        do {
          iVar2 = iVar1 + 1;
          KItem::ApplyHiddenMagicAttribToNPC(this_00,pNpc,iVar1);
          iVar1 = iVar2;
        } while (iVar2 != 4);
      }
    }
    nPlace = nPlace + 1;
  } while (nPlace != 0xf);
  this->m_EquipItem[nEquipPlace].nItemIndex = nItemIdx;
  this->m_EquipItem[nEquipPlace].bActive = 1;
  KItem::ApplyBaseAndMagicAttribToNPC(::::Item + nItemIdx,pNpc,3);
  return;
}

// ============================================================================
// KItemList::EquipMagicForSuite
// Address : 0x08079140  |  Size: 164 bytes
// Symbol  : _ZN9KItemList18EquipMagicForSuiteEP4KNpcii
// ============================================================================
/* DWARF original prototype: BOOL EquipMagicForSuite(KItemList * this, KNpc * pNpc, int nEquipPlace,
   int nItemIdx) */

BOOL __thiscall
KItemList::EquipMagicForSuite(KItemList *this,KNpc *pNpc,int nEquipPlace,int nItemIdx)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: BOOL bSuiteReady@[???] */
  if (4 < nEquipPlace - 10U) {
    iVar1 = this->m_nGoldEquipSuiteID;
    iVar2 = CheckGoldEquipSuite(this);
    this->m_nGoldEquipSuiteID = iVar2;
    if (iVar2 != -1) {
      if (iVar1 == -1) {
        ActiveAllEquipHiddenAttrib(this,pNpc,nEquipPlace,nItemIdx);
        return 1;
      }
      KItem::ApplyBaseAndMagicAttribToNPC(::::Item + nItemIdx,pNpc,3);
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::InfectionNextEquip
// Address : 0x080791f0  |  Size: 268 bytes
// Symbol  : _ZN9KItemList18InfectionNextEquipEii
// ============================================================================
/* DWARF original prototype: void InfectionNextEquip(KItemList * this, int nEquipPlace, BOOL bEquip)
    */

void __thiscall KItemList::InfectionNextEquip(KItemList *this,int nEquipPlace,BOOL bEquip)

{
  int iVar1;
  int iVar2;
  KItem *pKVar3;
  KNpc *pNpc_00;
  BOOL BVar4;
  int iVar5;
  KItem *this_00;
  int *piVar6;
  KNpc *pNpc;
  KItem *pSrcItem;
  int i;
  
  pKVar3 = ::::Item;
  if ((0 < this->m_PlayerIdx) && (4 < nEquipPlace - 10U)) {
    piVar6 = ms_ActiveEquip[nEquipPlace];
    i = 0;
    pNpc_00 = ::::Npc + ::::Player[this->m_PlayerIdx].m_nIndex;
    iVar1 = this->m_EquipItem[nEquipPlace].nItemIndex;
    do {
                    /* Unresolved local var: int nInfectionEquip@[???]
                       Unresolved local var: int nItemIndex@[???]
                       Unresolved local var: KItem * pDstItem@[???] */
      iVar5 = *piVar6;
      iVar2 = this->m_EquipItem[iVar5].nItemIndex;
      if (0 < iVar2) {
        this_00 = ::::Item + iVar2;
        BVar4 = g_InternalIsAccrueConquer
                          (::::g_nAccrueSeries,pKVar3[iVar1].m_CommonAttrib.nSeries,
                           (this_00->m_CommonAttrib).nSeries);
        if (BVar4 != 0) {
                    /* Unresolved local var: int nActive@[???] */
          iVar5 = GetEquipEnhance(this,iVar5,0);
          if (bEquip == 0) {
            KItem::RemoveHiddenMagicAttribFromNPC(this_00,pNpc_00,iVar5);
          }
          else {
            KItem::ApplyHiddenMagicAttribToNPC(this_00,pNpc_00,iVar5);
          }
        }
      }
      i = i + 1;
      piVar6 = piVar6 + 1;
    } while (i != 2);
  }
  return;
}

// ============================================================================
// KItemList::SetItemMask
// Address : 0x08079300  |  Size: 202 bytes
// Symbol  : _ZN9KItemList11SetItemMaskEiii
// ============================================================================
/* DWARF original prototype: int SetItemMask(KItemList * this, int nNpcIdx, int nPart, int nMask) */

int __thiscall KItemList::SetItemMask(KItemList *this,int nNpcIdx,int nPart,int nMask)

{
  int iVar1;
  
                    /* Unresolved local var: int nRet@[???] */
  if ((((nMask < 0) || (nNpcIdx < 1)) || (::::g_GlobalSetting.m_nMaxNpcCount <= nNpcIdx)) ||
     (((nPart < 0 || (0xe < nPart)) || (iVar1 = this->m_EquipItem[nPart].nItemIndex, iVar1 < 1)))) {
                    /* Unresolved local var: int nIdx@[???] */
    nMask = -1;
  }
  else if (nMask == 0) {
    KItem::ApplyBaseAttribToNPC(::::Item + iVar1,::::Npc + nNpcIdx);
    InfectionNextEquip(this,nPart,1);
    nMask = 0;
  }
  else {
    KItem::RemoveBaseAttribFromNPC(::::Item + iVar1,::::Npc + nNpcIdx);
    InfectionNextEquip(this,nPart,0);
  }
  return nMask;
}

// ============================================================================
// KItemList::UnEquipMagicForSuite
// Address : 0x080793d0  |  Size: 262 bytes
// Symbol  : _ZN9KItemList20UnEquipMagicForSuiteEP4KNpcii
// ============================================================================
/* DWARF original prototype: BOOL UnEquipMagicForSuite(KItemList * this, KNpc * pNpc, int
   nEquipPlace, int nItemIdx) */

BOOL __thiscall
KItemList::UnEquipMagicForSuite(KItemList *this,KNpc *pNpc,int nEquipPlace,int nItemIdx)

{
  int iVar1;
  int iVar2;
  KItem *this_00;
  int nMagicActive;
  int iVar3;
  int local_14;
  
                    /* Unresolved local var: KItem * pItem@[???]
                       Unresolved local var: int nQuality@[???] */
  if ((pNpc == (KNpc *)0x0) || (nEquipPlace - 10U < 5)) {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int nActiveNum@[???] */
    return 0;
  }
  this_00 = ::::Item + nItemIdx;
  KItem::RemoveBaseAndMagicAttribFromNPC(this_00,pNpc,3);
  this->m_EquipItem[nEquipPlace].nItemIndex = 0;
  this->m_EquipItem[nEquipPlace].bActive = 0;
  iVar1 = (this_00->m_CommonAttrib).nItemGenre;
  iVar2 = (this_00->m_CommonAttrib).nItemQuality;
  if (((iVar1 == 7) || (iVar1 == 0)) && ((iVar2 == 1 || (iVar2 == 4)))) {
    iVar1 = CheckGoldEquipSuite(this);
    this->m_nGoldEquipSuiteID = iVar1;
    if (iVar1 == -1) {
      local_14 = 0;
      do {
                    /* Unresolved local var: int nItemIndex@[???] */
        iVar1 = this->m_EquipItem[local_14].nItemIndex;
        if ((0 < iVar1) && (iVar2 = GetEquipEnhance(this,local_14,1), iVar2 < 3)) {
          nMagicActive = 3;
          do {
            iVar3 = nMagicActive + -1;
            KItem::RemoveHiddenMagicAttribFromNPC(::::Item + iVar1,pNpc,nMagicActive);
            nMagicActive = iVar3;
          } while (iVar3 != iVar2);
        }
        local_14 = local_14 + 1;
      } while (local_14 != 0xf);
    }
  }
  return 1;
}

// ============================================================================
// KItemList::ActivateEquip
// Address : 0x080794e0  |  Size: 909 bytes
// Symbol  : _ZN9KItemList13ActivateEquipEiii
// ============================================================================
/* DWARF original prototype: void ActivateEquip(KItemList * this, int nItemListIdx, int nIdx, int
   nEquipPlace) */

void __thiscall KItemList::ActivateEquip(KItemList *this,int nItemListIdx,int nIdx,int nEquipPlace)

{
  int nNpcIdx_00;
  int iVar1;
  int iVar2;
  int iVar3;
  BOOL BVar4;
  int iVar5;
  KBASICPROP_EQUIP_PLATINA *pKVar6;
  KItem *pItem;
  int nNpcIdx;
  KNpcFeature local_38;
  
                    /* Unresolved local var: KItem * pItem@[???] */
  this->m_Items[nItemListIdx].nPlace = 2;
  this->m_Items[nItemListIdx].nX = nEquipPlace;
  this->m_Items[nItemListIdx].nY = 0;
  this->m_Items[nItemListIdx].nItemPrice = -1;
  pItem = ::::Item + nIdx;
  nNpcIdx_00 = ::::Player[this->m_PlayerIdx].m_nIndex;
  BVar4 = KNpc::IsFeatureChanged(::::Npc + nNpcIdx_00);
  if (BVar4 == 0) {
    EquipResForNPC(this,nNpcIdx_00,nIdx,nEquipPlace);
  }
  if (nEquipPlace == 10) {
    iVar5 = KItemChangeRes::GetHorseRes
                      (&::::g_ItemChangeRes,(pItem->m_CommonAttrib).nParticularType,
                       (pItem->m_CommonAttrib).nLevel);
    if (iVar5 < 0) {
      KNpc::SetRideHorse(::::Npc + nNpcIdx_00,0);
    }
    else {
      KNpc::SetRideHorse(::::Npc + nNpcIdx_00,1);
    }
  }
  CheckExtEquipSuite(this,pItem,1);
  BVar4 = EquipMagicForSuite(this,::::Npc + nNpcIdx_00,nEquipPlace,nIdx);
  if (BVar4 == 0) {
                    /* Unresolved local var: int nActive@[???] */
    iVar5 = GetEquipEnhance(this,nEquipPlace,0);
    if ((nEquipPlace != 10) || (::::Npc[nNpcIdx_00].m_bRideHorse != 0)) {
      KItem::ApplyBaseAttribToNPC(pItem,::::Npc + nNpcIdx_00);
    }
    KItem::ApplyMagicAttribToNPC(pItem,::::Npc + nNpcIdx_00,iVar5);
    InfectionNextEquip(this,nEquipPlace,1);
  }
  if ((nEquipPlace == 0xb) && ((pItem->m_CommonAttrib).nDetailType == 0xb)) {
                    /* Unresolved local var: int nNpcSettingIdx@[???]
                       Unresolved local var: int nHelmType@[???]
                       Unresolved local var: int nArmorType@[???]
                       Unresolved local var: int nWeaponType@[???]
                       Unresolved local var: int nHorseType@[???]
                       Unresolved local var: KNpcFeature nfNewFeature@[???] */
    local_38.m_nNpcSettingIdx = pItem->m_aryBaseAttrib[0].nValue[0];
    iVar5 = pItem->m_aryBaseAttrib[1].nValue[0];
    iVar1 = pItem->m_aryBaseAttrib[3].nValue[0];
    local_38.m_eFeaturePriority = feature_prior_disguise_mask;
    iVar2 = pItem->m_aryBaseAttrib[4].nValue[0];
    iVar3 = pItem->m_aryBaseAttrib[2].nValue[0];
    local_38.m_eFeatureState = feature_state_disguise;
    local_38.m_nHelmType = 0;
    local_38.m_nArmorType = 0;
    local_38.m_nWeaponType = 0;
    local_38.m_nHorseType = -1;
    local_38.m_nMantleType = -1;
    local_38.m_eAvailableTimeType = state_time_normal;
    local_38.m_nAvailableTime = 0;
    if (-1 < iVar5) {
      local_38.m_nHelmType = iVar5;
    }
    if (-1 < iVar3) {
      local_38.m_nArmorType = iVar3;
    }
    if (-1 < iVar1) {
      local_38.m_nWeaponType = iVar1;
    }
    if (-1 < iVar2) {
      local_38.m_nHorseType = iVar2;
    }
    if (-1 < local_38.m_nNpcSettingIdx) {
      KNpc::ChangeFeature(::::Npc + nNpcIdx_00,&local_38);
    }
  }
                    /* Unresolved local var: KLibOfBPT * pBPT@[???]
                       Unresolved local var: KBASICPROP_EQUIP_PLATINA * pProp@[???] */
  if (((pItem->m_CommonAttrib).nItemQuality == 4) &&
     (pKVar6 = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                         ((pItem->m_CommonAttrib).nRecordIndex,
                          ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.
                          m_BPTPlatinaEquip.super_KBasicPropertyTable.m_nNumOfEntries,
                          ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.
                          m_BPTPlatinaEquip.super_KBasicPropertyTable.m_pBuf),
     pKVar6 != (KBASICPROP_EQUIP_PLATINA *)0x0)) {
    if (0 < pKVar6->nSkillID1) {
      EquipPlatinaSkill(this,pKVar6->nSkillID1,nNpcIdx_00,(uint)pItem->m_arybtExParam[0],
                        pItem->m_wPlatinaMagicIdx[0]);
    }
    if (0 < pKVar6->nSkillID2) {
      EquipPlatinaSkill(this,pKVar6->nSkillID2,nNpcIdx_00,(uint)pItem->m_arybtExParam[0],
                        pItem->m_wPlatinaMagicIdx[1]);
    }
  }
  if (nEquipPlace == 3) {
    KPlayer::SetNpcDamageAttrib(::::Player + this->m_PlayerIdx);
    return;
  }
  return;
}

// ============================================================================
// KItemList::ConfirmActivation
// Address : 0x08079870  |  Size: 112 bytes
// Symbol  : _ZN9KItemList17ConfirmActivationEv
// ============================================================================
/* DWARF original prototype: void ConfirmActivation(KItemList * this) */

void __thiscall KItemList::ConfirmActivation(KItemList *this)

{
  int nIdx;
  BOOL BVar1;
  int nItemListIdx;
  
                    /* Unresolved local var: int nMantleIndex@[???] */
  nIdx = this->m_EquipItem[0xc].nItemIndex;
  if ((0 < nIdx) && (this->m_EquipItem[0xc].bActive == 0)) {
    BVar1 = CanEquip(this,nIdx,0xc);
    if (BVar1 != 0) {
                    /* Unresolved local var: int nItemListIdx@[???] */
      nItemListIdx = FindSame(this,nIdx);
      if (nItemListIdx != 0) {
        ActivateEquip(this,nItemListIdx,nIdx,0xc);
        this->m_EquipItem[0xc].bActive = 1;
      }
    }
  }
  return;
}

// ============================================================================
// KItemList::Equip
// Address : 0x080798e0  |  Size: 248 bytes
// Symbol  : _ZN9KItemList5EquipEii
// ============================================================================
/* DWARF original prototype: BOOL Equip(KItemList * this, int nIdx, int nPlace) */

BOOL __thiscall KItemList::Equip(KItemList *this,int nIdx,int nPlace)

{
  int nItemListIdx;
  BOOL BVar1;
  
                    /* Unresolved local var: int nNpcIdx@[???]
                       Unresolved local var: KItem * pItem@[???]
                       Unresolved local var: int nItemListIdx@[???]
                       Unresolved local var: int nEquipPlace@[???] */
  if ((((0 < this->m_PlayerIdx) && (0 < nIdx)) && (0 < ::::Player[this->m_PlayerIdx].m_nIndex)) &&
     ((::::Item[nIdx].m_CommonAttrib.nItemGenre == 0 &&
      (nItemListIdx = FindSame(this,nIdx), nItemListIdx != 0)))) {
    if (nPlace < 0) {
      nPlace = GetEquipPlace(::::Item[nIdx].m_CommonAttrib.nDetailType);
      if (-1 < nPlace) goto LAB_0807996b;
    }
    else {
      BVar1 = Fit(this,nIdx,nPlace);
      if (BVar1 != 0) {
LAB_0807996b:
        KPlayer::RegisterProcessEvent(::::Player + this->m_PlayerIdx,7);
        this->m_EquipItem[nPlace].nItemIndex = nIdx;
        this->m_EquipItem[nPlace].bActive = 1;
        ActivateEquip(this,nItemListIdx,nIdx,nPlace);
        ConfirmActivation(this);
        return 1;
      }
    }
  }
  return 0;
}

// ============================================================================
// KItemList::CanUnEquip
// Address : 0x080799e0  |  Size: 532 bytes
// Symbol  : _ZN9KItemList10CanUnEquipEP5KItemi
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: BOOL CanUnEquip(KItemList * this, KItem * pItem, int nPlace) */

BOOL __thiscall KItemList::CanUnEquip(KItemList *this,KItem *pItem,int nPlace)

{
  int nNpcIdx_00;
  uint uVar1;
  int iVar2;
  KNpc *pKVar3;
  uint uVar4;
  KBASICPROP_EQUIP_PLATINA *pKVar5;
  DWORD DVar6;
  int iVar7;
  int nNpcIdx;
  DWORD dwCurTime;
  
                    /* Unresolved local var: KNpc * pNpc@[???]
                       Unresolved local var: int i@[???] */
  pKVar3 = ::::Npc;
  if (((0 < this->m_PlayerIdx) && (pItem != (KItem *)0x0)) &&
     ((pItem->m_CommonAttrib).nItemGenre == 0)) {
    iVar7 = 0;
    nNpcIdx_00 = ::::Player[this->m_PlayerIdx].m_nIndex;
    uVar1 = ::::SubWorld[::::Npc[nNpcIdx_00].m_SubWorldIndex].m_dwCurrentTime;
    do {
      while (iVar2 = *(int *)((int)pItem->m_aryMagicAttrib[0].nValue + iVar7 + -4), iVar2 != 0xc4) {
        if (iVar2 < 0xc5) {
          if (iVar2 == 0x8b) {
                    /* Unresolved local var: int nItemSkillId@[???]
                       Unresolved local var: DWORD dwNextCastTime@[???] */
            uVar4 = KSkillList::GetNextCastTime
                              (&pKVar3[nNpcIdx_00].m_SkillList,
                               *(int *)((int)pItem->m_aryMagicAttrib[0].nValue + iVar7 + 8));
          }
          else {
            if (iVar2 != 0xc3) goto LAB_08079a60;
                    /* Unresolved local var: int nSkillKey@[???]
                       Unresolved local var: DWORD dwNextCastTime@[???] */
            uVar4 = KSkillAutoCast::GetNextCastTime
                              (&pKVar3[nNpcIdx_00].m_cAutoReplySkills,nNpcIdx_00,
                               *(int *)((int)pItem->m_aryMagicAttrib[0].nValue + iVar7));
          }
joined_r0x08079be9:
          if (uVar1 <= uVar4) {
            return 0;
          }
        }
        else {
          if (iVar2 == 0xc5) {
                    /* Unresolved local var: int nSkillKey@[???]
                       Unresolved local var: DWORD dwNextCastTime@[???] */
            uVar4 = KSkillAutoCast::GetNextCastTime
                              (&pKVar3[nNpcIdx_00].m_cAutoRescueSkills,nNpcIdx_00,
                               *(int *)((int)pItem->m_aryMagicAttrib[0].nValue + iVar7));
            goto joined_r0x08079be9;
          }
          if (iVar2 == 0xc6) {
            uVar4 = KSkillAutoCast::GetNextCastTime
                              (&pKVar3[nNpcIdx_00].m_cAutoDeathSkills,nNpcIdx_00,
                               *(int *)((int)pItem->m_aryMagicAttrib[0].nValue + iVar7));
            goto joined_r0x08079be9;
          }
        }
LAB_08079a60:
                    /* Unresolved local var: int nSkillKey@[???]
                       Unresolved local var: DWORD dwNextCastTime@[???] */
        iVar7 = iVar7 + 0x10;
        if (iVar7 == 0x60) goto LAB_08079af2;
      }
                    /* Unresolved local var: int nSkillKey@[???]
                       Unresolved local var: DWORD dwNextCastTime@[???] */
      DVar6 = KSkillAutoCast::GetNextCastTime
                        (&pKVar3[nNpcIdx_00].m_cAutoAttackSkills,nNpcIdx_00,
                         *(int *)((int)pItem->m_aryMagicAttrib[0].nValue + iVar7));
      if (uVar1 <= DVar6) {
        return 0;
      }
      iVar7 = iVar7 + 0x10;
    } while (iVar7 != 0x60);
LAB_08079af2:
    if ((pItem->m_CommonAttrib).nItemQuality != 4) {
      return 1;
    }
    pKVar5 = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                       ((pItem->m_CommonAttrib).nRecordIndex,
                        ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.m_BPTPlatinaEquip.
                        super_KBasicPropertyTable.m_nNumOfEntries,
                        ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.m_BPTPlatinaEquip.
                        super_KBasicPropertyTable.m_pBuf);
    DVar6 = KSkillList::GetNextCastTime(&pKVar3[nNpcIdx_00].m_SkillList,pKVar5->nSkillID1);
    if (DVar6 < uVar1) {
      DVar6 = KSkillList::GetNextCastTime(&pKVar3[nNpcIdx_00].m_SkillList,pKVar5->nSkillID2);
      return (uint)(DVar6 < uVar1);
    }
  }
                    /* Unresolved local var: KLibOfBPT * pBPTLib@[???]
                       Unresolved local var: KBASICPROP_EQUIP_PLATINA * pEquip@[???]
                       Unresolved local var: int nNextCastTime@[???] */
  return 0;
}

// ============================================================================
// KItemList::KItemList
// Address : 0x08079c00  |  Size: 397 bytes
// Symbol  : _ZN9KItemListC2Ev
// ============================================================================
/* DWARF original prototype: void KItemList(KItemList * this) */

void __thiscall KItemList::KItemList(KItemList *this)

{
  PlayerItem *pPVar1;
  _Rb_tree_node_base *p_Var2;
  KInventory *this_00;
  int iVar3;
  
  pPVar1 = this->m_Items;
  do {
    pPVar1->nItemPrice = -1;
    pPVar1 = pPVar1 + 1;
  } while (pPVar1 != this->m_sBackItems);
  pPVar1 = this->m_sBackItems;
  do {
    pPVar1->nItemPrice = -1;
    pPVar1 = pPVar1 + 1;
  } while (pPVar1 != (PlayerItem *)this->m_anExtActived);
  iVar3 = 0xd;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_node_count = 0;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_FreeIdx).m_nCount = 0;
  (this->m_FreeIdx).m_nSize = 0;
  p_Var2 = &(this->m_mapExtSuiteCount)._M_t._M_impl._M_header;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_left = p_Var2;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_right = p_Var2;
  (this->m_FreeIdx).pNode = (KLinkNode *)0x0;
  (this->m_UseIdx).pNode = (KLinkNode *)0x0;
  this_00 = this->m_Room;
  (this->m_UseIdx).m_nCount = 0;
  (this->m_UseIdx).m_nSize = 0;
  do {
                    /* try { // try from 08079ce3 to 08079ce7 has its CatchHandler @ 08079d28 */
    KInventory::KInventory(this_00);
    this_00 = this_00 + 1;
    iVar3 = iVar3 + -1;
  } while (iVar3 != -2);
  this->m_PlayerIdx = 0;
  this->m_nListCurIdx = 0;
  this->m_Hand = 0;
  this->m_nBackHand = 0;
  this->m_nGoldEquipSuiteID = -1;
  return;
}

// ============================================================================
// KItemList::~KItemList
// Address : 0x08079d90  |  Size: 178 bytes
// Symbol  : _ZN9KItemListD1Ev
// ============================================================================
/* DWARF original prototype: void ~KItemList(KItemList * this, int __in_chrg) */

void __thiscall KItemList::~KItemList(KItemList *this,int __in_chrg)

{
  KInventory *this_00;
  int in_stack_ffffffd8;
  
  if (this != (KItemList *)0xffffb3d4) {
    this_00 = (KInventory *)this->m_OreItem;
    while (this->m_Room != this_00) {
      this_00 = this_00 + -1;
                    /* try { // try from 08079db6 to 08079dba has its CatchHandler @ 08079df8 */
      KInventory::~KInventory(this_00,in_stack_ffffffd8);
    }
  }
                    /* try { // try from 08079dc8 to 08079dcc has its CatchHandler @ 08079e3b */
  KLinkArray::~KLinkArray(&this->m_UseIdx,in_stack_ffffffd8);
                    /* try { // try from 08079dd6 to 08079dda has its CatchHandler @ 08079e37 */
  KLinkArray::~KLinkArray(&this->m_FreeIdx,in_stack_ffffffd8);
                    /* try { // try from 08079deb to 08079def has its CatchHandler @ 08079e33 */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&(this->m_mapExtSuiteCount)._M_t,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)
             (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_parent);
  return;
}

// ============================================================================
// KItemList::GMUnlock
// Address : 0x08079e50  |  Size: 141 bytes
// Symbol  : _ZN9KItemList8GMUnlockEv
// ============================================================================
/* DWARF original prototype: void GMUnlock(KItemList * this) */

void __thiscall KItemList::GMUnlock(KItemList *this)

{
  this->m_nLockFlag = 0;
  SyncBoxParam(this,5,0);
  KPlayerTask::SetSaveVal(&::::Player[this->m_PlayerIdx].m_cTask,0x9ce,0);
  WriteLog((KItemList *)::::L_ItemList_13,::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name);
  return;
}

// ============================================================================
// KItemList::CheckRoomItems
// Address : 0x08079ee0  |  Size: 462 bytes
// Symbol  : _ZN9KItemList14CheckRoomItemsE14INVENTORY_ROOM
// ============================================================================
/* DWARF original prototype: BOOL CheckRoomItems(KItemList * this, INVENTORY_ROOM nRoom) */

BOOL __thiscall KItemList::CheckRoomItems(KItemList *this,INVENTORY_ROOM nRoom)

{
  _Rb_tree_node_base *p_Var1;
  int iVar2;
  KItem *pKVar3;
  KPlayer *pKVar4;
  int iVar5;
  BOOL BVar6;
  KInventory *pRoom;
  KPlayer *pSelf;
  pair<std::_Rb_tree_iterator<int>,bool> local_54;
  _Rb_tree_iterator<int> local_48 [4];
  _Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_> local_38;
  int nYpos;
  int nXpos;
  int nItemIdx;
  
                    /* Unresolved local var: int nPos@[???]
                       Unresolved local var: set<int,std::less<int>,std::allocator<int>_>
                       setItemIndex@[???] */
  pKVar4 = ::::Player;
  p_Var1 = &local_38._M_impl._M_header;
  local_38._M_impl._M_node_count = 0;
  nItemIdx = 0;
  nXpos = 0;
  iVar2 = this->m_PlayerIdx;
  nYpos = 0;
  local_38._M_impl._M_header._M_color = _S_red;
  local_38._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_38._M_impl._M_header._M_left = p_Var1;
  local_38._M_impl._M_header._M_right = p_Var1;
  do {
    iVar5 = KInventory::GetNextItem(this->m_Room + nRoom,nItemIdx,nXpos,nYpos,&nXpos,&nYpos);
    pKVar3 = ::::Item;
    nItemIdx = iVar5;
    if (iVar5 == 0) {
      BVar6 = 1;
LAB_08079fdf:
                    /* try { // try from 08079fe9 to 08079fed has its CatchHandler @ 0807a091 */
      std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::_M_erase
                (&local_38,(_Rb_tree_node<int> *)local_38._M_impl._M_header._M_parent);
      return BVar6;
    }
                    /* Unresolved local var: KItem * pObj@[???] */
    std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::find
              (local_48,&local_38,&nItemIdx);
    if (p_Var1 != local_48[0]._M_node) {
                    /* try { // try from 0807a03a to 0807a089 has its CatchHandler @ 0807a09b */
      KSG_LogFile::printf_t
                (&::::g_SysAlarmLogFile,
                 "(ERR)\t[ITEM]\t%s(%s) Find duplication item[%s](RandSeed:%d, GenTime:%u)!\r\n",
                 pKVar4[iVar2].m_AccountName,pKVar4[iVar2].m_PlayerName,
                 pKVar3[iVar5].m_CommonAttrib.szItemName,pKVar3[iVar5].m_GeneratorParam.uRandomSeed,
                 pKVar3[iVar5].m_dwGenTime);
      BVar6 = 0;
      goto LAB_08079fdf;
    }
    if (pKVar3[iVar5].m_nBelong != this->m_PlayerIdx) {
      KSG_LogFile::printf_t
                (&::::g_SysAlarmLogFile,
                 "(ERR)\t[ITEM]\t%s(%s) Find misowned item[%s](RandSeed:%d, GenTime:%u)!\r\n",
                 pKVar4[iVar2].m_AccountName,pKVar4[iVar2].m_PlayerName,
                 pKVar3[iVar5].m_CommonAttrib.szItemName,pKVar3[iVar5].m_GeneratorParam.uRandomSeed,
                 pKVar3[iVar5].m_dwGenTime);
      BVar6 = 0;
      goto LAB_08079fdf;
    }
                    /* try { // try from 08079f99 to 08079fce has its CatchHandler @ 0807a09b */
    std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::insert_unique
              (&local_54,&local_38,&nItemIdx);
  } while( true );
}

// ============================================================================
// KItemList::GetRoomItems
// Address : 0x0807a0b0  |  Size: 132 bytes
// Symbol  : _ZN9KItemList12GetRoomItemsE14INVENTORY_ROOMRSt3setIiSt4lessIiESaIiEE
// ============================================================================
/* DWARF original prototype: void GetRoomItems(KItemList * this, INVENTORY_ROOM nRoom,
   set<int,std::less<int>,std::allocator<int>_> * setItems) */

void __thiscall
KItemList::GetRoomItems
          (KItemList *this,INVENTORY_ROOM nRoom,
          set<int,std::less<int>,std::allocator<int>_> *setItems)

{
  pair<std::_Rb_tree_iterator<int>,bool> local_2c;
  int nYpos;
  int nXpos;
  int nItemIdx;
  
                    /* Unresolved local var: int nPos@[???]
                       Unresolved local var: KInventory * pRoom@[???] */
  nItemIdx = 0;
  nXpos = 0;
  nYpos = 0;
  while( true ) {
    nItemIdx = KInventory::GetNextItem(this->m_Room + nRoom,nItemIdx,nXpos,nYpos,&nXpos,&nYpos);
    if (nItemIdx == 0) break;
    std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::insert_unique
              (&local_2c,&setItems->_M_t,&nItemIdx);
  }
  return;
}

// ============================================================================
// KItemList::RecoverTrade
// Address : 0x0807a140  |  Size: 488 bytes
// Symbol  : _ZN9KItemList12RecoverTradeEv
// ============================================================================
/* DWARF original prototype: void RecoverTrade(KItemList * this) */

void __thiscall KItemList::RecoverTrade(KItemList *this)

{
  int iVar1;
  int iVar2;
  BOOL BVar3;
  int iVar4;
  _Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_> local_40;
  _Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_> local_28;
  
                    /* Unresolved local var: set<int,std::less<int>,std::allocator<int>_>
                       setOldItems@[???]
                       Unresolved local var: set<int,std::less<int>,std::allocator<int>_>
                       setNewItems@[???]
                       Unresolved local var: int nSize@[???]
                       Unresolved local var: int nSize2@[???] */
  local_28._M_impl._M_header._M_left = &local_28._M_impl._M_header;
  local_40._M_impl._M_header._M_left = &local_40._M_impl._M_header;
  local_28._M_impl._M_node_count = 0;
  local_28._M_impl._M_header._M_color = _S_red;
  local_28._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_40._M_impl._M_node_count = 0;
  local_40._M_impl._M_header._M_color = _S_red;
  local_40._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_40._M_impl._M_header._M_right = local_40._M_impl._M_header._M_left;
  local_28._M_impl._M_header._M_right = local_28._M_impl._M_header._M_left;
                    /* try { // try from 0807a19a to 0807a247 has its CatchHandler @ 0807a2f2 */
  GetRoomItems(this,room_tradeback,(set<int,std::less<int>,std::allocator<int>_> *)&local_28);
  GetRoomItems(this,room_trade,(set<int,std::less<int>,std::allocator<int>_> *)&local_40);
  GetRoomItems(this,room_trade1,(set<int,std::less<int>,std::allocator<int>_> *)&local_40);
  GetRoomItems(this,room_equipment,(set<int,std::less<int>,std::allocator<int>_> *)&local_40);
  GetRoomItems(this,room_partnerbag,(set<int,std::less<int>,std::allocator<int>_> *)&local_40);
  BVar3 = CompareItems(this,(set<int,std::less<int>,std::allocator<int>_> *)&local_28,
                       (set<int,std::less<int>,std::allocator<int>_> *)&local_40);
  if (BVar3 == 0) {
    KSG_LogFile::printf_t
              (&::::g_SysAlarmLogFile,
               "(ERR)\t[ITEM]\t%s(%s) is doubtful of duplicating equipments!!!\r\n",
               ::::Player[this->m_PlayerIdx].m_AccountName,
               ::::Player[this->m_PlayerIdx].m_PlayerName);
  }
  iVar4 = this->m_Room[0].m_nHeight * this->m_Room[0].m_nWidth;
  iVar1 = this->m_Room[0xe].m_nHeight;
  iVar2 = this->m_Room[0xe].m_nWidth;
  memcpy(this->m_Room[0].m_pArray,this->m_Room[3].m_pArray,iVar4 * 4);
  memcpy(this->m_Room[0xe].m_pArray,this->m_Room[3].m_pArray + iVar4,iVar1 * iVar2 * 4);
  memcpy(this->m_Items,this->m_sBackItems,0x2594);
  this->m_Hand = this->m_nBackHand;
                    /* try { // try from 0807a2d3 to 0807a2d7 has its CatchHandler @ 0807a324 */
  std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::_M_erase
            (&local_40,(_Rb_tree_node<int> *)local_40._M_impl._M_header._M_parent);
                    /* try { // try from 0807a2e5 to 0807a2e9 has its CatchHandler @ 0807a320 */
  std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::_M_erase
            (&local_28,(_Rb_tree_node<int> *)local_28._M_impl._M_header._M_parent);
  return;
}

// ============================================================================
// KItemList::~KItemList
// Address : 0x0807a330  |  Size: 178 bytes
// Symbol  : _ZN9KItemListD2Ev
// ============================================================================
/* DWARF original prototype: void ~KItemList(KItemList * this, int __in_chrg) */

void __thiscall KItemList::~KItemList(KItemList *this,int __in_chrg)

{
  KInventory *this_00;
  int in_stack_ffffffd8;
  
  if (this != (KItemList *)0xffffb3d4) {
    this_00 = (KInventory *)this->m_OreItem;
    while (this->m_Room != this_00) {
      this_00 = this_00 + -1;
                    /* try { // try from 0807a356 to 0807a35a has its CatchHandler @ 0807a398 */
      KInventory::~KInventory(this_00,in_stack_ffffffd8);
    }
  }
                    /* try { // try from 0807a368 to 0807a36c has its CatchHandler @ 0807a3db */
  KLinkArray::~KLinkArray(&this->m_UseIdx,in_stack_ffffffd8);
                    /* try { // try from 0807a376 to 0807a37a has its CatchHandler @ 0807a3d7 */
  KLinkArray::~KLinkArray(&this->m_FreeIdx,in_stack_ffffffd8);
                    /* try { // try from 0807a38b to 0807a38f has its CatchHandler @ 0807a3d3 */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&(this->m_mapExtSuiteCount)._M_t,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)
             (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_parent);
  return;
}

// ============================================================================
// KItemList::KItemList
// Address : 0x0807a3f0  |  Size: 397 bytes
// Symbol  : _ZN9KItemListC1Ev
// ============================================================================
/* DWARF original prototype: void KItemList(KItemList * this) */

void __thiscall KItemList::KItemList(KItemList *this)

{
  PlayerItem *pPVar1;
  _Rb_tree_node_base *p_Var2;
  KInventory *this_00;
  int iVar3;
  
  pPVar1 = this->m_Items;
  do {
    pPVar1->nItemPrice = -1;
    pPVar1 = pPVar1 + 1;
  } while (pPVar1 != this->m_sBackItems);
  pPVar1 = this->m_sBackItems;
  do {
    pPVar1->nItemPrice = -1;
    pPVar1 = pPVar1 + 1;
  } while (pPVar1 != (PlayerItem *)this->m_anExtActived);
  iVar3 = 0xd;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_node_count = 0;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_FreeIdx).m_nCount = 0;
  (this->m_FreeIdx).m_nSize = 0;
  p_Var2 = &(this->m_mapExtSuiteCount)._M_t._M_impl._M_header;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_left = p_Var2;
  (this->m_mapExtSuiteCount)._M_t._M_impl._M_header._M_right = p_Var2;
  (this->m_FreeIdx).pNode = (KLinkNode *)0x0;
  (this->m_UseIdx).pNode = (KLinkNode *)0x0;
  this_00 = this->m_Room;
  (this->m_UseIdx).m_nCount = 0;
  (this->m_UseIdx).m_nSize = 0;
  do {
                    /* try { // try from 0807a4d3 to 0807a4d7 has its CatchHandler @ 0807a518 */
    KInventory::KInventory(this_00);
    this_00 = this_00 + 1;
    iVar3 = iVar3 + -1;
  } while (iVar3 != -2);
  this->m_PlayerIdx = 0;
  this->m_nListCurIdx = 0;
  this->m_Hand = 0;
  this->m_nBackHand = 0;
  this->m_nGoldEquipSuiteID = -1;
  return;
}

// ============================================================================
// KItemList::CheckPassWord
// Address : 0x0807a580  |  Size: 497 bytes
// Symbol  : _ZN9KItemList13CheckPassWordEm
// ============================================================================
/* DWARF original prototype: BOOL CheckPassWord(KItemList * this, DWORD dwPassWord) */

BOOL __thiscall KItemList::CheckPassWord(KItemList *this,DWORD dwPassWord)

{
  DWORD DVar1;
  time_t tVar2;
  uint uVar3;
  undefined1 local_19;
  ushort local_18;
  undefined2 local_16;
  void *local_14;
  
                    /* Unresolved local var: UINT uValue@[???]
                       Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
  if (this->m_PlayerIdx < 1) {
    return 0;
  }
  DVar1 = KPlayerTask::GetSaveVal(&::::Player[this->m_PlayerIdx].m_cTask,0x9ce);
  local_14 = (void *)0x0;
  local_19 = 0x86;
  local_18 = 8;
  if (DVar1 < 0xb) {
    if (this->m_dwPassword == dwPassWord) {
LAB_0807a6ca:
      KPlayerTask::SetSaveVal(&::::Player[this->m_PlayerIdx].m_cTask,0x9ce,0);
      if (local_14 == (void *)0x0) {
        return 1;
      }
      operator_delete__(local_14);
      return 1;
    }
    uVar3 = DVar1 + 1;
    if (uVar3 < 0xb) {
      KPlayerTask::SetSaveVal(&::::Player[this->m_PlayerIdx].m_cTask,0x9ce,uVar3);
      local_16 = 0x35;
      local_14 = (void *)uVar3;
    }
    else {
      DVar1 = time((time_t *)0x0);
                    /* try { // try from 0807a622 to 0807a745 has its CatchHandler @ 0807a758 */
      KPlayerTask::SetSaveVal(&::::Player[this->m_PlayerIdx].m_cTask,0x9ce,DVar1);
      local_16 = 0x34;
      local_14 = (void *)0xa8c0;
    }
  }
  else {
                    /* Unresolved local var: int nLeftTime@[???] */
    tVar2 = time((time_t *)0x0);
    uVar3 = (DVar1 + 0xa8c0) - tVar2;
    if ((int)uVar3 < 1) {
      if (this->m_dwPassword == dwPassWord) goto LAB_0807a6ca;
      KPlayerTask::SetSaveVal(&::::Player[this->m_PlayerIdx].m_cTask,0x9ce,1);
      local_16 = 0x35;
      local_14 = (void *)0x1;
    }
    else {
      local_16 = 0x34;
      local_14 = (void *)uVar3;
    }
  }
  KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_19,local_18 + 1);
  return 0;
}

// ============================================================================
// KItemList::PlayerUnlock
// Address : 0x0807a780  |  Size: 148 bytes
// Symbol  : _ZN9KItemList12PlayerUnlockEm
// ============================================================================
/* DWARF original prototype: BOOL PlayerUnlock(KItemList * this, DWORD dwPassword) */

BOOL __thiscall KItemList::PlayerUnlock(KItemList *this,DWORD dwPassword)

{
  BOOL BVar1;
  
  if (this->m_nSetPassword == 0) {
    SyncBoxParam(this,4,1);
    return 0;
  }
  BVar1 = CheckPassWord(this,dwPassword);
  if (BVar1 == 0) {
    SyncBoxParam(this,4,2);
    return 0;
  }
  this->m_nLockFlag = 0;
  SyncBoxParam(this,4,0);
  return 1;
}

// ============================================================================
// KItemList::PlayerChangePassword
// Address : 0x0807a820  |  Size: 209 bytes
// Symbol  : _ZN9KItemList20PlayerChangePasswordEmm
// ============================================================================
/* DWARF original prototype: BOOL PlayerChangePassword(KItemList * this, DWORD dwOldPassword, DWORD
   dwNewPassword) */

BOOL __thiscall
KItemList::PlayerChangePassword(KItemList *this,DWORD dwOldPassword,DWORD dwNewPassword)

{
  BOOL BVar1;
  
  if ((this->m_Room[7].m_nGainFlag == 0) || (this->m_nSetPassword == 0)) {
    SyncBoxParam(this,2,1);
    return 0;
  }
  BVar1 = CheckPassWord(this,dwOldPassword);
  if (BVar1 == 0) {
    SyncBoxParam(this,2,2);
    return 0;
  }
  this->m_dwPassword = dwNewPassword;
  SyncBoxParam(this,2,0);
  WriteLog((KItemList *)::::L_ItemList_11,::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name);
  return 1;
}

// ============================================================================
// KItemList::PlayerCanclePassword
// Address : 0x0807a900  |  Size: 224 bytes
// Symbol  : _ZN9KItemList20PlayerCanclePasswordEm
// ============================================================================
/* DWARF original prototype: BOOL PlayerCanclePassword(KItemList * this, DWORD dwPassword) */

BOOL __thiscall KItemList::PlayerCanclePassword(KItemList *this,DWORD dwPassword)

{
  BOOL BVar1;
  
  if (this->m_nSetPassword == 0) {
    SyncBoxParam(this,1,1);
    return 0;
  }
  BVar1 = CheckPassWord(this,dwPassword);
  if (BVar1 == 0) {
    SyncBoxParam(this,1,2);
    return 0;
  }
  this->m_dwPassword = 0;
  this->m_nSetPassword = 0;
  this->m_nLockFlag = 0;
  SyncBoxParam(this,1,0);
  WriteLog((KItemList *)::::L_ItemList_9,::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name);
  return 1;
}

// ============================================================================
// KItemList::DeactivateEquip
// Address : 0x0807a9e0  |  Size: 1132 bytes
// Symbol  : _ZN9KItemList15DeactivateEquipEiiPSt6vectorI13KITEM_CONSUMESaIS1_EE
// ============================================================================
/* DWARF original prototype: void DeactivateEquip(KItemList * this, int nIdx, int nEquipPlace,
   vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> * pItems) */

void __thiscall
KItemList::DeactivateEquip
          (KItemList *this,int nIdx,int nEquipPlace,
          vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> *pItems)

{
  KITEM_CONSUME **ppKVar1;
  int nNpcIdx_00;
  uint uVar2;
  __normal_iterator<KITEM_CONSUME*,std::vector<KITEM_CONSUME,_std::allocator<KITEM_CONSUME>_>_>
  __position;
  int iVar3;
  BOOL BVar4;
  KBASICPROP_EQUIP_PLATINA *pKVar5;
  KNpc *pKVar6;
  KItem *pItem;
  int nNpcIdx;
  undefined1 local_2e;
  DWORD local_2d;
  int local_29;
  int local_25;
  undefined1 local_21;
  undefined2 local_20;
  undefined2 local_1e;
  DWORD local_1c;
  KITEM_CONSUME local_18;
  
                    /* Unresolved local var: KItem * pItem@[???] */
  pItem = ::::Item + nIdx;
  nNpcIdx_00 = ::::Player[this->m_PlayerIdx].m_nIndex;
  CheckExtEquipSuite(this,pItem,0);
  if ((this->m_nGoldEquipSuiteID == -1) || (nEquipPlace - 10U < 5)) {
                    /* Unresolved local var: int nActive@[???] */
    iVar3 = GetEquipEnhance(this,nEquipPlace,0);
    if ((nEquipPlace != 10) || (::::Npc[nNpcIdx_00].m_bRideHorse != 0)) {
      KItem::RemoveBaseAttribFromNPC(pItem,::::Npc + nNpcIdx_00);
    }
    KItem::RemoveMagicAttribFromNPC(pItem,::::Npc + nNpcIdx_00,iVar3);
    InfectionNextEquip(this,nEquipPlace,0);
  }
  else {
    UnEquipMagicForSuite(this,::::Npc + nNpcIdx_00,nEquipPlace,nIdx);
  }
  BVar4 = KNpc::IsFeatureChanged(::::Npc + nNpcIdx_00);
  pKVar6 = ::::Npc;
  if (BVar4 == 0) {
    switch(nEquipPlace) {
    case 0:
      iVar3 = KItemChangeRes::GetHelmRes(&::::g_ItemChangeRes,0,0);
      pKVar6[nNpcIdx_00].m_Feature.m_nHelmType = iVar3;
      break;
    case 1:
      iVar3 = KItemChangeRes::GetArmorRes(&::::g_ItemChangeRes,0,0);
      pKVar6[nNpcIdx_00].m_Feature.m_nArmorType = iVar3;
      break;
    default:
      goto switchD_0807aad0_caseD_2;
    case 3:
      iVar3 = KItemChangeRes::GetWeaponRes(&::::g_ItemChangeRes,0,0,0);
      pKVar6[nNpcIdx_00].m_Feature.m_nWeaponType = iVar3;
      break;
    case 10:
      ::::Npc[nNpcIdx_00].m_Feature.m_nHorseType = -1;
      goto LAB_0807ab60;
    case 0xc:
      ::::Npc[nNpcIdx_00].m_Feature.m_nMantleType = -1;
    }
  }
  else {
switchD_0807aad0_caseD_2:
    if (nEquipPlace == 10) {
LAB_0807ab60:
      KNpc::SetRideHorse(::::Npc + nNpcIdx_00,0);
      iVar3 = (pItem->m_CommonAttrib).nItemQuality;
      goto joined_r0x0807ab7a;
    }
  }
  if ((nEquipPlace == 0xb) && ((pItem->m_CommonAttrib).nDetailType == 0xb)) {
                    /* Unresolved local var: int nLeftUsingTimes@[???] */
    pKVar6 = ::::Npc + nNpcIdx_00;
    if (((pKVar6->m_Feature).m_eFeatureState == feature_state_disguise) &&
       (((pKVar6->m_Feature).m_eFeaturePriority == feature_prior_disguise_mask &&
        ((pKVar6->m_Feature).m_eAvailableTimeType == state_time_normal)))) {
      KNpc::RestoreFeature(pKVar6,0);
    }
    uVar2 = pItem->m_nCurrentDur;
    if ((int)uVar2 < 2) {
      if (uVar2 < 2) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
        if (pItems != (vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> *)0x0) {
                    /* Unresolved local var: KITEM_CONSUME sConsume@[???] */
          local_18.nMode = 5;
          local_18.nItemIdx = nIdx;
          __position._M_current =
               (pItems->super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>)._M_impl.
               _M_finish;
          if (__position._M_current ==
              (pItems->super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>)._M_impl.
              _M_end_of_storage) {
            std::vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>::_M_insert_aux
                      (pItems,__position,&local_18);
          }
          else {
            if (__position._M_current != (KITEM_CONSUME *)0x0) {
              (__position._M_current)->nMode = 5;
              (__position._M_current)->nItemIdx = nIdx;
            }
            ppKVar1 = &(pItems->super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>).
                       _M_impl._M_finish;
            *ppKVar1 = *ppKVar1 + 1;
          }
        }
        local_21 = 0x86;
        local_1c = pItem->m_dwID;
        local_1e = 0x2a;
        local_20 = 8;
                    /* try { // try from 0807add7 to 0807addb has its CatchHandler @ 0807ae33 */
        KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_21,9);
        local_1c = 0;
      }
    }
    else {
                    /* Unresolved local var: ITEM_DURABILITY_CHANGE sIDC@[???] */
      iVar3 = uVar2 - 1;
      pItem->m_nCurrentDur = iVar3;
      if (0xffff < iVar3) {
        iVar3 = 0xffff;
      }
      pItem->m_nCurrentDur = iVar3;
      local_2e = 0x9b;
      local_2d = pItem->m_dwID;
      local_29 = pItem->m_nMaxDurability;
      local_25 = pItem->m_nCurrentDur;
      KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_2e,0xd);
    }
  }
  iVar3 = (pItem->m_CommonAttrib).nItemQuality;
joined_r0x0807ab7a:
                    /* Unresolved local var: KLibOfBPT * pBPT@[???]
                       Unresolved local var: KBASICPROP_EQUIP_PLATINA * pProp@[???] */
  if ((iVar3 == 4) &&
     (pKVar5 = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                         ((pItem->m_CommonAttrib).nRecordIndex,
                          ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.
                          m_BPTPlatinaEquip.super_KBasicPropertyTable.m_nNumOfEntries,
                          ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.
                          m_BPTPlatinaEquip.super_KBasicPropertyTable.m_pBuf),
     pKVar5 != (KBASICPROP_EQUIP_PLATINA *)0x0)) {
    if (0 < pKVar5->nSkillID1) {
      UnequipPlatinaSkill(this,pKVar5->nSkillID1,nNpcIdx_00);
    }
    if (0 < pKVar5->nSkillID2) {
      UnequipPlatinaSkill(this,pKVar5->nSkillID2,nNpcIdx_00);
    }
  }
  if (nEquipPlace == 3) {
    KPlayer::SetNpcDamageAttrib(::::Player + this->m_PlayerIdx);
    return;
  }
  return;
}

// ============================================================================
// KItemList::ConfirmDeactivation
// Address : 0x0807ae50  |  Size: 99 bytes
// Symbol  : _ZN9KItemList19ConfirmDeactivationEPSt6vectorI13KITEM_CONSUMESaIS1_EE
// ============================================================================
/* DWARF original prototype: void ConfirmDeactivation(KItemList * this,
   vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> * pItems) */

void __thiscall
KItemList::ConfirmDeactivation
          (KItemList *this,vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> *pItems)

{
  int nIdx;
  BOOL BVar1;
  
                    /* Unresolved local var: int nMantleIndex@[???] */
  nIdx = this->m_EquipItem[0xc].nItemIndex;
  if ((0 < nIdx) && (this->m_EquipItem[0xc].bActive != 0)) {
    BVar1 = CanEquip(this,nIdx,0xc);
    if (BVar1 == 0) {
      DeactivateEquip(this,nIdx,0xc,pItems);
      this->m_EquipItem[0xc].bActive = 0;
    }
  }
  return;
}

// ============================================================================
// KItemList::Unequip
// Address : 0x0807aec0  |  Size: 149 bytes
// Symbol  : _ZN9KItemList7UnequipEiiPSt6vectorI13KITEM_CONSUMESaIS1_EE
// ============================================================================
/* DWARF original prototype: BOOL Unequip(KItemList * this, int nIdx, int nPos,
   vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> * pItems) */

BOOL __thiscall
KItemList::Unequip(KItemList *this,int nIdx,int nPos,
                  vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> *pItems)

{
                    /* Unresolved local var: int nEquipPlace@[???] */
  if ((0 < nIdx) && (0 < this->m_PlayerIdx)) {
    if (nPos < 1) {
      nPos = 0;
      do {
        if (nIdx == this->m_EquipItem[nPos].nItemIndex) goto LAB_0807af02;
        nPos = nPos + 1;
      } while (nPos != 0xf);
    }
    else if (nIdx == this->m_EquipItem[nPos].nItemIndex) {
LAB_0807af02:
      if (this->m_EquipItem[nPos].bActive != 0) {
        DeactivateEquip(this,nIdx,nPos,pItems);
        this->m_EquipItem[nPos].bActive = 0;
      }
      this->m_EquipItem[nPos].nItemIndex = 0;
      ConfirmDeactivation(this,pItems);
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::Remove
// Address : 0x0807af60  |  Size: 1194 bytes
// Symbol  : _ZN9KItemList6RemoveEi
// ============================================================================
/* DWARF original prototype: BOOL Remove(KItemList * this, int nGameIdx) */

BOOL __thiscall KItemList::Remove(KItemList *this,int nGameIdx)

{
  int iVar1;
  int iVar2;
  int iVar3;
  BOOL BVar4;
  KItem *pKVar5;
  undefined1 local_15;
  DWORD local_14;
  
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nBelongPlayerIdx@[???]
                       Unresolved local var: ITEM_REMOVE_SYNC sRemove@[???] */
  if ((nGameIdx < 1) || (iVar3 = FindSame(this,nGameIdx), iVar3 == 0)) {
switchD_0807b086_caseD_0:
    BVar4 = 0;
  }
  else {
    pKVar5 = ::::Item + nGameIdx;
    iVar1 = this->m_PlayerIdx;
    iVar2 = pKVar5->m_nBelong;
    if (iVar2 != iVar1) {
      iVar3 = 0;
      if (iVar2 - 1U < 0x4af) {
        iVar3 = iVar2 * 0x28844;
      }
      KSG_LogFile::printf_t
                (&::::g_SysAlarmLogFile,::::L_ItemList_2,::::Player[iVar1].m_AccountName,
                 ::::Player[iVar1].m_PlayerName,(pKVar5->m_CommonAttrib).szItemName,
                 (pKVar5->m_CommonAttrib).nItemGenre,(pKVar5->m_CommonAttrib).nDetailType,
                 (pKVar5->m_CommonAttrib).nParticularType,(pKVar5->m_CommonAttrib).nLevel,
                 (pKVar5->m_CommonAttrib).nSeries,::::Player->m_AccountName + iVar3,
                 ::::Player->m_PlayerName + iVar3);
      return 0;
    }
    local_15 = 0x60;
    local_14 = pKVar5->m_dwID;
    switch(this->m_Items[iVar3].nPlace) {
    default:
      goto switchD_0807b086_caseD_0;
    case 1:
      this->m_Hand = 0;
      break;
    case 2:
      Unequip(this,this->m_Items[iVar3].nIdx,-1,
              (vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> *)0x0);
      break;
    case 3:
      iVar1 = this->m_Items[iVar3].nIdx;
      KInventory::PickUpItem
                (this->m_Room,nGameIdx,this->m_Items[iVar3].nX,this->m_Items[iVar3].nY,
                 ::::Item[iVar1].m_CommonAttrib.nWidth,::::Item[iVar1].m_CommonAttrib.nHeight);
      break;
    case 4:
      iVar1 = this->m_Items[iVar3].nIdx;
      KInventory::PickUpItem
                (this->m_Room + 1,nGameIdx,this->m_Items[iVar3].nX,this->m_Items[iVar3].nY,
                 ::::Item[iVar1].m_CommonAttrib.nWidth,::::Item[iVar1].m_CommonAttrib.nHeight);
      break;
    case 5:
      iVar1 = this->m_Items[iVar3].nIdx;
      KInventory::PickUpItem
                (this->m_Room + 2,nGameIdx,this->m_Items[iVar3].nX,this->m_Items[iVar3].nY,
                 ::::Item[iVar1].m_CommonAttrib.nWidth,::::Item[iVar1].m_CommonAttrib.nHeight);
      break;
    case 7:
      iVar1 = this->m_Items[iVar3].nIdx;
      KInventory::PickUpItem
                (this->m_Room + 5,nGameIdx,this->m_Items[iVar3].nX,this->m_Items[iVar3].nY,
                 ::::Item[iVar1].m_CommonAttrib.nWidth,::::Item[iVar1].m_CommonAttrib.nHeight);
      break;
    case 9:
      iVar1 = this->m_Items[iVar3].nIdx;
      KInventory::PickUpItem
                (this->m_Room + 7,nGameIdx,this->m_Items[iVar3].nX,this->m_Items[iVar3].nY,
                 ::::Item[iVar1].m_CommonAttrib.nWidth,::::Item[iVar1].m_CommonAttrib.nHeight);
      break;
    case 10:
      iVar1 = this->m_Items[iVar3].nIdx;
      KInventory::PickUpItem
                (this->m_Room + 8,nGameIdx,this->m_Items[iVar3].nX,this->m_Items[iVar3].nY,
                 ::::Item[iVar1].m_CommonAttrib.nWidth,::::Item[iVar1].m_CommonAttrib.nHeight);
      break;
    case 0xb:
      iVar1 = this->m_Items[iVar3].nIdx;
      KInventory::PickUpItem
                (this->m_Room + 9,nGameIdx,this->m_Items[iVar3].nX,this->m_Items[iVar3].nY,
                 ::::Item[iVar1].m_CommonAttrib.nWidth,::::Item[iVar1].m_CommonAttrib.nHeight);
      break;
    case 0x17:
      iVar1 = this->m_Items[iVar3].nIdx;
      KInventory::PickUpItem
                (this->m_Room + 0xe,nGameIdx,this->m_Items[iVar3].nX,this->m_Items[iVar3].nY,
                 ::::Item[iVar1].m_CommonAttrib.nWidth,::::Item[iVar1].m_CommonAttrib.nHeight);
    }
    this->m_Items[iVar3].nIdx = 0;
    this->m_Items[iVar3].nPlace = 0;
    this->m_Items[iVar3].nX = 0;
    this->m_Items[iVar3].nY = 0;
    this->m_Items[iVar3].nItemPrice = -1;
    KLinkArray::Insert(&this->m_FreeIdx,iVar3);
    KLinkArray::Remove(&this->m_UseIdx,iVar3);
    ::::Item[nGameIdx].m_nBelong = 0;
    KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_15,5);
    BVar4 = 1;
  }
  return BVar4;
}

// ============================================================================
// KItemList::SetItemCount
// Address : 0x0807b410  |  Size: 262 bytes
// Symbol  : _ZN9KItemList12SetItemCountEii
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL SetItemCount(KItemList * this, int nItemGameIdx, int nCount) */

BOOL __thiscall KItemList::SetItemCount(KItemList *this,int nItemGameIdx,int nCount)

{
  int iVar1;
  BOOL BVar2;
  undefined1 local_19;
  DWORD local_18;
  int local_14;
  
  if ((0 < nItemGameIdx) && (nItemGameIdx < ::::g_GlobalSetting.m_nMaxItemCount)) {
    if ((::::Item[nItemGameIdx].m_CommonAttrib.bStack != 0) && (-1 < nCount)) {
      iVar1 = ::::Item[nItemGameIdx].m_nMaxDurability;
      if (iVar1 < 1) {
        iVar1 = 1;
      }
      if (nCount <= iVar1) {
        if (0 < nCount) {
                    /* Unresolved local var: BOOL bOK@[???]
                       Unresolved local var: ITEM_COUNT_SYNC sCountSync@[???]
                       Unresolved local var: int nMaxCount@[???] */
          iVar1 = nCount;
          if (0xffff < nCount) {
            iVar1 = 0xffff;
          }
          ::::Item[nItemGameIdx].m_nCurrentDur = iVar1;
          local_19 = 0xa8;
          local_14 = nCount;
          local_18 = ::::Item[nItemGameIdx].m_dwID;
          KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_19,9);
          return 1;
        }
        BVar2 = Remove(this,nItemGameIdx);
        if (BVar2 != 0) {
          KItemSet::Remove(&::::ItemSet,nItemGameIdx,this->m_PlayerIdx,enumItemCMode_ErrorLost_Stack
                           ,1);
          return 1;
        }
      }
    }
  }
  return 0;
}

// ============================================================================
// KItemList::ConsumeItem
// Address : 0x0807b520  |  Size: 530 bytes
// Symbol  : _ZN9KItemList11ConsumeItemEiiii13ITEM_POSITIONi
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL ConsumeItem(KItemList * this, int nGenre, int nDetailType, int
   nParticular, int nLevel, ITEM_POSITION pos, int nConsumeNum) */

BOOL __thiscall
KItemList::ConsumeItem
          (KItemList *this,int nGenre,int nDetailType,int nParticular,int nLevel,ITEM_POSITION pos,
          int nConsumeNum)

{
  KLinkNode *pKVar1;
  int nItemGameIdx;
  BOOL BVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  bool bVar6;
  int nLeftConsumeNum;
  int nPrevIdx;
  
                    /* Unresolved local var: int nIdx@[???] */
  iVar4 = 0;
  nLeftConsumeNum = nConsumeNum;
  do {
    if ((this->m_UseIdx).m_nSize <= iVar4) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar4 = pKVar1[iVar4].nNext;
    if (iVar4 == 0) {
      return 0;
    }
                    /* Unresolved local var: int nGameIdx@[???] */
    nItemGameIdx = this->m_Items[iVar4].nIdx;
    if ((((((nGenre < 0) || (nGenre == ::::Item[nItemGameIdx].m_CommonAttrib.nItemGenre)) &&
          ((nDetailType < 0 || (nDetailType == ::::Item[nItemGameIdx].m_CommonAttrib.nDetailType))))
         && ((nParticular < 0 ||
             (nParticular == ::::Item[nItemGameIdx].m_CommonAttrib.nParticularType)))) &&
        ((nLevel < 0 || (nLevel == ::::Item[nItemGameIdx].m_CommonAttrib.nLevel)))) &&
       (((int)pos < 0 || (pos == this->m_Items[iVar4].nPlace)))) {
                    /* Unresolved local var: int nCurItemCount@[???] */
      bVar6 = ::::Item[nItemGameIdx].m_CommonAttrib.bStack == 0;
                    /* Unresolved local var: int nCount@[???] */
      if ((bVar6) || (iVar5 = ::::Item[nItemGameIdx].m_nCurrentDur, iVar5 < 1)) {
LAB_0807b64f:
        iVar5 = 1;
      }
      else {
        iVar3 = ::::Item[nItemGameIdx].m_nMaxDurability;
        if (iVar3 < 1) {
          iVar3 = 1;
        }
        if (iVar3 < iVar5) goto LAB_0807b64f;
      }
      if (nLeftConsumeNum < iVar5) {
                    /* Unresolved local var: int nCount@[???] */
        if ((bVar6) || (iVar5 = ::::Item[nItemGameIdx].m_nCurrentDur, iVar5 < 1)) {
LAB_0807b6c0:
          iVar5 = 1;
        }
        else {
          iVar3 = ::::Item[nItemGameIdx].m_nMaxDurability;
          if (iVar3 < 1) {
            iVar3 = 1;
          }
          if (iVar3 < iVar5) goto LAB_0807b6c0;
        }
        BVar2 = SetItemCount(this,nItemGameIdx,iVar5 - nLeftConsumeNum);
        if (BVar2 != 0) {
          return 1;
        }
      }
      else {
        if (((iVar4 < 0) || ((this->m_UseIdx).m_nSize <= iVar4)) || (pKVar1 == (KLinkNode *)0x0)) {
          nPrevIdx = 0;
        }
        else {
          nPrevIdx = pKVar1[iVar4].nPrev;
        }
        BVar2 = Remove(this,nItemGameIdx);
        if (BVar2 != 0) {
          KItemSet::Remove(&::::ItemSet,nItemGameIdx,this->m_PlayerIdx,enumItemCMode_Consume,1);
          nLeftConsumeNum = nLeftConsumeNum - iVar5;
          iVar4 = nPrevIdx;
        }
      }
      if (nLeftConsumeNum == 0) {
        return 1;
      }
    }
    if (iVar4 < 0) {
      return 0;
    }
  } while( true );
}

// ============================================================================
// KItemList::PayCoin
// Address : 0x0807b740  |  Size: 102 bytes
// Symbol  : _ZN9KItemList7PayCoinEi
// ============================================================================
/* DWARF original prototype: BOOL PayCoin(KItemList * this, int nPayNum) */

BOOL __thiscall KItemList::PayCoin(KItemList *this,int nPayNum)

{
  int iVar1;
  BOOL BVar2;
  
  iVar1 = GetEquipmentCoin(this);
  BVar2 = 0;
  if (nPayNum <= iVar1) {
    BVar2 = ConsumeItem(this,::::g_GlobalSetting.nCoinParam[0],::::g_GlobalSetting.nCoinParam[1],
                        ::::g_GlobalSetting.nCoinParam[2],::::g_GlobalSetting.nCoinParam[3],
                        pos_equiproom,nPayNum);
  }
  return BVar2;
}

// ============================================================================
// KItemList::ConsumeItem_SameGDPLSQ
// Address : 0x0807b7b0  |  Size: 646 bytes
// Symbol  : _ZN9KItemList22ConsumeItem_SameGDPLSQEiiiiii13ITEM_POSITIONi
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL ConsumeItem_SameGDPLSQ(KItemList * this, int nGenre, int
   nDetailType, int nParticular, int nLevel, int nSeries, int nQuality, ITEM_POSITION pos, int
   nConsumeNum) */

BOOL __thiscall
KItemList::ConsumeItem_SameGDPLSQ
          (KItemList *this,int nGenre,int nDetailType,int nParticular,int nLevel,int nSeries,
          int nQuality,ITEM_POSITION pos,int nConsumeNum)

{
  KLinkNode *pKVar1;
  int nItemGameIdx;
  BOOL BVar2;
  int iVar3;
  int iVar4;
  bool bVar5;
  int nLeftConsumeNum;
  int nCurItemCount;
  
                    /* Unresolved local var: int nIdx@[???] */
  iVar3 = 0;
  nLeftConsumeNum = nConsumeNum;
  do {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return 0;
    }
    nItemGameIdx = this->m_Items[iVar3].nIdx;
    if ((nQuality == 1) || (nQuality == 4)) {
      if (((nQuality == ::::Item[nItemGameIdx].m_CommonAttrib.nItemQuality) &&
          ((nDetailType < 0 ||
           (::::Item[nItemGameIdx].m_CommonAttrib.nRecordIndex == nDetailType + -1)))) &&
         ((nQuality != 4 ||
          ((nLevel < 0 || ((uint)::::Item[nItemGameIdx].m_arybtExParam[0] == nLevel))))))
      goto LAB_0807b87f;
    }
    else {
                    /* Unresolved local var: int nGameIdx@[???] */
      if (((((nSeries < 0) || (nSeries == ::::Item[nItemGameIdx].m_CommonAttrib.nSeries)) &&
           ((nLevel < 0 || (nLevel == ::::Item[nItemGameIdx].m_CommonAttrib.nLevel)))) &&
          ((nParticular < 0 ||
           (nParticular == ::::Item[nItemGameIdx].m_CommonAttrib.nParticularType)))) &&
         (((nDetailType < 0 || (nDetailType == ::::Item[nItemGameIdx].m_CommonAttrib.nDetailType))
          && (::::Item[nItemGameIdx].m_CommonAttrib.nItemGenre == nGenre)))) {
LAB_0807b87f:
        if (((int)pos < 0) || (pos == this->m_Items[iVar3].nPlace)) {
          bVar5 = ::::Item[nItemGameIdx].m_CommonAttrib.bStack == 0;
                    /* Unresolved local var: int nCount@[???] */
          if ((bVar5) || (nCurItemCount = ::::Item[nItemGameIdx].m_nCurrentDur, nCurItemCount < 1))
          {
LAB_0807b998:
            nCurItemCount = 1;
          }
          else {
            iVar4 = ::::Item[nItemGameIdx].m_nMaxDurability;
            if (iVar4 < 1) {
              iVar4 = 1;
            }
            if (iVar4 < nCurItemCount) goto LAB_0807b998;
          }
          if (nLeftConsumeNum < nCurItemCount) {
                    /* Unresolved local var: int nCount@[???] */
            if ((!bVar5) && (iVar3 = ::::Item[nItemGameIdx].m_nCurrentDur, 0 < iVar3)) {
              iVar4 = ::::Item[nItemGameIdx].m_nMaxDurability;
              if (iVar4 < 1) {
                iVar4 = 1;
              }
              if (iVar3 <= iVar4) goto LAB_0807ba0f;
            }
            iVar3 = 1;
LAB_0807ba0f:
            SetItemCount(this,nItemGameIdx,iVar3 - nLeftConsumeNum);
            return 1;
          }
                    /* Unresolved local var: int nPrevIdx@[???] */
          if (((iVar3 < 0) || ((this->m_UseIdx).m_nSize <= iVar3)) || (pKVar1 == (KLinkNode *)0x0))
          {
            iVar4 = 0;
          }
          else {
            iVar4 = pKVar1[iVar3].nPrev;
          }
          BVar2 = Remove(this,nItemGameIdx);
          if (BVar2 != 0) {
            KItemSet::Remove(&::::ItemSet,nItemGameIdx,0,enumItemCMode_Normal,1);
            nLeftConsumeNum = nLeftConsumeNum - nCurItemCount;
            iVar3 = iVar4;
          }
          if (nLeftConsumeNum == 0) {
            return 1;
          }
        }
      }
    }
    if (iVar3 < 0) {
      return 0;
    }
  } while( true );
}

// ============================================================================
// KItemList::StackItem
// Address : 0x0807ba40  |  Size: 623 bytes
// Symbol  : _ZN9KItemList9StackItemEii
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL StackItem(KItemList * this, int nItemIdxToStack, int
   nItemIdxStackWith) */

BOOL __thiscall KItemList::StackItem(KItemList *this,int nItemIdxToStack,int nItemIdxStackWith)

{
  BOOL BVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int nCount;
  int local_1c;
  int local_18;
  
  if (nItemIdxToStack < 1) {
    return 0;
  }
  if (::::g_GlobalSetting.m_nMaxItemCount <= nItemIdxToStack) {
    return 0;
  }
  if (nItemIdxStackWith < 1) {
    return 0;
  }
  if (::::g_GlobalSetting.m_nMaxItemCount <= nItemIdxStackWith) {
    return 0;
  }
  if (::::Item[nItemIdxToStack].m_CommonAttrib.bStack == 0) {
    return 0;
  }
  if (::::Item[nItemIdxStackWith].m_CommonAttrib.bStack == 0) {
    return 0;
  }
  BVar1 = KItem::IsSameForStackWith(::::Item + nItemIdxToStack,::::Item + nItemIdxStackWith);
  if (BVar1 == 0) {
    return 0;
  }
  iVar2 = FindSame(this,nItemIdxToStack);
  if (iVar2 < 1) {
    return 0;
  }
                    /* Unresolved local var: int nCount@[???] */
  if ((::::Item[nItemIdxToStack].m_CommonAttrib.bStack == 0) ||
     (local_1c = ::::Item[nItemIdxToStack].m_nCurrentDur, local_1c < 1)) {
    nCount = ::::Item[nItemIdxToStack].m_nMaxDurability;
LAB_0807bb00:
    local_1c = 1;
  }
  else {
    nCount = ::::Item[nItemIdxToStack].m_nMaxDurability;
    iVar4 = nCount;
    if (nCount < 1) {
      iVar4 = 1;
    }
    if (iVar4 < local_1c) goto LAB_0807bb00;
  }
                    /* Unresolved local var: int nCount@[???] */
  if ((::::Item[nItemIdxStackWith].m_CommonAttrib.bStack == 0) ||
     (local_18 = ::::Item[nItemIdxStackWith].m_nCurrentDur, local_18 < 1)) {
    iVar4 = ::::Item[nItemIdxStackWith].m_nMaxDurability;
  }
  else {
    iVar4 = ::::Item[nItemIdxStackWith].m_nMaxDurability;
    iVar3 = iVar4;
    if (iVar4 < 1) {
      iVar3 = 1;
    }
    if (local_18 <= iVar3) goto LAB_0807bb45;
  }
  local_18 = 1;
LAB_0807bb45:
                    /* Unresolved local var: int nMaxCount@[???] */
  if (nCount < 1) {
    nCount = 1;
  }
  if (iVar4 < 1) {
    iVar4 = 1;
  }
  if ((nCount == iVar4) &&
     (((this->m_nSetPassword == 0 || (this->m_nLockFlag == 0)) ||
      (((iVar2 = this->m_Items[iVar2].nPlace, iVar2 != 2 &&
        (((iVar2 != 4 && (iVar2 != 9)) && (iVar2 != 10)))) && (iVar2 != 0xb)))))) {
    local_18 = local_18 + local_1c;
    if (nCount < local_18) {
      BVar1 = SetItemCount(this,nItemIdxStackWith,local_18 - nCount);
      if (BVar1 != 0) {
        BVar1 = SetItemCount(this,nItemIdxToStack,nCount);
        return (uint)(BVar1 != 0);
      }
    }
    else {
      Remove(this,nItemIdxStackWith);
      BVar1 = KItemSet::Remove(&::::ItemSet,nItemIdxStackWith,this->m_PlayerIdx,enumItemCMode_Stack,
                               1);
      if (BVar1 != 0) {
        BVar1 = SetItemCount(this,nItemIdxToStack,local_18);
        return (uint)(BVar1 != 0);
      }
    }
  }
                    /* Unresolved local var: int nListIdx@[???]
                       Unresolved local var: int nItemToStackCount@[???]
                       Unresolved local var: int nItemStackWithCount@[???]
                       Unresolved local var: int nItemToStackCount_Max@[???]
                       Unresolved local var: int nItemStackWithCount_Max@[???]
                       Unresolved local var: int nTotalItemCount@[???]
                       Unresolved local var: int nMaxStackCount@[???] */
  return 0;
}

// ============================================================================
// KItemList::AutoStackInRoom
// Address : 0x0807bcb0  |  Size: 325 bytes
// Symbol  : _ZN9KItemList15AutoStackInRoomE14INVENTORY_ROOMii
// ============================================================================
/* DWARF original prototype: int AutoStackInRoom(KItemList * this, INVENTORY_ROOM eRoom, int
   nItemGameIdx, BOOL bAutoStack) */

int __thiscall
KItemList::AutoStackInRoom(KItemList *this,INVENTORY_ROOM eRoom,int nItemGameIdx,BOOL bAutoStack)

{
  BOOL nItemGameIdx_00;
  BOOL BVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: POINT ptFreePos@[???] */
  if (((room_partnerbag < eRoom) || (nItemGameIdx < 1)) ||
     (::::g_GlobalSetting.m_nMaxItemCount <= nItemGameIdx)) {
    return 0;
  }
  if (bAutoStack == 0) {
    return nItemGameIdx;
  }
  local_18 = 0;
  local_14 = 0;
  if (::::Item[nItemGameIdx].m_CommonAttrib.bStack == 0) {
    return nItemGameIdx;
  }
                    /* Unresolved local var: int nCount@[???] */
  iVar4 = ::::Item[nItemGameIdx].m_nCurrentDur;
  if (iVar4 < 1) {
    iVar2 = ::::Item[nItemGameIdx].m_nMaxDurability;
  }
  else {
    iVar2 = ::::Item[nItemGameIdx].m_nMaxDurability;
    iVar3 = iVar2;
    if (iVar2 < 1) {
      iVar3 = 1;
    }
    if (iVar4 <= iVar3) goto LAB_0807bd3b;
  }
  iVar4 = 1;
LAB_0807bd3b:
  if (iVar2 < 1) {
    iVar2 = 1;
  }
  nItemGameIdx_00 = nItemGameIdx;
                    /* Unresolved local var: int nCurItemIdx@[???] */
  if (iVar4 != iVar2) {
    do {
      do {
        nItemGameIdx_00 =
             FindItemToStack(this,nItemGameIdx_00,eRoom,local_18,local_14,&local_18,&local_14,0);
        if (nItemGameIdx_00 == 0) {
          return 0;
        }
      } while (nItemGameIdx == nItemGameIdx_00);
      BVar1 = StackItem(this,nItemGameIdx_00,nItemGameIdx);
    } while ((BVar1 == 0) || (-1 < ::::Item[nItemGameIdx].m_nCurrentDur));
  }
  return nItemGameIdx_00;
}

// ============================================================================
// KItemList::RemoveTaskItemEx
// Address : 0x0807be00  |  Size: 218 bytes
// Symbol  : _ZN9KItemList16RemoveTaskItemExEi
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL RemoveTaskItemEx(KItemList * this, int nDetailType) */

BOOL __thiscall KItemList::RemoveTaskItemEx(KItemList *this,int nDetailType)

{
  KLinkNode *pKVar1;
  int nGameIdx;
  BOOL BVar2;
  int iVar3;
  
                    /* Unresolved local var: int nIdx@[???] */
  iVar3 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return 0;
    }
                    /* Unresolved local var: int nGameIdx@[???] */
    nGameIdx = this->m_Items[iVar3].nIdx;
    if ((((::::Item[nGameIdx].m_CommonAttrib.nItemGenre == 4) &&
         (BVar2 = KItem::ForBitForDupedItem(::::Item + nGameIdx), BVar2 == 0)) &&
        (::::Item[nGameIdx].m_CommonAttrib.nDetailType == nDetailType)) &&
       (this->m_Items[iVar3].nPlace == 3)) break;
    if (iVar3 < 0) {
      return 0;
    }
  }
  BVar2 = Remove(this,nGameIdx);
  if (BVar2 == 0) {
    return 0;
  }
  KItemSet::Remove(&::::ItemSet,nGameIdx,this->m_PlayerIdx,enumItemCMode_Eat,1);
  return 1;
}

// ============================================================================
// KItemList::RemoveItem
// Address : 0x0807bee0  |  Size: 234 bytes
// Symbol  : _ZN9KItemList10RemoveItemEiii
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL RemoveItem(KItemList * this, int nGenreType, int nDetailType, int
   nParticularType) */

BOOL __thiscall
KItemList::RemoveItem(KItemList *this,int nGenreType,int nDetailType,int nParticularType)

{
  KLinkNode *pKVar1;
  int nGameIdx;
  BOOL BVar2;
  int iVar3;
  
                    /* Unresolved local var: int nIdx@[???] */
  iVar3 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return 0;
    }
                    /* Unresolved local var: int nGameIdx@[???] */
    nGameIdx = this->m_Items[iVar3].nIdx;
    if ((((::::Item[nGameIdx].m_CommonAttrib.nItemGenre == nGenreType) &&
         (BVar2 = KItem::ForBitForDupedItem(::::Item + nGameIdx), BVar2 == 0)) &&
        ((nDetailType == -1 || (nDetailType == ::::Item[nGameIdx].m_CommonAttrib.nDetailType)))) &&
       ((nParticularType == -1 ||
        (nParticularType == ::::Item[nGameIdx].m_CommonAttrib.nParticularType)))) break;
    if (iVar3 < 0) {
      return 0;
    }
  }
  BVar2 = Remove(this,nGameIdx);
  if (BVar2 == 0) {
    return 0;
  }
  KItemSet::Remove(&::::ItemSet,nGameIdx,this->m_PlayerIdx,enumItemCMode_Eat,1);
  return 1;
}

// ============================================================================
// KItemList::RemoveTaskItem
// Address : 0x0807bfd0  |  Size: 202 bytes
// Symbol  : _ZN9KItemList14RemoveTaskItemEi
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL RemoveTaskItem(KItemList * this, int nDetailType) */

BOOL __thiscall KItemList::RemoveTaskItem(KItemList *this,int nDetailType)

{
  KLinkNode *pKVar1;
  int nGameIdx;
  BOOL BVar2;
  int iVar3;
  
                    /* Unresolved local var: int nIdx@[???] */
  iVar3 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return 0;
    }
                    /* Unresolved local var: int nGameIdx@[???] */
    nGameIdx = this->m_Items[iVar3].nIdx;
    if (((::::Item[nGameIdx].m_CommonAttrib.nItemGenre == 4) &&
        (BVar2 = KItem::ForBitForDupedItem(::::Item + nGameIdx), BVar2 == 0)) &&
       (::::Item[nGameIdx].m_CommonAttrib.nDetailType == nDetailType)) break;
    if (iVar3 < 0) {
      return 0;
    }
  }
  BVar2 = Remove(this,nGameIdx);
  if (BVar2 == 0) {
    return 0;
  }
  KItemSet::Remove(&::::ItemSet,nGameIdx,this->m_PlayerIdx,enumItemCMode_Eat,1);
  return 1;
}

// ============================================================================
// KItemList::RemoveAll
// Address : 0x0807c0a0  |  Size: 225 bytes
// Symbol  : _ZN9KItemList9RemoveAllEv
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: void RemoveAll(KItemList * this) */

void __thiscall KItemList::RemoveAll(KItemList *this)

{
  KLinkNode *pKVar1;
  int nGameIdx;
  BOOL BVar2;
  int nIdx;
  int nIdx1;
  
                    /* Unresolved local var: int nIdx@[???] */
  if ((0 < (this->m_UseIdx).m_nSize) &&
     (pKVar1 = (this->m_UseIdx).pNode, pKVar1 != (KLinkNode *)0x0)) {
    nIdx1 = pKVar1->nNext;
    while (nIdx = nIdx1, nIdx1 != 0) {
      while( true ) {
        if (((nIdx < 0) || ((this->m_UseIdx).m_nSize <= nIdx)) ||
           (pKVar1 = (this->m_UseIdx).pNode, pKVar1 == (KLinkNode *)0x0)) {
          nIdx1 = 0;
        }
        else {
          nIdx1 = pKVar1[nIdx].nNext;
        }
        nGameIdx = this->m_Items[nIdx].nIdx;
        BVar2 = Remove(this,nGameIdx);
        if (BVar2 == 0) break;
        KItemSet::Remove(&::::ItemSet,nGameIdx,0,enumItemCMode_Normal,1);
        nIdx = nIdx1;
        if (nIdx1 == 0) {
          return;
        }
      }
                    /* Unresolved local var: int nGameIdx@[???] */
      KLinkArray::Remove(&this->m_UseIdx,nIdx);
      KLinkArray::Insert(&this->m_FreeIdx,nIdx);
    }
  }
  return;
}

// ============================================================================
// KItemList::EatMecidine
// Address : 0x0807c190  |  Size: 1688 bytes
// Symbol  : _ZN9KItemList11EatMecidineEim
// ============================================================================
/* WARNING: Enum "KE_PRODUCT_REGION": Some values do not have unique names */
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL EatMecidine(KItemList * this, int nIdx, DWORD dwTargetID) */

BOOL __thiscall KItemList::EatMecidine(KItemList *this,int nIdx,DWORD dwTargetID)

{
  int iVar1;
  int iVar2;
  ulong ulSkillID;
  ulong ulSkillLevel;
  KItem *pKVar3;
  BOOL BVar4;
  DWORD DVar5;
  uint uVar6;
  int iVar7;
  KSkill *this_00;
  KPlayer *this_01;
  int iVar8;
  KNpc *this_02;
  DWORD local_44;
  undefined1 local_3a;
  int local_39;
  ulong local_35;
  DWORD local_31;
  DWORD local_2d;
  ulong local_29;
  undefined4 local_25;
  undefined1 local_21;
  undefined2 local_20;
  undefined2 local_1e;
  DWORD local_1c;
  DWORD local_18;
  int local_14;
  
                    /* Unresolved local var: int nNpcIdx@[???]
                       Unresolved local var: int nItemGenre@[???]
                       Unresolved local var: int nItemDetailType@[???]
                       Unresolved local var: int nItemParticular@[???] */
  if (0x4ae < this->m_PlayerIdx - 1U) {
    return 0;
  }
  if (nIdx < 1) {
    return 0;
  }
  if (::::g_GlobalSetting.m_nMaxItemCount <= nIdx) {
    return 0;
  }
  iVar8 = ::::Player[this->m_PlayerIdx].m_nIndex;
  if (::::Npc[iVar8].m_eDoing == do_death) {
    return 0;
  }
  pKVar3 = ::::Item + nIdx;
  iVar7 = (pKVar3->m_CommonAttrib).nParticularType;
  iVar1 = (pKVar3->m_CommonAttrib).nItemGenre;
  iVar2 = (pKVar3->m_CommonAttrib).nDetailType;
  KPlayer::RegisterProcessEvent(::::Player + this->m_PlayerIdx,4);
  KPlayer::ExecuteScript
            (::::Player + this->m_PlayerIdx,"\\script\\item\\forbiditem.lua","Check_ItemUsable",1,
             "uuuu",::::SubWorld[::::Npc[iVar8].m_SubWorldIndex].m_MapTemplateID,iVar1,iVar2,iVar7);
  iVar7 = this->m_PlayerIdx;
  this_01 = ::::Player + iVar7;
  if (this_01->m_nScriptResult == 0) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
    local_21 = 0x86;
    local_1e = 0x33;
    local_20 = 8;
    local_1c = ::::Item[nIdx].m_dwID;
                    /* try { // try from 0807c303 to 0807c307 has its CatchHandler @ 0807c80f */
    KPlayer::SendData(this_01,&local_21,9);
    return 0;
  }
  if (iVar1 == 5) {
    if (::::Npc[this_01->m_nIndex].m_FightMode == 0) {
      return 0;
    }
    DVar5 = KPlayer::GetDisabledFuncFlag(this_01);
    if ((DVar5 & 0x100000) != 0) {
      return 0;
    }
    if ((::::g_coreVersionCfg.m_eRegion == emKPRODUCT_REGION_TW) &&
       (iVar8 = KPlayerPK::GetPKValue(&::::Player[this->m_PlayerIdx].m_cPK), 4 < iVar8)) {
      return 0;
    }
    if (::::Player[this->m_PlayerIdx].m_cPK.m_bForbidClientChangePKFlag != 0) {
      return 0;
    }
    KPlayer::UseTownPortal(::::Player + this->m_PlayerIdx);
  }
  else if (iVar1 == 6) {
                    /* Unresolved local var: KItem * pItem@[???] */
    iVar8 = ::::Item[nIdx].m_CommonAttrib.nDetailType;
    if (iVar8 == 0) {
                    /* Unresolved local var: int nSkillId@[???]
                       Unresolved local var: int nSkillLevel@[???]
                       Unresolved local var: MAGIC_SCRIPT_CASTTYPE eCastType@[???]
                       Unresolved local var: BOOL bNeedBroadCast@[???]
                       Unresolved local var: int nSkillServerParam1@[???]
                       Unresolved local var: int nSkillServerParam2@[???]
                       Unresolved local var: int nSkillClientParam1@[???]
                       Unresolved local var: int nSkillClientParam2@[???]
                       Unresolved local var: KNpc * pCurNpc@[???]
                       Unresolved local var: KSkill * pOrdinSkill@[???] */
      ulSkillID = ::::Item[nIdx].m_aryBaseAttrib[0].nValue[0];
      iVar8 = ::::Item[nIdx].m_aryBaseAttrib[1].nValue[0];
      ulSkillLevel = ::::Item[nIdx].m_CommonAttrib.nLevel;
      iVar1 = ::::Item[nIdx].m_aryBaseAttrib[2].nValue[0];
      local_14 = 0;
      local_18 = 0;
      this_02 = ::::Npc + ::::Player[iVar7].m_nIndex;
      if (iVar8 == 1) {
        local_18 = this_02->m_Index;
        local_14 = -1;
        local_44 = this_02->m_dwID;
      }
      else {
        if (iVar8 < 2) {
          if (iVar8 == 0) {
            KSubWorld::Map2Mps(::::SubWorld + this_02->m_SubWorldIndex,this_02->m_RegionIndex,
                               this_02->m_MapX,this_02->m_MapY,this_02->m_OffX,this_02->m_OffY,
                               &local_14,(int *)&local_18);
            local_44 = local_18;
            goto LAB_0807c5e0;
          }
        }
        else if (iVar8 < 4) {
          return 0;
        }
        local_44 = 0;
      }
LAB_0807c5e0:
                    /* Unresolved local var: KSkill * pSkill@[???] */
      iVar8 = local_14;
      if (0x7ce < ulSkillID - 1) {
        return 0;
      }
      if ((int)ulSkillLevel < 1) {
        return 0;
      }
      if (0x3f < (int)ulSkillLevel) {
        return 0;
      }
      this_00 = *(KSkill **)
                 (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                 (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc);
      if ((this_00 == (KSkill *)0x0) &&
         (this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
         this_00 == (KSkill *)0x0)) {
        return 0;
      }
      uVar6 = (*(this_00->super_ISkill)._vptr_ISkill[4])(this_00);
      if (0xe < uVar6) {
        return 0;
      }
      if ((1 << ((byte)uVar6 & 0x1f) & 0x400dU) == 0) {
        return 0;
      }
                    /* Unresolved local var: KSkill * pSkill@[???] */
      KSkill::Cast(this_00,this_02->m_Index,local_14,local_18,0,SKILL_SLT_Npc,0);
      if (iVar1 != 0) {
                    /* Unresolved local var: NPC_SKILL_SYNC SkillCmd@[???] */
        local_2d = this_02->m_dwID;
        local_31 = local_44;
        local_25 = 0;
        local_39 = iVar8;
        local_3a = 0x85;
        local_35 = ulSkillID;
        local_29 = ulSkillLevel;
        KNpc::SendDataToNearRegion(this_02,&local_3a,0x19,100,0);
      }
    }
    else if ((-1 < iVar8) && (iVar8 < 3)) {
                    /* Unresolved local var: int nScriptId@[???]
                       Unresolved local var: MAGIC_SCRIPT_CASTTYPE eCastType@[???]
                       Unresolved local var: int nTargetNpcIndex@[???] */
      DVar5 = ::::Item[nIdx].m_aryBaseAttrib[0].nValue[0];
      iVar8 = 0;
      if (dwTargetID != 0) {
        iVar8 = KNpcSet::SearchID(&::::NpcSet,dwTargetID);
        if (iVar8 < 1) {
          return 0;
        }
        iVar7 = this->m_PlayerIdx;
      }
      BVar4 = KPlayer::ExecuteScript(::::Player + iVar7,DVar5,"main",1,"du",nIdx,iVar8);
      if (BVar4 == 0) {
        return 1;
      }
                    /* Unresolved local var: int nReturn@[???] */
      if (::::Player[this->m_PlayerIdx].m_nScriptResult != 0) {
        return 1;
      }
    }
  }
  else {
    if (iVar1 != 1) {
      return 0;
    }
    if (::::g_coreVersionCfg.m_eRegion == emKPRODUCT_REGION_TW) {
      iVar7 = KPlayerPK::GetPKValue(&this_01->m_cPK);
      if (8 < iVar7) {
        return 0;
      }
      iVar7 = this->m_PlayerIdx;
    }
    if (::::Npc[::::Player[iVar7].m_nIndex].m_bForbitTakeMedicine != false) {
      return 0;
    }
    if (::::Player[iVar7].m_bPotionCounter != 0) {
      ::::Player[iVar7].m_nCurPotionCount = ::::Player[iVar7].m_nCurPotionCount + 1;
    }
    KItem::ApplyBaseAndMagicAttribToNPC(::::Item + nIdx,::::Npc + iVar8,3);
  }
                    /* Unresolved local var: int nCount@[???] */
  if ((::::Item[nIdx].m_CommonAttrib.bStack != 0) &&
     (iVar8 = ::::Item[nIdx].m_nCurrentDur, 0 < iVar8)) {
    iVar7 = ::::Item[nIdx].m_nMaxDurability;
    if (iVar7 < 1) {
      iVar7 = 1;
    }
    if ((iVar8 <= iVar7) && (iVar8 != 1)) {
      BVar4 = SetItemCount(this,nIdx,iVar8 + -1);
      if (BVar4 == 0) {
        return 0;
      }
      goto LAB_0807c3d8;
    }
  }
  BVar4 = Remove(this,nIdx);
  if (BVar4 == 0) {
    return 0;
  }
  KItemSet::Remove(&::::ItemSet,nIdx,this->m_PlayerIdx,enumItemCMode_Eat_Quick,1);
LAB_0807c3d8:
  if (::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].m_eDoing == do_sit) {
    KNpc::SendCommand(::::Npc + ::::Player[this->m_PlayerIdx].m_nIndex,do_stand,0,0,0);
    return 1;
  }
  return 1;
}

// ============================================================================
// KItemList::EatMecidine
// Address : 0x0807c830  |  Size: 389 bytes
// Symbol  : _ZN9KItemList11EatMecidineEiiim
// ============================================================================
/* DWARF original prototype: BOOL EatMecidine(KItemList * this, int nPlace, int nX, int nY, DWORD
   dwTargetID) */

BOOL __thiscall KItemList::EatMecidine(KItemList *this,int nPlace,int nX,int nY,DWORD dwTargetID)

{
  int nGenre;
  int nDetail;
  int nParticular;
  int iVar1;
  int nIdx;
  BOOL BVar2;
  BOOL BVar3;
  KItem *pKVar4;
  int iVar5;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nItemIdx@[???] */
  if (nPlace == 3) {
    nIdx = KInventory::FindItem(this->m_Room,nX,nY);
    if (0 < nIdx) goto LAB_0807c984;
  }
  else if ((nPlace == 7) && (nIdx = KInventory::FindItem(this->m_Room + 5,nX,nY), 0 < nIdx)) {
    pKVar4 = ::::Item + nIdx;
    nGenre = (pKVar4->m_CommonAttrib).nItemGenre;
    if ((nGenre != 1) && ((nGenre != 5 && (nGenre != 6)))) {
LAB_0807c984:
      BVar2 = EatMecidine(this,nIdx,dwTargetID);
      return BVar2;
    }
    nDetail = (pKVar4->m_CommonAttrib).nDetailType;
    nParticular = (pKVar4->m_CommonAttrib).nParticularType;
                    /* Unresolved local var: int nCount@[???] */
    if (((pKVar4->m_CommonAttrib).bStack != 0) && (iVar1 = pKVar4->m_nCurrentDur, 0 < iVar1)) {
      iVar5 = pKVar4->m_nMaxDurability;
      if (iVar5 < 1) {
        iVar5 = 1;
      }
      if ((iVar1 <= iVar5) && (iVar1 != 1)) goto LAB_0807c984;
    }
    BVar2 = EatMecidine(this,nIdx,dwTargetID);
    if (BVar2 == 0) {
      return 0;
    }
    BVar3 = FindSameParticularInEquipment
                      (this,nGenre,nDetail,nParticular,&local_14,&local_18,&local_1c);
    if (BVar3 == 0) {
      return BVar2;
    }
    AutoMoveMedicine(this,local_14,local_18,local_1c,nX,nY);
    return BVar2;
  }
                    /* Unresolved local var: int nGenre@[???]
                       Unresolved local var: int nDetailType@[???]
                       Unresolved local var: int nParticular@[???]
                       Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???]
                       Unresolved local var: BOOL bEat@[???] */
  return 0;
}

// ============================================================================
// KItemList::Add
// Address : 0x0807c9c0  |  Size: 1838 bytes
// Symbol  : _ZN9KItemList3AddEiiiii
// ============================================================================
/* DWARF original prototype: int Add(KItemList * this, int nIdx, int nPlace, int nX, int nY, BOOL
   bCheckUseSpace) */

int __thiscall KItemList::Add(KItemList *this,int nIdx,int nPlace,int nX,int nY,BOOL bCheckUseSpace)

{
  int iVar1;
  int iVar2;
  time_t tVar3;
  BOOL BVar4;
  KItem *pKVar5;
  undefined1 local_60;
  SViewItemInfo local_5f;
  undefined2 local_1f;
  undefined2 local_1d;
  undefined1 local_1b;
  undefined1 local_1a;
  undefined1 local_19;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nBelongPlayerIdx@[???]
                       Unresolved local var: int nPos@[???]
                       Unresolved local var: ITEM_SYNC sItem@[???] */
  pKVar5 = ::::Item + nIdx;
  iVar2 = pKVar5->m_nBelong;
  if (iVar2 != 0) {
    KSG_LogFile::printf_t
              (&::::g_SysAlarmLogFile,::::L_ItemList_0,::::Player[this->m_PlayerIdx].m_AccountName,
               ::::Player[this->m_PlayerIdx].m_PlayerName,::::Player[iVar2].m_AccountName,
               ::::Player[iVar2].m_PlayerName,(pKVar5->m_CommonAttrib).szItemName,
               (pKVar5->m_CommonAttrib).nItemGenre,(pKVar5->m_CommonAttrib).nDetailType,
               (pKVar5->m_CommonAttrib).nParticularType,(pKVar5->m_CommonAttrib).nLevel,
               (pKVar5->m_CommonAttrib).nSeries);
    return 0;
  }
  if ((0 < nIdx) && (pKVar5->m_dwID != 0)) {
    iVar2 = FindFree(this);
    if (iVar2 == 0) {
      return 0;
    }
    this->m_Items[iVar2].nItemPrice = -1;
    switch(nPlace) {
    case 1:
      if (this->m_Hand == 0) {
        this->m_Items[iVar2].nPlace = 1;
        this->m_Items[iVar2].nX = 0;
        this->m_Items[iVar2].nY = 0;
        this->m_Hand = nIdx;
        goto LAB_0807cafe;
      }
      break;
    case 2:
      if (((uint)nX < 0xf) && (this->m_EquipItem[nX].nItemIndex == 0)) {
        this->m_Items[iVar2].nPlace = 2;
        this->m_Items[iVar2].nX = nX;
        this->m_Items[iVar2].nY = 0;
        goto LAB_0807cafe;
      }
      break;
    case 3:
      BVar4 = KInventory::PlaceItem
                        (this->m_Room,nX,nY,nIdx,::::Item[nIdx].m_CommonAttrib.nWidth,
                         ::::Item[nIdx].m_CommonAttrib.nHeight,0);
      if (BVar4 != 0) {
        this->m_Items[iVar2].nPlace = 3;
        this->m_Items[iVar2].nX = nX;
        this->m_Items[iVar2].nY = nY;
        goto LAB_0807cafe;
      }
      break;
    case 4:
      BVar4 = KInventory::PlaceItem
                        (this->m_Room + 1,nX,nY,nIdx,::::Item[nIdx].m_CommonAttrib.nWidth,
                         ::::Item[nIdx].m_CommonAttrib.nHeight,0);
      if (BVar4 != 0) {
        this->m_Items[iVar2].nPlace = 4;
        this->m_Items[iVar2].nX = nX;
        this->m_Items[iVar2].nY = nY;
        goto LAB_0807cafe;
      }
      break;
    case 7:
      BVar4 = KInventory::PlaceItem
                        (this->m_Room + 5,nX,nY,nIdx,::::Item[nIdx].m_CommonAttrib.nWidth,
                         ::::Item[nIdx].m_CommonAttrib.nHeight,0);
      if (BVar4 == 0) {
        Remove(this,nIdx);
        pKVar5 = ::::Item + nIdx;
        KSG_LogFile::printf_t
                  (&::::g_ItemLogFile,::::L_ItemList_22,::::Player[this->m_PlayerIdx].m_AccountName,
                   ::::Player[this->m_PlayerIdx].m_PlayerName,(pKVar5->m_CommonAttrib).szItemName,
                   (pKVar5->m_CommonAttrib).nItemGenre,(pKVar5->m_CommonAttrib).nDetailType,
                   (pKVar5->m_CommonAttrib).nParticularType,(pKVar5->m_CommonAttrib).nSeries,
                   (pKVar5->m_CommonAttrib).nLevel);
        return 0;
      }
      this->m_Items[iVar2].nPlace = 7;
      this->m_Items[iVar2].nX = nX;
      this->m_Items[iVar2].nY = nY;
LAB_0807cafe:
      this->m_Items[iVar2].nIdx = nIdx;
      KLinkArray::Remove(&this->m_FreeIdx,iVar2);
      KLinkArray::Insert(&this->m_UseIdx,iVar2);
      if (this->m_Items[iVar2].nPlace == 2) {
        Equip(this,this->m_Items[iVar2].nIdx,nX);
      }
      local_60 = 0x5f;
      gMakeSyncItem_Info(&local_5f,::::Item + nIdx);
      local_1f = (undefined2)::::Item[nIdx].m_nMaxDurability;
      local_1d = (undefined2)::::Item[nIdx].m_nCurrentDur;
      local_5f.m_btExParam0 = ::::Item[nIdx].m_arybtExParam[0];
      local_5f.m_btExParam1 = ::::Item[nIdx].m_arybtExParam[1];
      local_1b = (undefined1)this->m_Items[iVar2].nPlace;
      local_19 = (undefined1)this->m_Items[iVar2].nX;
      local_1a = (undefined1)this->m_Items[iVar2].nY;
      local_18 = ::::Item[nIdx].m_CommonAttrib.nWidth;
      local_14 = ::::Item[nIdx].m_CommonAttrib.nHeight;
      pKVar5 = ::::Item + nIdx;
      if (((pKVar5->m_CommonAttrib).nItemGenre == 0) &&
         ((pKVar5->m_CommonAttrib).nDetailType == 0xb)) {
                    /* Unresolved local var: DWORD dwLeftUsageTime@[???] */
        if (pKVar5->m_dwLeftUsageTime != 0xffffffff) {
          local_1d = 0xffff;
          local_1f = (undefined2)pKVar5->m_dwLeftUsageTime;
        }
        if (::::Item[nIdx].m_aryBaseAttrib[6].nAttribType == 0xbb) {
          local_5f.m_MagicLevel[0] = ::::Item[nIdx].m_aryBaseAttrib[0].nValue[0];
          local_5f.m_MagicLevel[1] = ::::Item[nIdx].m_aryBaseAttrib[6].nValue[0];
        }
      }
      KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_60,0x50);
      iVar1 = ::::Item[nIdx].m_nBindState;
      pKVar5 = ::::Item;
      if (0 < iVar1) {
                    /* Unresolved local var: int nTime@[???] */
        tVar3 = time((time_t *)0x0);
        pKVar5 = ::::Item;
        if ((iVar1 + 0xa8) - (tVar3 + -0x386cd300) / 0xe10 < 1) {
          ::::Item[nIdx].m_nBindState = 0;
        }
      }
      if (pKVar5[nIdx].m_nBindState != 0) {
        SyncItemBindState(this,nIdx);
        pKVar5 = ::::Item;
      }
      pKVar5[nIdx].m_nBelong = this->m_PlayerIdx;
      return iVar2;
    case 9:
      BVar4 = KInventory::PlaceItem
                        (this->m_Room + 7,nX,nY,nIdx,::::Item[nIdx].m_CommonAttrib.nWidth,
                         ::::Item[nIdx].m_CommonAttrib.nHeight,0);
      if (BVar4 != 0) {
        this->m_Items[iVar2].nPlace = 9;
        this->m_Items[iVar2].nX = nX;
        this->m_Items[iVar2].nY = nY;
        goto LAB_0807cafe;
      }
      break;
    case 10:
      BVar4 = KInventory::PlaceItem
                        (this->m_Room + 8,nX,nY,nIdx,::::Item[nIdx].m_CommonAttrib.nWidth,
                         ::::Item[nIdx].m_CommonAttrib.nHeight,0);
      if (BVar4 != 0) {
        this->m_Items[iVar2].nPlace = 10;
        this->m_Items[iVar2].nX = nX;
        this->m_Items[iVar2].nY = nY;
        goto LAB_0807cafe;
      }
      break;
    case 0xb:
      BVar4 = KInventory::PlaceItem
                        (this->m_Room + 9,nX,nY,nIdx,::::Item[nIdx].m_CommonAttrib.nWidth,
                         ::::Item[nIdx].m_CommonAttrib.nHeight,0);
      if (BVar4 != 0) {
        this->m_Items[iVar2].nPlace = 0xb;
        this->m_Items[iVar2].nX = nX;
        this->m_Items[iVar2].nY = nY;
        goto LAB_0807cafe;
      }
      break;
    case 0x17:
      BVar4 = KInventory::PlaceItem
                        (this->m_Room + 0xe,nX,nY,nIdx,::::Item[nIdx].m_CommonAttrib.nWidth,
                         ::::Item[nIdx].m_CommonAttrib.nHeight,bCheckUseSpace);
      if (BVar4 != 0) {
        this->m_Items[iVar2].nPlace = 0x17;
        this->m_Items[iVar2].nX = nX;
        this->m_Items[iVar2].nY = nY;
        goto LAB_0807cafe;
      }
    }
  }
  return 0;
}

// ============================================================================
// KItemList::Mantle
// Address : 0x0807d0f0  |  Size: 158 bytes
// Symbol  : _ZN9KItemList6MantleEv
// ============================================================================
/* DWARF original prototype: BOOL Mantle(KItemList * this) */

BOOL __thiscall KItemList::Mantle(KItemList *this)

{
  int *piVar1;
  int nGameIdx;
  int iVar2;
  KItem *pKVar3;
  
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nQuality@[???] */
  nGameIdx = this->m_EquipItem[1].nItemIndex;
  if (0 < nGameIdx) {
    pKVar3 = ::::Item + nGameIdx;
    iVar2 = (pKVar3->m_CommonAttrib).nItemQuality;
    if (((((pKVar3->m_CommonAttrib).nItemGenre == 0) && ((pKVar3->m_CommonAttrib).nDetailType == 2))
        && ((pKVar3->m_CommonAttrib).nParticularType < 0xe)) && ((iVar2 != 1 && (iVar2 != 4)))) {
      Remove(this,nGameIdx);
      piVar1 = &::::Item[nGameIdx].m_CommonAttrib.nParticularType;
      *piVar1 = *piVar1 + 0xe;
      Add(this,nGameIdx,2,1,0,0);
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KItemList::Add_AutoStack
// Address : 0x0807d190  |  Size: 469 bytes
// Symbol  : _ZN9KItemList13Add_AutoStackE14INVENTORY_ROOMii
// ============================================================================
/* DWARF original prototype: int Add_AutoStack(KItemList * this, INVENTORY_ROOM eRoom, int
   nItemGameIdx, BOOL bAutoStack) */

int __thiscall
KItemList::Add_AutoStack(KItemList *this,INVENTORY_ROOM eRoom,int nItemGameIdx,BOOL bAutoStack)

{
  BOOL BVar1;
  int iVar2;
  POINT local_18;
  
                    /* Unresolved local var: POINT ptFreePos@[???] */
  if (room_partnerbag < eRoom) {
    return 0;
  }
  if (nItemGameIdx < 1) {
    return 0;
  }
  if (::::g_GlobalSetting.m_nMaxItemCount <= nItemGameIdx) {
    return 0;
  }
  local_18.x = 0;
  local_18.y = 0;
  if ((bAutoStack == 0) || (iVar2 = nItemGameIdx, ::::Item[nItemGameIdx].m_CommonAttrib.bStack == 0)
     ) {
    BVar1 = KInventory::FindRoom
                      (this->m_Room + eRoom,::::Item[nItemGameIdx].m_CommonAttrib.nWidth,
                       ::::Item[nItemGameIdx].m_CommonAttrib.nHeight,&local_18);
    if (BVar1 == 0) {
      return 0;
    }
    iVar2 = 0;
    do {
                    /* Unresolved local var: int i@[???] */
      if (eRoom == ROOM_POSITION_MAP[iVar2][0]) goto LAB_0807d359;
      iVar2 = iVar2 + 1;
    } while (iVar2 != 0xf);
  }
  else {
    while (iVar2 = FindItemToStack(this,iVar2,eRoom,local_18.x,local_18.y,&local_18.x,&local_18.y,0)
          , iVar2 != 0) {
      BVar1 = StackItem(this,iVar2,nItemGameIdx);
      if ((BVar1 != 0) && (::::Item[nItemGameIdx].m_nCurrentDur < 0)) {
        return iVar2;
      }
    }
    BVar1 = KInventory::FindRoom
                      (this->m_Room + eRoom,::::Item[nItemGameIdx].m_CommonAttrib.nWidth,
                       ::::Item[nItemGameIdx].m_CommonAttrib.nHeight,&local_18);
    if (BVar1 == 0) {
      return 0;
    }
    iVar2 = 0;
    do {
      if (eRoom == ROOM_POSITION_MAP[iVar2][0]) goto LAB_0807d359;
      iVar2 = iVar2 + 1;
    } while (iVar2 != 0xf);
  }
                    /* Unresolved local var: int nCurItemIdx@[???]
                       Unresolved local var: int i@[???] */
  iVar2 = -1;
LAB_0807d24d:
  iVar2 = Add(this,nItemGameIdx,iVar2,local_18.x,local_18.y,0);
  if (iVar2 < 1) {
    return 0;
  }
  return nItemGameIdx;
LAB_0807d359:
  iVar2 = ROOM_POSITION_MAP[iVar2][1];
  goto LAB_0807d24d;
}

// ============================================================================
// KItemList::DivideItem
// Address : 0x0807d370  |  Size: 929 bytes
// Symbol  : _ZN9KItemList10DivideItemEP7KPlayeriii
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL DivideItem(KItemList * this, KPlayer * pPlayer, int nItemGameIdx,
   int nDivideCount, BOOL bDivideToHand) */

BOOL __thiscall
KItemList::DivideItem
          (KItemList *this,KPlayer *pPlayer,int nItemGameIdx,int nDivideCount,BOOL bDivideToHand)

{
  KItem *pKVar1;
  int iVar2;
  int iVar3;
  BOOL BVar4;
  int iVar5;
  KItem *pKVar6;
  int local_43c;
  IItemEnv local_424;
  KPlayer *local_420;
  char *local_1c;
  POINT local_18;
  
                    /* Unresolved local var: int nListIdx@[???]
                       Unresolved local var: ITEM_POSITION eCurItemPos@[???]
                       Unresolved local var: ITEM_POSITION eNewItemPos@[???]
                       Unresolved local var: int nCurCount@[???]
                       Unresolved local var: KItem * pItem@[???]
                       Unresolved local var: KItemEnvCustom itemEnv@[???]
                       Unresolved local var: int nNewItemIndex@[???]
                       Unresolved local var: POINT ptFreePos@[???]
                       Unresolved local var: INVENTORY_ROOM eNewItemRoom@[???] */
  if (((0 < nItemGameIdx) && (nItemGameIdx < ::::g_GlobalSetting.m_nMaxItemCount)) &&
     (iVar2 = FindSame(this,nItemGameIdx), 0 < iVar2)) {
    iVar2 = this->m_Items[iVar2].nPlace;
    if (bDivideToHand == 0) {
      iVar3 = this->m_nSetPassword;
      local_43c = iVar2;
    }
    else {
      iVar3 = this->m_nSetPassword;
      local_43c = 1;
    }
                    /* Unresolved local var: int nCount@[???] */
    if ((((iVar3 == 0) || (this->m_nLockFlag == 0)) ||
        (((iVar2 != 2 && ((iVar2 != 4 && (iVar2 != 9)))) && ((iVar2 != 10 && (iVar2 != 0xb)))))) &&
       ((pKVar6 = ::::Item + nItemGameIdx, (pKVar6->m_CommonAttrib).bStack != 0 &&
        (iVar2 = pKVar6->m_nCurrentDur, 0 < iVar2)))) {
      iVar3 = pKVar6->m_nMaxDurability;
      if (iVar3 < 1) {
        iVar3 = 1;
      }
      if (((((iVar2 <= iVar3) && (1 < iVar2)) && (0 < nDivideCount)) && (nDivideCount < iVar2)) &&
         ((local_43c != 1 || (this->m_Hand == 0)))) {
        local_420 = pPlayer;
        local_424._vptr_IItemEnv = (_func_int_varargs **)&PTR_GetEnvMsg_0824d070;
        local_1c = "DivideItem";
        iVar3 = KItemSet::Add(&::::ItemSet,(pKVar6->m_CommonAttrib).nItemGenre,
                              (pKVar6->m_CommonAttrib).nItemQuality,(pKVar6->m_CommonAttrib).nSeries
                              ,(pKVar6->m_CommonAttrib).nLevel,(pKVar6->m_GeneratorParam).nLuck,
                              (pKVar6->m_CommonAttrib).nDetailType,
                              (pKVar6->m_CommonAttrib).nParticularType,
                              (pKVar6->m_GeneratorParam).nGeneratorLevel,
                              (pKVar6->m_GeneratorParam).nVersion,
                              (pKVar6->m_GeneratorParam).uRandomSeed,&local_424,'\0','\0',0);
        if (0 < iVar3) {
          BVar4 = SetItemCount(this,nItemGameIdx,iVar2 - nDivideCount);
          if (BVar4 != 0) {
            BVar4 = SetItemCount(this,iVar3,nDivideCount);
            pKVar1 = ::::Item;
            if (BVar4 != 0) {
              ::::Item[iVar3].m_nBindState = pKVar6->m_nBindState;
              pKVar1[iVar3].m_dwExpiredTime = pKVar6->m_dwExpiredTime;
              pKVar1[iVar3].m_dwLeftUsageTime = pKVar6->m_dwLeftUsageTime;
              iVar5 = 0;
              local_18.x = 0;
              local_18.y = 0;
              do {
                    /* Unresolved local var: int i@[???] */
                if (ROOM_POSITION_MAP[iVar5][1] == local_43c) {
                  if (((uint)ROOM_POSITION_MAP[iVar5][0] < 0xf) &&
                     (BVar4 = KInventory::FindRoom
                                        (this->m_Room + ROOM_POSITION_MAP[iVar5][0],
                                         ::::Item[iVar3].m_CommonAttrib.nWidth,
                                         ::::Item[iVar3].m_CommonAttrib.nHeight,&local_18),
                     BVar4 == 0)) goto LAB_0807d60c;
                  break;
                }
                iVar5 = iVar5 + 1;
              } while (iVar5 != 0xf);
              iVar5 = Add(this,iVar3,local_43c,local_18.x,local_18.y,0);
              if (0 < iVar5) {
                return 1;
              }
LAB_0807d60c:
              SetItemCount(this,nItemGameIdx,iVar2);
              KItemSet::Remove(&::::ItemSet,iVar3,0,enumItemCMode_Normal,1);
              return 0;
            }
            SetItemCount(this,nItemGameIdx,iVar2);
          }
          KItemSet::Remove(&::::ItemSet,iVar3,0,enumItemCMode_Normal,1);
        }
      }
    }
  }
  return 0;
}

// ============================================================================
// KItemList::ReActivateExtEquip
// Address : 0x0807d720  |  Size: 258 bytes
// Symbol  : _ZN9KItemList18ReActivateExtEquipEv
// ============================================================================
/* DWARF original prototype: void ReActivateExtEquip(KItemList * this) */

void __thiscall KItemList::ReActivateExtEquip(KItemList *this)

{
  int iVar1;
  int nActivateCount_New;
  _Rb_tree_iterator<std::pair<const_int,_int>_> _Var2;
  KItem *pItem;
  int iVar3;
  int nExtActiveCount;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_28;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_24 [2];
  pair<const_int,int> local_1c;
  int nExtSuiteId;
  
  iVar3 = 1;
  nActivateCount_New = GetExtActiveCount(this);
  do {
    pItem = ::::Item + this->m_EquipItem[iVar3 + -1].nItemIndex;
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KItem * pCurItem@[???]
                       Unresolved local var: int nQuality@[???] */
    if (((pItem->m_CommonAttrib).nItemGenre == 0) &&
       ((iVar1 = (pItem->m_CommonAttrib).nItemQuality, iVar1 == 1 || (iVar1 == 4)))) {
      nExtSuiteId = pItem->m_nExtSuiteID;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
      std::
      _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
      ::lower_bound(local_24,&(this->m_mapExtSuiteCount)._M_t,&nExtSuiteId);
      if ((local_24[0]._M_node == &(this->m_mapExtSuiteCount)._M_t._M_impl._M_header) ||
         (_Var2._M_node = local_24[0]._M_node, nExtSuiteId < (int)local_24[0]._M_node[1]._M_color))
      {
        local_1c.second = 0;
        local_1c.first = nExtSuiteId;
        std::
        _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
        ::insert_unique(&local_28,&(this->m_mapExtSuiteCount)._M_t,local_24[0],&local_1c);
        _Var2._M_node = local_28._M_node;
      }
      if (0 < (int)_Var2._M_node[1]._M_parent) {
        ActivateExtMagicAttrib(this,pItem,0,nActivateCount_New);
      }
    }
    iVar3 = iVar3 + 1;
  } while (iVar3 != 0x10);
  return;
}

// ============================================================================
// KItemList::Abrade
// Address : 0x0807d830  |  Size: 1014 bytes
// Symbol  : _ZN9KItemList6AbradeEi
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: void Abrade(KItemList * this, int nType) */

void __thiscall KItemList::Abrade(KItemList *this,int nType)

{
  int nGameIdx;
  int iVar1;
  int iVar2;
  size_t nSentenceLength;
  BOOL BVar3;
  KItem *pKVar4;
  int i;
  char local_126 [256];
  undefined1 local_26;
  DWORD local_25;
  int local_21;
  int local_1d;
  undefined1 local_19;
  undefined2 local_18;
  undefined2 local_16;
  void *local_14;
  
                    /* Unresolved local var: int nItemIdx@[???] */
  if (::::g_GlobalSetting.nItemAbradeType != 1) {
    i = 0;
    while( true ) {
      nGameIdx = this->m_EquipItem[i].nItemIndex;
      if (nGameIdx != 0) {
                    /* Unresolved local var: int nOldDur@[???]
                       Unresolved local var: int nDur@[???] */
        iVar2 = ::::Item[nGameIdx].m_nCurrentDur;
        iVar1 = KItemSet::GetAbradeRange(&::::ItemSet,::::Item + nGameIdx,nType,i);
        iVar1 = KItem::Abrade(::::Item + nGameIdx,iVar1);
        if (iVar1 == 0) {
          if (::::g_GlobalSetting.m_bRemoveForItemAbradeToZero == 0) {
            if ((((::::Item[nGameIdx].m_nBindState == 0) &&
                 ((this->m_nSetPassword == 0 || (this->m_nLockFlag == 0)))) ||
                (iVar2 = KInventory::CalcFreeCellCount(this->m_Room), 0 < iVar2)) ||
               ((iVar2 = KInventory::CalcFreeCellCount(this->m_Room + 0xe), 0 < iVar2 ||
                (this->m_Hand == 0)))) {
                    /* Unresolved local var: char[256] szInfo@[???]
                       Unresolved local var: KItem * item@[???] */
              pKVar4 = ::::Item + nGameIdx;
              KSG_LogFile::printf_t
                        (&::::g_ItemLogFile,
                         "Item AbradeToZero.Name(%s) Gener(%d) DetailType(%d) Player(%s) Account(%s)\n"
                         ,(pKVar4->m_CommonAttrib).szItemName,(pKVar4->m_CommonAttrib).nItemGenre,
                         (pKVar4->m_CommonAttrib).nDetailType,
                         ::::Player[this->m_PlayerIdx].m_PlayerName,
                         ::::Player[this->m_PlayerIdx].m_AccountName);
              sprintf(local_126,::::G_STR_ITEM_ABRADETOZERO,
                      ::::Item[nGameIdx].m_CommonAttrib.szItemName);
              nSentenceLength = strlen(local_126);
              KPlayerChat::SendSystemInfo
                        (1,this->m_PlayerIdx,::::K_MESSAGE_SYSTEM_ANNOUCE_HEAD,local_126,
                         nSentenceLength);
              KItem::ModifyBrokenFlag(::::Item + nGameIdx,1);
              Remove(this,nGameIdx);
              BVar3 = KPlayer::AddItemOnBody(::::Player + this->m_PlayerIdx,nGameIdx,1,1,0);
              if (BVar3 == 0) {
                KItemSet::Remove(&::::ItemSet,nGameIdx,0,enumItemCMode_Normal,1);
              }
            }
          }
          else {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
            pKVar4 = ::::Item + nGameIdx;
            local_14 = (void *)0x0;
                    /* try { // try from 0807db38 to 0807dbdf has its CatchHandler @ 0807dc0d */
            KSG_LogFile::printf_t
                      (&::::g_ItemLogFile,
                       "Item Damage.Name(%s) Gener(%d) DetailType(%d) Player(%s) Account(%s)\n",
                       (pKVar4->m_CommonAttrib).szItemName,(pKVar4->m_CommonAttrib).nItemGenre,
                       (pKVar4->m_CommonAttrib).nDetailType,
                       ::::Player[this->m_PlayerIdx].m_PlayerName,
                       ::::Player[this->m_PlayerIdx].m_AccountName);
            local_19 = 0x86;
            local_16 = 0x10;
            local_18 = 8;
            local_14 = (void *)::::Item[nGameIdx].m_dwID;
            KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_19,9);
            local_14 = (void *)0x0;
            BVar3 = Remove(this,nGameIdx);
            if (BVar3 != 0) {
              KItemSet::Remove(&::::ItemSet,nGameIdx,this->m_PlayerIdx,enumItemCMode_Adrade,1);
            }
            if (local_14 != (void *)0x0) {
              operator_delete__(local_14);
            }
            local_14 = (void *)0x0;
          }
        }
        else if ((iVar2 != iVar1) && (iVar1 != -1)) {
                    /* Unresolved local var: ITEM_DURABILITY_CHANGE sIDC@[???] */
          local_26 = 0x9b;
          local_25 = ::::Item[nGameIdx].m_dwID;
          local_21 = ::::Item[nGameIdx].m_nMaxDurability;
          local_1d = ::::Item[nGameIdx].m_nCurrentDur;
          KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_26,0xd);
        }
      }
      if (0xe < i + 1) break;
      i = i + 1;
      if (i == 0xb) {
        i = 0xc;
      }
    }
  }
  return;
}

// ============================================================================
// KItemList::AbradePercentInAllEquip
// Address : 0x0807dc30  |  Size: 968 bytes
// Symbol  : _ZN9KItemList23AbradePercentInAllEquipEi
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: void AbradePercentInAllEquip(KItemList * this, int nPercent) */

void __thiscall KItemList::AbradePercentInAllEquip(KItemList *this,int nPercent)

{
  int nGameIdx;
  int iVar1;
  int iVar2;
  size_t nSentenceLength;
  BOOL BVar3;
  KItem *pKVar4;
  int i;
  char local_126 [256];
  undefined1 local_26;
  DWORD local_25;
  int local_21;
  int local_1d;
  undefined1 local_19;
  undefined2 local_18;
  undefined2 local_16;
  void *local_14;
  
                    /* Unresolved local var: int nItemIdx@[???] */
  if ((::::g_GlobalSetting.nItemAbradeType != 1) && (0 < nPercent)) {
    i = 0;
    while( true ) {
      nGameIdx = this->m_EquipItem[i].nItemIndex;
      if (nGameIdx != 0) {
                    /* Unresolved local var: int nOldDur@[???]
                       Unresolved local var: int nDur@[???] */
        iVar2 = ::::Item[nGameIdx].m_nCurrentDur;
        iVar1 = KItem::AbradePercent(::::Item + nGameIdx,nPercent);
        if (iVar1 == 0) {
          if (::::g_GlobalSetting.m_bRemoveForItemAbradeToZero == 0) {
            if ((((::::Item[nGameIdx].m_nBindState == 0) &&
                 ((this->m_nSetPassword == 0 || (this->m_nLockFlag == 0)))) ||
                (iVar2 = KInventory::CalcFreeCellCount(this->m_Room), 0 < iVar2)) ||
               (this->m_Hand == 0)) {
                    /* Unresolved local var: char[256] szInfo@[???]
                       Unresolved local var: KItem * item@[???] */
              pKVar4 = ::::Item + nGameIdx;
              KSG_LogFile::printf_t
                        (&::::g_ItemLogFile,
                         "Item AbradeToZero.Name(%s) Gener(%d) DetailType(%d) Player(%s) Account(%s)\n"
                         ,(pKVar4->m_CommonAttrib).szItemName,(pKVar4->m_CommonAttrib).nItemGenre,
                         (pKVar4->m_CommonAttrib).nDetailType,
                         ::::Player[this->m_PlayerIdx].m_PlayerName,
                         ::::Player[this->m_PlayerIdx].m_AccountName);
              sprintf(local_126,::::G_STR_ITEM_ABRADETOZERO,
                      ::::Item[nGameIdx].m_CommonAttrib.szItemName);
              nSentenceLength = strlen(local_126);
              KPlayerChat::SendSystemInfo
                        (1,this->m_PlayerIdx,::::K_MESSAGE_SYSTEM_ANNOUCE_HEAD,local_126,
                         nSentenceLength);
              KItem::ModifyBrokenFlag(::::Item + nGameIdx,1);
              Remove(this,nGameIdx);
              BVar3 = KPlayer::AddItemOnBody(::::Player + this->m_PlayerIdx,nGameIdx,1,1,0);
              if (BVar3 == 0) {
                KItemSet::Remove(&::::ItemSet,nGameIdx,0,enumItemCMode_Normal,1);
              }
            }
          }
          else {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
            pKVar4 = ::::Item + nGameIdx;
            local_14 = (void *)0x0;
                    /* try { // try from 0807df23 to 0807dfc9 has its CatchHandler @ 0807dfdf */
            KSG_LogFile::printf_t
                      (&::::g_ItemLogFile,
                       "Item Damage.Name(%s) Gener(%d) DetailType(%d) Player(%s) Account(%s)\n",
                       (pKVar4->m_CommonAttrib).szItemName,(pKVar4->m_CommonAttrib).nItemGenre,
                       (pKVar4->m_CommonAttrib).nDetailType,
                       ::::Player[this->m_PlayerIdx].m_PlayerName,
                       ::::Player[this->m_PlayerIdx].m_AccountName);
            local_19 = 0x86;
            local_16 = 0x10;
            local_18 = 8;
            local_14 = (void *)::::Item[nGameIdx].m_dwID;
            KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_19,9);
            local_14 = (void *)0x0;
            BVar3 = Remove(this,nGameIdx);
            if (BVar3 != 0) {
              KItemSet::Remove(&::::ItemSet,nGameIdx,0,enumItemCMode_Normal,1);
            }
            if (local_14 != (void *)0x0) {
              operator_delete__(local_14);
            }
            local_14 = (void *)0x0;
          }
        }
        else if ((iVar2 != iVar1) && (iVar1 != -1)) {
                    /* Unresolved local var: ITEM_DURABILITY_CHANGE sIDC@[???] */
          local_26 = 0x9b;
          local_25 = ::::Item[nGameIdx].m_dwID;
          local_21 = ::::Item[nGameIdx].m_nMaxDurability;
          local_1d = ::::Item[nGameIdx].m_nCurrentDur;
          KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_26,0xd);
        }
      }
      if (0xe < i + 1) break;
      i = i + 1;
      if (i == 0xb) {
        i = 0xc;
      }
    }
  }
  return;
}

// ============================================================================
// KItemList::ConfirmDeactivation
// Address : 0x0807e000  |  Size: 175 bytes
// Symbol  : _ZN9KItemList19ConfirmDeactivationEv
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: void ConfirmDeactivation(KItemList * this) */

void __thiscall KItemList::ConfirmDeactivation(KItemList *this)

{
  KITEM_CONSUME *pKVar1;
  KITEM_CONSUME *pKVar2;
  vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> local_18;
  
                    /* Unresolved local var: vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>
                       vecItems@[???]
                       Unresolved local var:
                       __normal_iterator<const_KITEM_CONSUME*,std::vector<KITEM_CONSUME,_std::allocator<KITEM_CONSUME>_>_>
                       it@[???] */
  local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_start =
       (KITEM_CONSUME *)0x0;
  local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_finish =
       (KITEM_CONSUME *)0x0;
  local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl.
  _M_end_of_storage = (KITEM_CONSUME *)0x0;
                    /* try { // try from 0807e02a to 0807e075 has its CatchHandler @ 0807e096 */
  ConfirmDeactivation(this,&local_18);
  if (local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_start !=
      local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_finish) {
    pKVar1 = local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl.
             _M_start;
    do {
      pKVar2 = pKVar1 + 1;
      Remove(this,pKVar1->nItemIdx);
      KItemSet::Remove(&::::ItemSet,pKVar1->nItemIdx,this->m_PlayerIdx,pKVar1->nMode,1);
      pKVar1 = pKVar2;
    } while (local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl.
             _M_finish != pKVar2);
  }
  if (local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_start !=
      (KITEM_CONSUME *)0x0) {
    operator_delete(local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>.
                    _M_impl._M_start);
  }
  return;
}

// ============================================================================
// KItemList::UnequipRemove
// Address : 0x0807e0b0  |  Size: 198 bytes
// Symbol  : _ZN9KItemList13UnequipRemoveEii
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL UnequipRemove(KItemList * this, int nIdx, int nPos) */

BOOL __thiscall KItemList::UnequipRemove(KItemList *this,int nIdx,int nPos)

{
  BOOL BVar1;
  KITEM_CONSUME *pKVar2;
  BOOL BVar3;
  KITEM_CONSUME *pKVar4;
  vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_> local_18;
  
                    /* Unresolved local var: vector<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>
                       vecItems@[???]
                       Unresolved local var:
                       __normal_iterator<const_KITEM_CONSUME*,std::vector<KITEM_CONSUME,_std::allocator<KITEM_CONSUME>_>_>
                       it@[???] */
  local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_start =
       (KITEM_CONSUME *)0x0;
  local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_finish =
       (KITEM_CONSUME *)0x0;
  local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl.
  _M_end_of_storage = (KITEM_CONSUME *)0x0;
                    /* try { // try from 0807e0e8 to 0807e135 has its CatchHandler @ 0807e15d */
  BVar1 = Unequip(this,nIdx,nPos,&local_18);
  BVar3 = 0;
  if (BVar1 != 0) {
    if (local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_start
        != local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl.
           _M_finish) {
      pKVar2 = local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl.
               _M_start;
      do {
        pKVar4 = pKVar2 + 1;
        Remove(this,pKVar2->nItemIdx);
        KItemSet::Remove(&::::ItemSet,pKVar2->nItemIdx,this->m_PlayerIdx,pKVar2->nMode,1);
        pKVar2 = pKVar4;
      } while (local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl.
               _M_finish != pKVar4);
    }
    BVar3 = 1;
  }
  if (local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>._M_impl._M_start !=
      (KITEM_CONSUME *)0x0) {
    operator_delete(local_18.super__Vector_base<KITEM_CONSUME,std::allocator<KITEM_CONSUME>_>.
                    _M_impl._M_start);
  }
  return BVar3;
}

// ============================================================================
// KItemList::ExchangeItemHand
// Address : 0x0807e180  |  Size: 4630 bytes
// Symbol  : _ZN9KItemList16ExchangeItemHandEP7ItemPosS1_
// ============================================================================
/* DWARF original prototype: void ExchangeItemHand(KItemList * this, anon_struct.dwarf_236924 *
   SrcPos, anon_struct.dwarf_236924 * DesPos) */

void __thiscall
KItemList::ExchangeItemHand
          (KItemList *this,anon_struct_dwarf_236924 *SrcPos,anon_struct_dwarf_236924 *DesPos)

{
  uint nPlace;
  int iVar1;
  int iVar2;
  BOOL BVar3;
  int iVar4;
  KInventory *pKVar5;
  KItem *pKVar6;
  int local_90;
  undefined1 local_7b;
  SViewItemInfo local_7a;
  undefined2 local_3a;
  undefined2 local_38;
  undefined1 local_36;
  undefined1 local_35;
  undefined1 local_34;
  int local_33;
  int local_2f;
  undefined1 local_2b;
  undefined2 local_2a;
  undefined2 local_28;
  void *local_26;
  undefined1 local_22;
  undefined1 local_21;
  undefined1 local_20;
  undefined1 local_1f;
  undefined1 local_1e;
  undefined1 local_1d;
  undefined1 local_1c;
  undefined1 local_1b;
  DWORD local_1a;
  undefined1 local_16;
  DWORD local_15;
  undefined1 local_11;
  
                    /* Unresolved local var: int nTempHand@[???]
                       Unresolved local var: int nEquipIdx1@[???]
                       Unresolved local var: int nOreIdx1@[???]
                       Unresolved local var: PLAYER_MOVE_ITEM_SYNC sMove@[???] */
  iVar2 = SrcPos->nPlace;
  if (iVar2 != DesPos->nPlace) {
    return;
  }
  local_22 = 0x62;
  local_20 = (undefined1)iVar2;
  iVar4 = SrcPos->nX;
  local_1f = (undefined1)iVar4;
  iVar1 = SrcPos->nY;
  local_21 = (undefined1)iVar1;
  local_1d = (undefined1)DesPos->nX;
  local_1e = (undefined1)DesPos->nY;
  local_1c = local_20;
  switch(iVar2) {
  case 1:
    g_DebugLog("%s exchange item error",::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].Name);
    return;
  case 2:
    BVar3 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx);
    if (BVar3 != 0) {
      return;
    }
    if ((this->m_nSetPassword != 0) && (this->m_nLockFlag != 0)) {
      return;
    }
    nPlace = SrcPos->nX;
    if (0xe < nPlace) {
      return;
    }
    iVar2 = DesPos->nX;
    if (iVar2 < 0) {
      return;
    }
    if (0xe < iVar2) {
      return;
    }
    iVar4 = this->m_EquipItem[nPlace].nItemIndex;
    if (this->m_Hand == 0) {
      if (iVar4 != 0) {
        BVar3 = CanUnEquip(this,::::Item + iVar4,nPlace);
        if (BVar3 == 0) {
          return;
        }
        UnequipRemove(this,iVar4,SrcPos->nX);
      }
    }
    else {
      BVar3 = CanEquip(this,this->m_Hand,iVar2);
      if (BVar3 == 0) break;
      if (iVar4 != 0) {
        BVar3 = CanUnEquip(this,::::Item + iVar4,SrcPos->nX);
        if (BVar3 == 0) {
          return;
        }
        UnequipRemove(this,iVar4,SrcPos->nX);
      }
      Equip(this,this->m_Hand,DesPos->nX);
    }
    iVar2 = FindSame(this,iVar4);
    if (iVar2 < 1) {
      this->m_Hand = 0;
    }
    else {
      this->m_Hand = iVar4;
      iVar2 = FindSame(this,iVar4);
      this->m_Items[iVar2].nPlace = 1;
    }
    goto LAB_0807eaa1;
  case 3:
  case 0x17:
    pKVar5 = this->m_Room + ((iVar2 != 0x17) - 1 & 0xe);
    iVar2 = KInventory::FindItem(pKVar5,iVar4,iVar1);
    if (iVar2 < 0) {
      return;
    }
    if (iVar2 != 0) {
      if (((this->m_Hand != 0) &&
          (BVar3 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx), BVar3 == 0)) &&
         ((::::Item[iVar2].m_CommonAttrib.bStack != 0 &&
          ((::::Item[this->m_Hand].m_CommonAttrib.bStack != 0 &&
           (BVar3 = KItem::IsSameForStackWith(::::Item + iVar2,::::Item + this->m_Hand), BVar3 != 0)
           ))))) {
LAB_0807ec0a:
        StackItem(this,iVar2,this->m_Hand);
        break;
      }
      BVar3 = KInventory::PickUpItem
                        (pKVar5,iVar2,SrcPos->nX,SrcPos->nY,::::Item[iVar2].m_CommonAttrib.nWidth,
                         ::::Item[iVar2].m_CommonAttrib.nHeight);
      if (BVar3 == 0) {
        return;
      }
    }
    iVar4 = this->m_Hand;
    if (iVar4 != 0) {
      BVar3 = KInventory::PlaceItem
                        (pKVar5,DesPos->nX,DesPos->nY,iVar4,::::Item[iVar4].m_CommonAttrib.nWidth,
                         ::::Item[iVar4].m_CommonAttrib.nHeight,1);
      if (BVar3 == 0) {
        KInventory::PlaceItem
                  (pKVar5,SrcPos->nX,SrcPos->nY,iVar2,::::Item[iVar2].m_CommonAttrib.nWidth,
                   ::::Item[iVar2].m_CommonAttrib.nHeight,0);
        break;
      }
                    /* Unresolved local var: int nListIdx@[???] */
      iVar4 = FindSame(this,this->m_Hand);
      iVar4 = (int)this->m_EquipItem + iVar4 * 0x14 + -0xc;
      *(int *)(iVar4 + 0x88) = SrcPos->nPlace;
      goto LAB_0807e5c3;
    }
LAB_0807eacc:
    iVar4 = FindSame(this,iVar2);
    if ((iVar2 != 0) && (iVar4 != 0)) {
      this->m_Items[iVar4].nPlace = 1;
      this->m_Hand = iVar2;
    }
LAB_0807eaa1:
                    /* Unresolved local var: int nListIdx@[???] */
    KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_22,7);
    break;
  case 4:
    BVar3 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx);
    if (BVar3 != 0) {
      return;
    }
    if (::::Player[this->m_PlayerIdx].m_BuyInfo.m_nBuyIdx != -2) {
      return;
    }
    if ((this->m_nSetPassword != 0) && (this->m_nLockFlag != 0)) {
      return;
    }
    pKVar5 = this->m_Room + 1;
    iVar2 = KInventory::FindItem(pKVar5,SrcPos->nX,SrcPos->nY);
    if (iVar2 < 0) {
      return;
    }
    if (iVar2 != 0) {
      if ((((this->m_Hand != 0) && (::::Item[iVar2].m_CommonAttrib.bStack != 0)) &&
          (::::Item[this->m_Hand].m_CommonAttrib.bStack != 0)) &&
         (BVar3 = KItem::IsSameForStackWith(::::Item + iVar2,::::Item + this->m_Hand), BVar3 != 0))
      goto LAB_0807ec0a;
      BVar3 = KInventory::PickUpItem
                        (pKVar5,iVar2,SrcPos->nX,SrcPos->nY,::::Item[iVar2].m_CommonAttrib.nWidth,
                         ::::Item[iVar2].m_CommonAttrib.nHeight);
      if (BVar3 == 0) {
        return;
      }
    }
    iVar4 = this->m_Hand;
    if (iVar4 == 0) goto LAB_0807eacc;
    BVar3 = KInventory::PlaceItem
                      (pKVar5,DesPos->nX,DesPos->nY,iVar4,::::Item[iVar4].m_CommonAttrib.nWidth,
                       ::::Item[iVar4].m_CommonAttrib.nHeight,1);
    if (BVar3 == 0) {
      KInventory::PlaceItem
                (pKVar5,SrcPos->nX,SrcPos->nY,iVar2,::::Item[iVar2].m_CommonAttrib.nWidth,
                 ::::Item[iVar2].m_CommonAttrib.nHeight,0);
      break;
    }
    iVar4 = FindSame(this,this->m_Hand);
    iVar4 = (int)this->m_EquipItem + iVar4 * 0x14 + -0xc;
    *(undefined4 *)(iVar4 + 0x88) = 4;
    goto LAB_0807e5c3;
  case 5:
    BVar3 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx);
    if (BVar3 == 0) {
      return;
    }
    if ((this->m_Hand != 0) &&
       (((pKVar6 = ::::Item + this->m_Hand, pKVar6->m_nBindState != 0 ||
         ((pKVar6->m_forbitProp).bForbitTrade != '\0')) ||
        (((pKVar6->m_CommonAttrib).nItemGenre == 4 && ((pKVar6->m_CommonAttrib).nParticularType < 1)
         ))))) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      local_2b = 0x86;
      local_26 = (void *)0x0;
      local_28 = 0xe;
      local_2a = 4;
                    /* try { // try from 0807eb3c to 0807eb40 has its CatchHandler @ 0807f37d */
      KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_2b,5);
      if (local_26 == (void *)0x0) {
        return;
      }
      operator_delete__(local_26);
      return;
    }
    pKVar5 = this->m_Room + 2;
    iVar2 = KInventory::FindItem(pKVar5,SrcPos->nX,SrcPos->nY);
    if (iVar2 < 0) {
      return;
    }
    if ((iVar2 != 0) &&
       (BVar3 = KInventory::PickUpItem
                          (pKVar5,iVar2,SrcPos->nX,SrcPos->nY,::::Item[iVar2].m_CommonAttrib.nWidth,
                           ::::Item[iVar2].m_CommonAttrib.nHeight), BVar3 == 0)) {
      return;
    }
    iVar4 = this->m_Hand;
    if (iVar4 == 0) {
                    /* Unresolved local var: int nListIdx@[???] */
      if (iVar2 == 0) {
        KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_22,7);
        FindSame(this,0);
      }
      else {
                    /* Unresolved local var: ITEM_REMOVE_SYNC sRemove@[???] */
        local_1b = 0x60;
        local_1a = ::::Item[iVar2].m_dwID;
        KPlayer::SendData(::::Player + ::::Player[this->m_PlayerIdx].m_cTrade.m_nTradeDest,&local_1b
                          ,5);
        KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_22,7);
        iVar4 = FindSame(this,iVar2);
        if (iVar4 != 0) {
          this->m_Items[iVar4].nPlace = 1;
          this->m_Hand = iVar2;
        }
      }
    }
    else {
      BVar3 = KInventory::PlaceItem
                        (pKVar5,DesPos->nX,DesPos->nY,iVar4,::::Item[iVar4].m_CommonAttrib.nWidth,
                         ::::Item[iVar4].m_CommonAttrib.nHeight,1);
      if (BVar3 == 0) {
        KInventory::PlaceItem
                  (pKVar5,SrcPos->nX,SrcPos->nY,iVar2,::::Item[iVar2].m_CommonAttrib.nWidth,
                   ::::Item[iVar2].m_CommonAttrib.nHeight,0);
      }
      else {
                    /* Unresolved local var: int nListIdx@[???]
                       Unresolved local var: ITEM_SYNC sItem@[???] */
        iVar4 = FindSame(this,this->m_Hand);
        this->m_Items[iVar4].nPlace = 5;
        this->m_Items[iVar4].nX = DesPos->nX;
        this->m_Items[iVar4].nY = DesPos->nY;
        if (iVar2 != 0) {
                    /* Unresolved local var: ITEM_REMOVE_SYNC sRemove@[???] */
          local_16 = 0x60;
          local_15 = ::::Item[iVar2].m_dwID;
          KPlayer::SendData(::::Player + ::::Player[this->m_PlayerIdx].m_cTrade.m_nTradeDest,
                            &local_16,5);
        }
        local_7b = 0x5f;
        gMakeSyncItem_Info(&local_7a,::::Item + this->m_Hand);
        iVar4 = this->m_Hand;
        local_3a = (undefined2)::::Item[iVar4].m_nMaxDurability;
        local_38 = (undefined2)::::Item[iVar4].m_nCurrentDur;
        local_7a.m_btExParam0 = ::::Item[iVar4].m_arybtExParam[0];
        local_7a.m_btExParam1 = ::::Item[iVar4].m_arybtExParam[1];
        local_36 = 6;
        local_34 = (undefined1)DesPos->nX;
        local_35 = (undefined1)DesPos->nY;
        local_33 = ::::Item[iVar4].m_CommonAttrib.nWidth;
        local_2f = ::::Item[iVar4].m_CommonAttrib.nHeight;
        pKVar6 = ::::Item + iVar4;
        if (((pKVar6->m_CommonAttrib).nItemGenre == 0) &&
           ((pKVar6->m_CommonAttrib).nDetailType == 0xb)) {
                    /* Unresolved local var: DWORD dwLeftUsageTime@[???] */
          if (pKVar6->m_dwLeftUsageTime != 0xffffffff) {
            local_38 = 0xffff;
            local_3a = (undefined2)pKVar6->m_dwLeftUsageTime;
          }
          if (::::Item[iVar4].m_aryBaseAttrib[6].nAttribType == 0xbb) {
            local_7a.m_MagicLevel[0] = ::::Item[iVar4].m_aryBaseAttrib[0].nValue[0];
            local_7a.m_MagicLevel[1] = ::::Item[iVar4].m_aryBaseAttrib[6].nValue[0];
          }
        }
        KPlayer::SendData(::::Player + ::::Player[this->m_PlayerIdx].m_cTrade.m_nTradeDest,&local_7b
                          ,0x50);
        KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_22,7);
        this->m_Hand = iVar2;
        iVar4 = FindSame(this,iVar2);
        if (iVar4 != 0) {
          iVar2 = FindSame(this,iVar2);
          this->m_Items[iVar2].nPlace = 1;
        }
      }
    }
    break;
  case 7:
    if (this->m_Hand != 0) {
      return;
    }
                    /* Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: int nMyIdx@[???] */
    pKVar5 = this->m_Room + 5;
    iVar2 = KInventory::FindItem(pKVar5,iVar4,iVar1);
    iVar4 = FindSame(this,iVar2);
    if (iVar2 == 0) {
      return;
    }
    if (iVar4 == 0) {
      return;
    }
    if (this->m_Items[iVar4].nPlace != 7) {
      return;
    }
    BVar3 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx);
    if (BVar3 != 0) {
      return;
    }
    if (this->m_Hand != 0) {
      pKVar6 = ::::Item + this->m_Hand;
      if ((1 < (pKVar6->m_CommonAttrib).nWidth) || (1 < (pKVar6->m_CommonAttrib).nHeight)) {
                    /* Unresolved local var: BYTE byFinished@[???] */
        local_11 = 0x8e;
        KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_11,1);
        return;
      }
      BVar3 = KInventory::CheckSameParticularType
                        (pKVar5,(pKVar6->m_CommonAttrib).nItemGenre,
                         (pKVar6->m_CommonAttrib).nDetailType,
                         (pKVar6->m_CommonAttrib).nParticularType);
      if (BVar3 != 0) {
                    /* Unresolved local var: BYTE byFinished@[???] */
        local_11 = 0x8e;
        KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_11,1);
        return;
      }
    }
    iVar2 = KInventory::FindItem(pKVar5,SrcPos->nX,SrcPos->nY);
    if (iVar2 < 0) {
      return;
    }
    if ((iVar2 != 0) &&
       (BVar3 = KInventory::PickUpItem
                          (pKVar5,iVar2,SrcPos->nX,SrcPos->nY,::::Item[iVar2].m_CommonAttrib.nWidth,
                           ::::Item[iVar2].m_CommonAttrib.nHeight), BVar3 == 0)) {
      return;
    }
    iVar4 = this->m_Hand;
    if (iVar4 == 0) {
                    /* Unresolved local var: int nListIdx@[???] */
      iVar4 = FindSame(this,iVar2);
      if ((iVar2 != 0) && (iVar4 != 0)) {
        this->m_Items[iVar4].nPlace = 1;
        this->m_Hand = iVar2;
      }
      KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_22,7);
      break;
    }
                    /* Unresolved local var: BOOL bPlaced@[???] */
    pKVar6 = ::::Item + iVar4;
    iVar1 = (pKVar6->m_CommonAttrib).nItemGenre;
    if ((((iVar1 != 1) && (iVar1 != 5)) &&
        ((iVar1 != 6 || (pKVar6->m_aryBaseAttrib[4].nValue[0] == 0)))) ||
       (BVar3 = KInventory::PlaceItem
                          (pKVar5,DesPos->nX,DesPos->nY,iVar4,(pKVar6->m_CommonAttrib).nWidth,
                           (pKVar6->m_CommonAttrib).nHeight,1), BVar3 == 0)) {
      KInventory::PlaceItem
                (pKVar5,SrcPos->nX,SrcPos->nY,iVar2,::::Item[iVar2].m_CommonAttrib.nWidth,
                 ::::Item[iVar2].m_CommonAttrib.nHeight,0);
      break;
    }
                    /* Unresolved local var: int nListIdx@[???] */
    iVar4 = FindSame(this,this->m_Hand);
    iVar4 = (int)this->m_EquipItem + iVar4 * 0x14 + -0xc;
    *(undefined4 *)(iVar4 + 0x88) = 7;
LAB_0807e5c3:
                    /* Unresolved local var: int nListIdx@[???] */
    *(int *)(iVar4 + 0x8c) = DesPos->nX;
    *(int *)(iVar4 + 0x90) = DesPos->nY;
    this->m_Hand = iVar2;
    iVar2 = FindSame(this,iVar2);
    this->m_Items[iVar2].nPlace = 1;
    KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_22,7);
    break;
  case 9:
  case 10:
  case 0xb:
                    /* Unresolved local var: int room@[???]
                       Unresolved local var: int nPos@[???]
                       Unresolved local var: int nRoom@[???] */
    if (::::Player[this->m_PlayerIdx].m_BuyInfo.m_nBuyIdx != -2) {
      return;
    }
    if (iVar2 == 9) {
      local_90 = 7;
    }
    else if (8 < iVar2) {
      if (iVar2 == 10) {
        local_90 = 8;
      }
      else if (iVar2 == 0xb) {
        local_90 = 9;
      }
    }
    if (this->m_Room[local_90].m_nGainFlag == 0) {
      return;
    }
    BVar3 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx);
    if (BVar3 != 0) {
      return;
    }
    if ((this->m_nSetPassword != 0) && (this->m_nLockFlag != 0)) {
      return;
    }
    pKVar5 = this->m_Room + local_90;
    iVar4 = KInventory::FindItem(pKVar5,SrcPos->nX,SrcPos->nY);
    if (iVar4 < 0) {
      return;
    }
    if (iVar4 != 0) {
      if ((((this->m_Hand != 0) && (::::Item[iVar4].m_CommonAttrib.bStack != 0)) &&
          (::::Item[this->m_Hand].m_CommonAttrib.bStack != 0)) &&
         (BVar3 = KItem::IsSameForStackWith(::::Item + iVar4,::::Item + this->m_Hand), BVar3 != 0))
      {
        StackItem(this,iVar4,this->m_Hand);
        break;
      }
      BVar3 = KInventory::PickUpItem
                        (pKVar5,iVar4,SrcPos->nX,SrcPos->nY,::::Item[iVar4].m_CommonAttrib.nWidth,
                         ::::Item[iVar4].m_CommonAttrib.nHeight);
      if (BVar3 == 0) {
        return;
      }
    }
    iVar1 = this->m_Hand;
    if (iVar1 == 0) {
                    /* Unresolved local var: int nListIdx@[???] */
      iVar2 = FindSame(this,iVar4);
      if ((iVar4 != 0) && (iVar2 != 0)) {
        this->m_Items[iVar2].nPlace = 1;
        this->m_Hand = iVar4;
      }
      KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_22,7);
    }
    else {
      BVar3 = KInventory::PlaceItem
                        (pKVar5,DesPos->nX,DesPos->nY,iVar1,::::Item[iVar1].m_CommonAttrib.nWidth,
                         ::::Item[iVar1].m_CommonAttrib.nHeight,1);
      if (BVar3 == 0) {
        KInventory::PlaceItem
                  (pKVar5,SrcPos->nX,SrcPos->nY,iVar4,::::Item[iVar4].m_CommonAttrib.nWidth,
                   ::::Item[iVar4].m_CommonAttrib.nHeight,0);
      }
      else {
                    /* Unresolved local var: int nListIdx@[???] */
        iVar1 = FindSame(this,this->m_Hand);
        this->m_Items[iVar1].nPlace = iVar2;
        this->m_Items[iVar1].nX = DesPos->nX;
        this->m_Items[iVar1].nY = DesPos->nY;
        this->m_Hand = iVar4;
        iVar2 = FindSame(this,iVar4);
        this->m_Items[iVar2].nPlace = 1;
        KPlayer::SendData(::::Player + this->m_PlayerIdx,&local_22,7);
      }
    }
  }
  if (::::Npc[::::Player[this->m_PlayerIdx].m_nIndex].m_eDoing == do_sit) {
    KNpc::SendCommand(::::Npc + ::::Player[this->m_PlayerIdx].m_nIndex,do_stand,0,0,0);
  }
  return;
}

// ============================================================================
// KItemList::ExchangeItem
// Address : 0x0807f3a0  |  Size: 25 bytes
// Symbol  : _ZN9KItemList12ExchangeItemEP7ItemPosS1_
// ============================================================================
/* DWARF original prototype: void ExchangeItem(KItemList * this, anon_struct.dwarf_236924 * SrcPos,
   anon_struct.dwarf_236924 * DesPos) */

void __thiscall
KItemList::ExchangeItem
          (KItemList *this,anon_struct_dwarf_236924 *SrcPos,anon_struct_dwarf_236924 *DesPos)

{
                    /* Unresolved local var: int nOldHand@[???] */
  if ((SrcPos == (anon_struct_dwarf_236924 *)0x0) || (DesPos == (anon_struct_dwarf_236924 *)0x0)) {
    return;
  }
  ExchangeItemHand(this,SrcPos,DesPos);
  return;
}

// ============================================================================
// KItemList::AutoEquip
// Address : 0x0807f3c0  |  Size: 426 bytes
// Symbol  : _ZN9KItemList9AutoEquipEi
// ============================================================================
/* DWARF original prototype: int AutoEquip(KItemList * this, int nID) */

int __thiscall KItemList::AutoEquip(KItemList *this,int nID)

{
  int nIdx;
  uint nPlace;
  BOOL BVar1;
  int iVar2;
  POINT local_18;
  
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nEquipPlace@[???] */
  nIdx = SearchID(this,nID);
  if (((nIdx == 0) ||
      (nPlace = GetEquipPlace(::::Item[nIdx].m_CommonAttrib.nDetailType), 0xe < nPlace)) ||
     (BVar1 = CanEquip(this,nIdx,nPlace), BVar1 == 0)) {
                    /* Unresolved local var: POINT Pos@[???]
                       Unresolved local var: int nOldEquipIdx@[???] */
    return 0;
  }
  iVar2 = this->m_EquipItem[nPlace].nItemIndex;
  if (0 < iVar2) {
    if (nIdx == iVar2) {
      return 0;
    }
    BVar1 = KInventory::FindRoom
                      (this->m_Room,::::Item[iVar2].m_CommonAttrib.nWidth,
                       ::::Item[iVar2].m_CommonAttrib.nHeight,&local_18);
    if (BVar1 == 0) {
      return 0;
    }
    UnequipRemove(this,iVar2,nPlace);
    Remove(this,iVar2);
    Add(this,iVar2,3,local_18.x,local_18.y,0);
  }
  Remove(this,nIdx);
  iVar2 = Add(this,nIdx,2,nPlace,0,0);
  if (iVar2 == 0) {
    KInventory::FindRoom
              (this->m_Room,::::Item[nIdx].m_CommonAttrib.nWidth,
               ::::Item[nIdx].m_CommonAttrib.nHeight,&local_18);
    Add(this,nIdx,3,local_18.x,local_18.y,0);
    return 1;
  }
  return 1;
}

// ============================================================================
// KItemList::AutoLoseItemFromEquipmentRoom
// Address : 0x0807f570  |  Size: 1780 bytes
// Symbol  : _ZN9KItemList29AutoLoseItemFromEquipmentRoomEi
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: void AutoLoseItemFromEquipmentRoom(KItemList * this, int nRate) */

void __thiscall KItemList::AutoLoseItemFromEquipmentRoom(KItemList *this,int nRate)

{
  KMapPos MapPos;
  anon_struct_dwarf_44a9d2 sItemInfo;
  BOOL BVar1;
  KItem *pKVar2;
  UINT UVar3;
  int iVar4;
  uint uVar5;
  int iVar6;
  int iVar7;
  char acStackY_21c [128];
  int in_stack_fffffe84;
  int in_stack_fffffe88;
  int in_stack_fffffe8c;
  int in_stack_fffffe90;
  int in_stack_fffffe94;
  char *in_stack_fffffe98;
  int in_stack_fffffe9c;
  UINT in_stack_fffffea0;
  int in_stack_fffffea4;
  int in_stack_fffffea8;
  int in_stack_fffffeac;
  int in_stack_fffffeb0;
  int in_stack_fffffeb4;
  int in_stack_fffffeb8;
  int in_stack_fffffebc;
  int in_stack_fffffec0;
  int in_stack_fffffec4;
  int in_stack_fffffec8;
  int in_stack_fffffecc;
  int in_stack_fffffed0;
  int in_stack_fffffed4;
  uint in_stack_fffffed8;
  int in_stack_fffffedc;
  undefined1 in_stack_fffffee0 [16];
  int nPos;
  int local_bc;
  int local_b8;
  int local_b4;
  anon_struct_dwarf_44a9d2 local_b0;
  KMapPos local_44;
  undefined1 local_29;
  ushort uStack_28;
  undefined1 uStack_26;
  undefined1 uStack_25;
  undefined4 *local_24;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???]
                       Unresolved local var: KMapPos sMapPos@[???]
                       Unresolved local var: int nObj@[???]
                       Unresolved local var: anon_struct.dwarf_23bf41 sInfo@[???] */
  BVar1 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx);
  if ((BVar1 == 0) && (nRate - 1U < 1000)) {
    iVar7 = 0;
    local_14 = 0;
    local_18 = 0;
    nPos = 0;
    local_bc = in_stack_fffffeac;
    local_b8 = in_stack_fffffedc;
    while (iVar7 = KInventory::GetNextItem(this->m_Room,iVar7,local_14,local_18,&local_14,&local_18)
          , iVar7 != 0) {
      pKVar2 = ::::Item + iVar7;
      if ((((pKVar2->m_nBindState == 0) && ((pKVar2->m_forbitProp).bForbitDrop == '\0')) &&
          (iVar6 = (pKVar2->m_CommonAttrib).nItemGenre, iVar6 != 4)) && (iVar6 != 7)) {
        ::::ItemSet.m_sLoseItemFromEquipmentRoom[nPos].nIdx = iVar7;
        ::::ItemSet.m_sLoseItemFromEquipmentRoom[nPos].nPlace = 3;
        ::::ItemSet.m_sLoseItemFromEquipmentRoom[nPos].nX = local_14;
        ::::ItemSet.m_sLoseItemFromEquipmentRoom[nPos].nY = local_18;
        nPos = nPos + 1;
      }
    }
                    /* Unresolved local var: int i@[???] */
    if ((nPos != 0) && (0 < nPos)) {
      iVar7 = 0;
      local_b4 = 0;
      do {
        UVar3 = g_Random(1000);
        if ((int)UVar3 < nRate) {
          iVar6 = *(int *)((int)&::::ItemSet.m_sLoseItemFromEquipmentRoom[0].nIdx + local_b4);
          KPlayer::GetAboutPos(::::Player + this->m_PlayerIdx,&local_44);
          BVar1 = Remove(this,iVar6);
          if (BVar1 != 0) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
            KObjSet::MakeObjItemInfo(iVar6,&local_b0);
            for (uVar5 = 0; uVar5 < 0x6c; uVar5 = uVar5 + 1) {
              acStackY_21c[uVar5 + 0xa0] = local_b0.m_szName[uVar5 - 0x1c];
            }
            MapPos.nRegion = local_44.nRegion;
            MapPos.nSubWorld = local_44.nSubWorld;
            MapPos.nMapX = local_44.nMapX;
            MapPos.nMapY = local_44.nMapY;
            MapPos.nOffX = local_44.nOffX;
            MapPos.nOffY = local_44.nOffY;
            sItemInfo.m_nCount = in_stack_fffffe88;
            sItemInfo.m_nItemID = in_stack_fffffe84;
            sItemInfo.m_nItemWidth = in_stack_fffffe8c;
            sItemInfo.m_nItemHeight = in_stack_fffffe90;
            sItemInfo.m_nColorID = in_stack_fffffe94;
            sItemInfo.m_nMovieFlag = (int)in_stack_fffffe98;
            sItemInfo.m_nSoundFlag = in_stack_fffffe9c;
            sItemInfo.m_szName[0] = (char)in_stack_fffffea0;
            sItemInfo.m_szName[1] = (char)(in_stack_fffffea0 >> 8);
            sItemInfo.m_szName[2] = (char)(in_stack_fffffea0 >> 0x10);
            sItemInfo.m_szName[3] = (char)(in_stack_fffffea0 >> 0x18);
            sItemInfo.m_szName[4] = (char)in_stack_fffffea4;
            sItemInfo.m_szName[5] = (char)((uint)in_stack_fffffea4 >> 8);
            sItemInfo.m_szName[6] = (char)((uint)in_stack_fffffea4 >> 0x10);
            sItemInfo.m_szName[7] = (char)((uint)in_stack_fffffea4 >> 0x18);
            sItemInfo.m_szName[8] = (char)in_stack_fffffea8;
            sItemInfo.m_szName[9] = (char)((uint)in_stack_fffffea8 >> 8);
            sItemInfo.m_szName[10] = (char)((uint)in_stack_fffffea8 >> 0x10);
            sItemInfo.m_szName[0xb] = (char)((uint)in_stack_fffffea8 >> 0x18);
            sItemInfo.m_szName[0xc] = (char)local_bc;
            sItemInfo.m_szName[0xd] = (char)((uint)local_bc >> 8);
            sItemInfo.m_szName[0xe] = (char)((uint)local_bc >> 0x10);
            sItemInfo.m_szName[0xf] = (char)((uint)local_bc >> 0x18);
            sItemInfo.m_szName[0x10] = (char)in_stack_fffffeb0;
            sItemInfo.m_szName[0x11] = (char)((uint)in_stack_fffffeb0 >> 8);
            sItemInfo.m_szName[0x12] = (char)((uint)in_stack_fffffeb0 >> 0x10);
            sItemInfo.m_szName[0x13] = (char)((uint)in_stack_fffffeb0 >> 0x18);
            sItemInfo.m_szName[0x14] = (char)in_stack_fffffeb4;
            sItemInfo.m_szName[0x15] = (char)((uint)in_stack_fffffeb4 >> 8);
            sItemInfo.m_szName[0x16] = (char)((uint)in_stack_fffffeb4 >> 0x10);
            sItemInfo.m_szName[0x17] = (char)((uint)in_stack_fffffeb4 >> 0x18);
            sItemInfo.m_szName[0x18] = (char)in_stack_fffffeb8;
            sItemInfo.m_szName[0x19] = (char)((uint)in_stack_fffffeb8 >> 8);
            sItemInfo.m_szName[0x1a] = (char)((uint)in_stack_fffffeb8 >> 0x10);
            sItemInfo.m_szName[0x1b] = (char)((uint)in_stack_fffffeb8 >> 0x18);
            sItemInfo.m_szName[0x1c] = (char)in_stack_fffffebc;
            sItemInfo.m_szName[0x1d] = (char)((uint)in_stack_fffffebc >> 8);
            sItemInfo.m_szName[0x1e] = (char)((uint)in_stack_fffffebc >> 0x10);
            sItemInfo.m_szName[0x1f] = (char)((uint)in_stack_fffffebc >> 0x18);
            sItemInfo.m_szName[0x20] = (char)in_stack_fffffec0;
            sItemInfo.m_szName[0x21] = (char)((uint)in_stack_fffffec0 >> 8);
            sItemInfo.m_szName[0x22] = (char)((uint)in_stack_fffffec0 >> 0x10);
            sItemInfo.m_szName[0x23] = (char)((uint)in_stack_fffffec0 >> 0x18);
            sItemInfo.m_szName[0x24] = (char)in_stack_fffffec4;
            sItemInfo.m_szName[0x25] = (char)((uint)in_stack_fffffec4 >> 8);
            sItemInfo.m_szName[0x26] = (char)((uint)in_stack_fffffec4 >> 0x10);
            sItemInfo.m_szName[0x27] = (char)((uint)in_stack_fffffec4 >> 0x18);
            sItemInfo.m_szName[0x28] = (char)in_stack_fffffec8;
            sItemInfo.m_szName[0x29] = (char)((uint)in_stack_fffffec8 >> 8);
            sItemInfo.m_szName[0x2a] = (char)((uint)in_stack_fffffec8 >> 0x10);
            sItemInfo.m_szName[0x2b] = (char)((uint)in_stack_fffffec8 >> 0x18);
            sItemInfo.m_szName[0x2c] = (char)in_stack_fffffecc;
            sItemInfo.m_szName[0x2d] = (char)((uint)in_stack_fffffecc >> 8);
            sItemInfo.m_szName[0x2e] = (char)((uint)in_stack_fffffecc >> 0x10);
            sItemInfo.m_szName[0x2f] = (char)((uint)in_stack_fffffecc >> 0x18);
            sItemInfo.m_szName[0x30] = (char)in_stack_fffffed0;
            sItemInfo.m_szName[0x31] = (char)((uint)in_stack_fffffed0 >> 8);
            sItemInfo.m_szName[0x32] = (char)((uint)in_stack_fffffed0 >> 0x10);
            sItemInfo.m_szName[0x33] = (char)((uint)in_stack_fffffed0 >> 0x18);
            sItemInfo.m_szName[0x34] = (char)in_stack_fffffed4;
            sItemInfo.m_szName[0x35] = (char)((uint)in_stack_fffffed4 >> 8);
            sItemInfo.m_szName[0x36] = (char)((uint)in_stack_fffffed4 >> 0x10);
            sItemInfo.m_szName[0x37] = (char)((uint)in_stack_fffffed4 >> 0x18);
            sItemInfo.m_szName[0x38] = (char)in_stack_fffffed8;
            sItemInfo.m_szName[0x39] = (char)(in_stack_fffffed8 >> 8);
            sItemInfo.m_szName[0x3a] = (char)(in_stack_fffffed8 >> 0x10);
            sItemInfo.m_szName[0x3b] = (char)(in_stack_fffffed8 >> 0x18);
            sItemInfo.m_szName[0x3c] = (char)local_b8;
            sItemInfo.m_szName[0x3d] = (char)((uint)local_b8 >> 8);
            sItemInfo.m_szName[0x3e] = (char)((uint)local_b8 >> 0x10);
            sItemInfo.m_szName[0x3f] = (char)((uint)local_b8 >> 0x18);
            sItemInfo.m_szName[0x40] = in_stack_fffffee0[0];
            sItemInfo.m_szName[0x41] = in_stack_fffffee0[1];
            sItemInfo.m_szName[0x42] = in_stack_fffffee0[2];
            sItemInfo.m_szName[0x43] = in_stack_fffffee0[3];
            sItemInfo.m_szName[0x44] = in_stack_fffffee0[4];
            sItemInfo.m_szName[0x45] = in_stack_fffffee0[5];
            sItemInfo.m_szName[0x46] = in_stack_fffffee0[6];
            sItemInfo.m_szName[0x47] = in_stack_fffffee0[7];
            sItemInfo.m_szName[0x48] = in_stack_fffffee0[8];
            sItemInfo.m_szName[0x49] = in_stack_fffffee0[9];
            sItemInfo.m_szName[0x4a] = in_stack_fffffee0[10];
            sItemInfo.m_szName[0x4b] = in_stack_fffffee0[0xb];
            sItemInfo.m_szName[0x4c] = in_stack_fffffee0[0xc];
            sItemInfo.m_szName[0x4d] = in_stack_fffffee0[0xd];
            sItemInfo.m_szName[0x4e] = in_stack_fffffee0[0xe];
            sItemInfo.m_szName[0x4f] = in_stack_fffffee0[0xf];
            iVar4 = KObjSet::Add(&::::ObjSet,::::Item[iVar6].m_CommonAttrib.nObjIdx,MapPos,sItemInfo
                                );
            if (iVar4 < 0) {
              g_LogItemWhenObjFailed(iVar6,this->m_PlayerIdx);
              KItemSet::Remove(&::::ItemSet,iVar6,this->m_PlayerIdx,enumItemCMode_ErrorLost_PK,1);
            }
            else {
              KObj::SetItemBelong(::::Object + iVar4,-1);
            }
            local_24 = (undefined4 *)0x0;
            local_29 = 0x86;
            uStack_26 = 0x1b;
            uStack_25 = 0;
            uStack_28 = 0x54;
                    /* try { // try from 0807f7ac to 0807fbd5 has its CatchHandler @ 0807fc4b */
            local_24 = operator_new__(0x55);
            *local_24 = CONCAT13(uStack_26,CONCAT21(uStack_28,local_29));
            *(undefined1 *)(local_24 + 1) = uStack_25;
            memcpy((void *)((int)local_24 + 5),local_b0.m_szName,0x50);
            KPlayer::SendData(::::Player + this->m_PlayerIdx,local_24,uStack_28 + 1);
            if (::::g_GlobalSetting.m_nLogDeathLostItem == 1) {
                    /* Unresolved local var: int nDefQuality@[???]
                       Unresolved local var: int nDefDetailType@[???] */
              pKVar2 = ::::Item + iVar6;
              in_stack_fffffea4 = (pKVar2->m_CommonAttrib).nItemQuality;
              if (in_stack_fffffea4 == 1) {
                local_bc = (pKVar2->m_CommonAttrib).nRecordIndex;
              }
              else {
                local_bc = (pKVar2->m_CommonAttrib).nDetailType;
              }
                    /* Unresolved local var: int nCount@[???] */
              if (((pKVar2->m_CommonAttrib).bStack == 0) ||
                 (local_b8 = pKVar2->m_nCurrentDur, local_b8 < 1)) {
LAB_0807fbdb:
                local_b8 = 1;
              }
              else {
                iVar6 = pKVar2->m_nMaxDurability;
                if (iVar6 < 1) {
                  iVar6 = 1;
                }
                if (iVar6 < local_b8) goto LAB_0807fbdb;
              }
              in_stack_fffffed8 = (uint)pKVar2->m_arybtExParam[0];
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
              in_stack_fffffed4 = (pKVar2->m_GeneratorParam).nGeneratorLevel[5];
              in_stack_fffffed0 = (pKVar2->m_GeneratorParam).nGeneratorLevel[4];
              in_stack_fffffecc = (pKVar2->m_GeneratorParam).nGeneratorLevel[3];
              in_stack_fffffec8 = (pKVar2->m_GeneratorParam).nGeneratorLevel[2];
              in_stack_fffffec4 = (pKVar2->m_GeneratorParam).nGeneratorLevel[1];
              in_stack_fffffec0 = (pKVar2->m_GeneratorParam).nGeneratorLevel[0];
              in_stack_fffffebc = (pKVar2->m_GeneratorParam).nLuck;
              in_stack_fffffeb8 = (pKVar2->m_CommonAttrib).nSeries;
              in_stack_fffffeb4 = (pKVar2->m_CommonAttrib).nLevel;
              in_stack_fffffeb0 = (pKVar2->m_CommonAttrib).nParticularType;
              in_stack_fffffea8 = (pKVar2->m_CommonAttrib).nItemGenre;
              in_stack_fffffea0 = (pKVar2->m_GeneratorParam).uRandomSeed;
              in_stack_fffffe9c = (pKVar2->m_GeneratorParam).nVersion;
              in_stack_fffffe98 = (pKVar2->m_CommonAttrib).szItemName;
              iVar6 = ::::Player[this->m_PlayerIdx].m_nIndex;
              local_1c = 0;
              KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar6].m_SubWorldIndex,
                                 ::::Npc[iVar6].m_RegionIndex,::::Npc[iVar6].m_MapX,
                                 ::::Npc[iVar6].m_MapY,::::Npc[iVar6].m_OffX,::::Npc[iVar6].m_OffY,
                                 &local_20,&local_1c);
              in_stack_fffffe94 = (int)(((uint)(local_1c >> 0x1f) >> 0x1b) + local_1c) >> 5;
              iVar6 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
              local_1c = 0;
              KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar6].m_SubWorldIndex,
                                 ::::Npc[iVar6].m_RegionIndex,::::Npc[iVar6].m_MapX,
                                 ::::Npc[iVar6].m_MapY,::::Npc[iVar6].m_OffX,::::Npc[iVar6].m_OffY,
                                 &local_1c,&local_20);
              iVar6 = this->m_PlayerIdx;
              iVar4 = ::::Npc[::::Player[iVar6].m_nIndex].m_SubWorldIndex;
              if ((iVar4 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar4)) {
                in_stack_fffffe8c = 0;
              }
              else {
                in_stack_fffffe8c = ::::SubWorld[iVar4].m_SubWorldID;
              }
              in_stack_fffffe90 = (int)(((uint)(local_1c >> 0x1f) >> 0x1b) + local_1c) >> 5;
              in_stack_fffffe84 = ::::g_SubWorldSet.m_tmStruct.tm_min;
              in_stack_fffffe88 = ::::g_SubWorldSet.m_tmStruct.tm_sec;
              KSG_LogFile::printf_t
                        (&::::g_NewLogFile,
                         "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\tItemName[%s]ItemCreate:AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d)\tCount:%d\t"
                         ,::::Player[iVar6].m_AccountName,::::Player[iVar6].m_PlayerName,
                         ::::g_SubWorldSet.m_tmStruct.tm_year,::::g_SubWorldSet.m_tmStruct.tm_mon,
                         ::::g_SubWorldSet.m_tmStruct.tm_mday,::::g_SubWorldSet.m_tmStruct.tm_hour);
              KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_14);
            }
            if (local_24 != (undefined4 *)0x0) {
              operator_delete__(local_24);
            }
            local_24 = (undefined4 *)0x0;
          }
        }
        iVar7 = iVar7 + 1;
        local_b4 = local_b4 + 0x14;
      } while (iVar7 != nPos);
    }
  }
  return;
}

// ============================================================================
// KItemList::AutoLoseEquip
// Address : 0x0807fc70  |  Size: 1592 bytes
// Symbol  : _ZN9KItemList13AutoLoseEquipEv
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: void AutoLoseEquip(KItemList * this) */

void __thiscall KItemList::AutoLoseEquip(KItemList *this)

{
  int *piVar1;
  int iVar2;
  KMapPos MapPos;
  anon_struct_dwarf_44a9d2 sItemInfo;
  KItem *pKVar3;
  BOOL BVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  uint uVar8;
  int iVar9;
  UINT UVar10;
  char acStackY_20c [128];
  undefined4 in_stack_fffffe94;
  undefined4 in_stack_fffffe98;
  undefined4 in_stack_fffffe9c;
  undefined4 in_stack_fffffea0;
  undefined4 in_stack_fffffea4;
  undefined4 in_stack_fffffea8;
  undefined4 in_stack_fffffeac;
  undefined4 in_stack_fffffeb0;
  undefined4 in_stack_fffffeb4;
  undefined4 in_stack_fffffeb8;
  undefined4 in_stack_fffffebc;
  undefined4 in_stack_fffffec0;
  undefined4 in_stack_fffffec4;
  undefined4 in_stack_fffffec8;
  undefined4 in_stack_fffffecc;
  undefined4 in_stack_fffffed0;
  undefined4 in_stack_fffffed4;
  undefined4 in_stack_fffffed8;
  undefined4 in_stack_fffffedc;
  undefined4 in_stack_fffffee0;
  undefined4 in_stack_fffffee4;
  undefined4 in_stack_fffffee8;
  undefined4 in_stack_fffffeec;
  undefined1 in_stack_fffffef0 [16];
  anon_struct_dwarf_44a9d2 local_a8;
  KMapPos local_3c;
  undefined1 local_21;
  ushort uStack_20;
  undefined1 uStack_1e;
  undefined1 uStack_1d;
  undefined4 *local_1c;
  int local_18 [2];
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nPos@[???]
                       Unresolved local var: int nTotalPower@[???]
                       Unresolved local var: int nSelect@[???]
                       Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: KMapPos sMapPos@[???] */
  iVar5 = 0;
  UVar10 = 0;
  iVar6 = 0;
  do {
                    /* Unresolved local var: int nItemIdx@[???] */
    iVar7 = this->m_EquipItem[iVar5].nItemIndex;
    iVar9 = iVar6;
    if ((((0 < iVar7) && (pKVar3 = ::::Item + iVar7, pKVar3->m_nBindState == 0)) &&
        ((pKVar3->m_forbitProp).bForbitDrop == '\0')) &&
       ((iVar2 = (pKVar3->m_CommonAttrib).nItemGenre, iVar2 != 4 && (iVar2 != 7)))) {
      UVar10 = UVar10 + ::::g_nEquipPower[iVar5];
      ::::ItemSet.m_sLoseEquipItem[iVar6].nPlace = iVar6;
      iVar9 = iVar6 + 1;
      ::::ItemSet.m_sLoseEquipItem[iVar6].nIdx = iVar7;
      ::::ItemSet.m_sLoseEquipItem[iVar6].nX = UVar10;
    }
    iVar5 = iVar5 + 1;
    iVar6 = iVar9;
  } while (iVar5 != 0xf);
  if ((UVar10 != 0) && (UVar10 = g_Random(UVar10), 0 < iVar9)) {
    iVar5 = 0;
    iVar7 = 0;
    iVar6 = 0;
    if (::::ItemSet.m_sLoseEquipItem[0].nX <= (int)UVar10) {
      do {
        iVar5 = iVar6 + 1;
        if (iVar5 == iVar9) {
          return;
        }
        piVar1 = (int *)((int)&::::ItemSet.m_sLoseEquipItem[1].nX + iVar7);
        iVar7 = iVar7 + 0x14;
        iVar6 = iVar5;
      } while (*piVar1 <= (int)UVar10);
    }
    iVar6 = ::::ItemSet.m_sLoseEquipItem[iVar5].nIdx;
    KPlayer::GetAboutPos(::::Player + this->m_PlayerIdx,&local_3c);
    BVar4 = Remove(this,iVar6);
    if (BVar4 != 0) {
                    /* Unresolved local var: int nObj@[???]
                       Unresolved local var: anon_struct.dwarf_23bf41 sInfo@[???]
                       Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      KObjSet::MakeObjItemInfo(iVar6,&local_a8);
      for (uVar8 = 0; uVar8 < 0x6c; uVar8 = uVar8 + 1) {
        acStackY_20c[uVar8 + 0xa0] = local_a8.m_szName[uVar8 - 0x1c];
      }
      MapPos.nRegion = local_3c.nRegion;
      MapPos.nSubWorld = local_3c.nSubWorld;
      MapPos.nMapX = local_3c.nMapX;
      MapPos.nMapY = local_3c.nMapY;
      MapPos.nOffX = local_3c.nOffX;
      MapPos.nOffY = local_3c.nOffY;
      sItemInfo.m_nCount = in_stack_fffffe98;
      sItemInfo.m_nItemID = in_stack_fffffe94;
      sItemInfo.m_nItemWidth = in_stack_fffffe9c;
      sItemInfo.m_nItemHeight = in_stack_fffffea0;
      sItemInfo.m_nColorID = in_stack_fffffea4;
      sItemInfo.m_nMovieFlag = in_stack_fffffea8;
      sItemInfo.m_nSoundFlag = in_stack_fffffeac;
      sItemInfo.m_szName[0] = (char)in_stack_fffffeb0;
      sItemInfo.m_szName[1] = (char)((uint)in_stack_fffffeb0 >> 8);
      sItemInfo.m_szName[2] = (char)((uint)in_stack_fffffeb0 >> 0x10);
      sItemInfo.m_szName[3] = (char)((uint)in_stack_fffffeb0 >> 0x18);
      sItemInfo.m_szName[4] = (char)in_stack_fffffeb4;
      sItemInfo.m_szName[5] = (char)((uint)in_stack_fffffeb4 >> 8);
      sItemInfo.m_szName[6] = (char)((uint)in_stack_fffffeb4 >> 0x10);
      sItemInfo.m_szName[7] = (char)((uint)in_stack_fffffeb4 >> 0x18);
      sItemInfo.m_szName[8] = (char)in_stack_fffffeb8;
      sItemInfo.m_szName[9] = (char)((uint)in_stack_fffffeb8 >> 8);
      sItemInfo.m_szName[10] = (char)((uint)in_stack_fffffeb8 >> 0x10);
      sItemInfo.m_szName[0xb] = (char)((uint)in_stack_fffffeb8 >> 0x18);
      sItemInfo.m_szName[0xc] = (char)in_stack_fffffebc;
      sItemInfo.m_szName[0xd] = (char)((uint)in_stack_fffffebc >> 8);
      sItemInfo.m_szName[0xe] = (char)((uint)in_stack_fffffebc >> 0x10);
      sItemInfo.m_szName[0xf] = (char)((uint)in_stack_fffffebc >> 0x18);
      sItemInfo.m_szName[0x10] = (char)in_stack_fffffec0;
      sItemInfo.m_szName[0x11] = (char)((uint)in_stack_fffffec0 >> 8);
      sItemInfo.m_szName[0x12] = (char)((uint)in_stack_fffffec0 >> 0x10);
      sItemInfo.m_szName[0x13] = (char)((uint)in_stack_fffffec0 >> 0x18);
      sItemInfo.m_szName[0x14] = (char)in_stack_fffffec4;
      sItemInfo.m_szName[0x15] = (char)((uint)in_stack_fffffec4 >> 8);
      sItemInfo.m_szName[0x16] = (char)((uint)in_stack_fffffec4 >> 0x10);
      sItemInfo.m_szName[0x17] = (char)((uint)in_stack_fffffec4 >> 0x18);
      sItemInfo.m_szName[0x18] = (char)in_stack_fffffec8;
      sItemInfo.m_szName[0x19] = (char)((uint)in_stack_fffffec8 >> 8);
      sItemInfo.m_szName[0x1a] = (char)((uint)in_stack_fffffec8 >> 0x10);
      sItemInfo.m_szName[0x1b] = (char)((uint)in_stack_fffffec8 >> 0x18);
      sItemInfo.m_szName[0x1c] = (char)in_stack_fffffecc;
      sItemInfo.m_szName[0x1d] = (char)((uint)in_stack_fffffecc >> 8);
      sItemInfo.m_szName[0x1e] = (char)((uint)in_stack_fffffecc >> 0x10);
      sItemInfo.m_szName[0x1f] = (char)((uint)in_stack_fffffecc >> 0x18);
      sItemInfo.m_szName[0x20] = (char)in_stack_fffffed0;
      sItemInfo.m_szName[0x21] = (char)((uint)in_stack_fffffed0 >> 8);
      sItemInfo.m_szName[0x22] = (char)((uint)in_stack_fffffed0 >> 0x10);
      sItemInfo.m_szName[0x23] = (char)((uint)in_stack_fffffed0 >> 0x18);
      sItemInfo.m_szName[0x24] = (char)in_stack_fffffed4;
      sItemInfo.m_szName[0x25] = (char)((uint)in_stack_fffffed4 >> 8);
      sItemInfo.m_szName[0x26] = (char)((uint)in_stack_fffffed4 >> 0x10);
      sItemInfo.m_szName[0x27] = (char)((uint)in_stack_fffffed4 >> 0x18);
      sItemInfo.m_szName[0x28] = (char)in_stack_fffffed8;
      sItemInfo.m_szName[0x29] = (char)((uint)in_stack_fffffed8 >> 8);
      sItemInfo.m_szName[0x2a] = (char)((uint)in_stack_fffffed8 >> 0x10);
      sItemInfo.m_szName[0x2b] = (char)((uint)in_stack_fffffed8 >> 0x18);
      sItemInfo.m_szName[0x2c] = (char)in_stack_fffffedc;
      sItemInfo.m_szName[0x2d] = (char)((uint)in_stack_fffffedc >> 8);
      sItemInfo.m_szName[0x2e] = (char)((uint)in_stack_fffffedc >> 0x10);
      sItemInfo.m_szName[0x2f] = (char)((uint)in_stack_fffffedc >> 0x18);
      sItemInfo.m_szName[0x30] = (char)in_stack_fffffee0;
      sItemInfo.m_szName[0x31] = (char)((uint)in_stack_fffffee0 >> 8);
      sItemInfo.m_szName[0x32] = (char)((uint)in_stack_fffffee0 >> 0x10);
      sItemInfo.m_szName[0x33] = (char)((uint)in_stack_fffffee0 >> 0x18);
      sItemInfo.m_szName[0x34] = (char)in_stack_fffffee4;
      sItemInfo.m_szName[0x35] = (char)((uint)in_stack_fffffee4 >> 8);
      sItemInfo.m_szName[0x36] = (char)((uint)in_stack_fffffee4 >> 0x10);
      sItemInfo.m_szName[0x37] = (char)((uint)in_stack_fffffee4 >> 0x18);
      sItemInfo.m_szName[0x38] = (char)in_stack_fffffee8;
      sItemInfo.m_szName[0x39] = (char)((uint)in_stack_fffffee8 >> 8);
      sItemInfo.m_szName[0x3a] = (char)((uint)in_stack_fffffee8 >> 0x10);
      sItemInfo.m_szName[0x3b] = (char)((uint)in_stack_fffffee8 >> 0x18);
      sItemInfo.m_szName[0x3c] = (char)in_stack_fffffeec;
      sItemInfo.m_szName[0x3d] = (char)((uint)in_stack_fffffeec >> 8);
      sItemInfo.m_szName[0x3e] = (char)((uint)in_stack_fffffeec >> 0x10);
      sItemInfo.m_szName[0x3f] = (char)((uint)in_stack_fffffeec >> 0x18);
      sItemInfo.m_szName[0x40] = in_stack_fffffef0[0];
      sItemInfo.m_szName[0x41] = in_stack_fffffef0[1];
      sItemInfo.m_szName[0x42] = in_stack_fffffef0[2];
      sItemInfo.m_szName[0x43] = in_stack_fffffef0[3];
      sItemInfo.m_szName[0x44] = in_stack_fffffef0[4];
      sItemInfo.m_szName[0x45] = in_stack_fffffef0[5];
      sItemInfo.m_szName[0x46] = in_stack_fffffef0[6];
      sItemInfo.m_szName[0x47] = in_stack_fffffef0[7];
      sItemInfo.m_szName[0x48] = in_stack_fffffef0[8];
      sItemInfo.m_szName[0x49] = in_stack_fffffef0[9];
      sItemInfo.m_szName[0x4a] = in_stack_fffffef0[10];
      sItemInfo.m_szName[0x4b] = in_stack_fffffef0[0xb];
      sItemInfo.m_szName[0x4c] = in_stack_fffffef0[0xc];
      sItemInfo.m_szName[0x4d] = in_stack_fffffef0[0xd];
      sItemInfo.m_szName[0x4e] = in_stack_fffffef0[0xe];
      sItemInfo.m_szName[0x4f] = in_stack_fffffef0[0xf];
      iVar5 = KObjSet::Add(&::::ObjSet,::::Item[iVar6].m_CommonAttrib.nObjIdx,MapPos,sItemInfo);
      if (iVar5 < 0) {
        g_LogItemWhenObjFailed(iVar6,this->m_PlayerIdx);
        KItemSet::Remove(&::::ItemSet,iVar6,this->m_PlayerIdx,enumItemCMode_ErrorLost_PK,1);
      }
      else {
        KObj::SetItemBelong(::::Object + iVar5,-1);
      }
      local_1c = (undefined4 *)0x0;
      local_21 = 0x86;
      uStack_1e = 0x1b;
      uStack_1d = 0;
      uStack_20 = 0x54;
                    /* try { // try from 0807fe16 to 0808022e has its CatchHandler @ 0808028f */
      local_1c = operator_new__(0x55);
      *local_1c = CONCAT13(uStack_1e,CONCAT21(uStack_20,local_21));
      *(undefined1 *)(local_1c + 1) = uStack_1d;
      memcpy((void *)((int)local_1c + 5),local_a8.m_szName,0x50);
      KPlayer::SendData(::::Player + this->m_PlayerIdx,local_1c,uStack_20 + 1);
      if (::::g_GlobalSetting.m_nLogDeathLostItem == 1) {
                    /* Unresolved local var: int nDefQuality@[???]
                       Unresolved local var: int nDefDetailType@[???] */
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
        iVar6 = ::::Player[this->m_PlayerIdx].m_nIndex;
        local_18[1] = 0;
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar6].m_SubWorldIndex,
                           ::::Npc[iVar6].m_RegionIndex,::::Npc[iVar6].m_MapX,::::Npc[iVar6].m_MapY,
                           ::::Npc[iVar6].m_OffX,::::Npc[iVar6].m_OffY,local_18,local_18 + 1);
        iVar6 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
        local_18[1] = 0;
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar6].m_SubWorldIndex,
                           ::::Npc[iVar6].m_RegionIndex,::::Npc[iVar6].m_MapX,::::Npc[iVar6].m_MapY,
                           ::::Npc[iVar6].m_OffX,::::Npc[iVar6].m_OffY,local_18 + 1,local_18);
        KSG_LogFile::printf_t
                  (&::::g_NewLogFile,
                   "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\tItemName[%s]ItemCreate:AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d)\tCount:%d\t"
                   ,::::Player[this->m_PlayerIdx].m_AccountName,
                   ::::Player[this->m_PlayerIdx].m_PlayerName,::::g_SubWorldSet.m_tmStruct.tm_year,
                   ::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday,
                   ::::g_SubWorldSet.m_tmStruct.tm_hour);
        KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_15);
      }
      if (local_1c != (undefined4 *)0x0) {
        operator_delete__(local_1c);
      }
    }
  }
  return;
}

// ============================================================================
// KItemList::ConstantLoseItemFromEquipmentRoom
// Address : 0x080802b0  |  Size: 1790 bytes
// Symbol  : _ZN9KItemList33ConstantLoseItemFromEquipmentRoomEv
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: void ConstantLoseItemFromEquipmentRoom(KItemList * this) */

void __thiscall KItemList::ConstantLoseItemFromEquipmentRoom(KItemList *this)

{
  int iVar1;
  KMapPos MapPos;
  anon_struct_dwarf_44a9d2 sItemInfo;
  BOOL BVar2;
  int iVar3;
  KItem *pKVar4;
  UINT UVar5;
  int iVar6;
  uint uVar7;
  char acStackY_20c [128];
  int in_stack_fffffe94;
  int in_stack_fffffe98;
  int in_stack_fffffe9c;
  int in_stack_fffffea0;
  int in_stack_fffffea4;
  char *in_stack_fffffea8;
  int in_stack_fffffeac;
  UINT in_stack_fffffeb0;
  int in_stack_fffffeb4;
  int in_stack_fffffeb8;
  int in_stack_fffffebc;
  int in_stack_fffffec0;
  int in_stack_fffffec4;
  int in_stack_fffffec8;
  int in_stack_fffffecc;
  int in_stack_fffffed0;
  int in_stack_fffffed4;
  int in_stack_fffffed8;
  int in_stack_fffffedc;
  int in_stack_fffffee0;
  int in_stack_fffffee4;
  uint in_stack_fffffee8;
  int in_stack_fffffeec;
  undefined1 in_stack_fffffef0 [16];
  int local_b8;
  anon_struct_dwarf_44a9d2 local_b0;
  KMapPos local_44;
  undefined1 local_29;
  ushort uStack_28;
  undefined1 uStack_26;
  undefined1 uStack_25;
  undefined4 *local_24;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: BOOL bHasYuXi@[???]
                       Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???]
                       Unresolved local var: KMapPos sMapPos@[???]
                       Unresolved local var: int nObj@[???]
                       Unresolved local var: anon_struct.dwarf_23bf41 sInfo@[???] */
  BVar2 = KPlayer::CheckTrading(::::Player + this->m_PlayerIdx);
  if (BVar2 == 0) {
    iVar3 = KPlayerTask::GetClearVal
                      (&::::Player[this->m_PlayerIdx].m_cTask,::::g_GlobalSetting.m_nYuXiTask);
    if (iVar3 == 1) {
      iVar3 = 0;
      local_14 = 0;
      local_18 = 0;
LAB_08080325:
      iVar3 = KInventory::GetNextItem(this->m_Room,iVar3,local_14,local_18,&local_14,&local_18);
      if (iVar3 != 0) {
        pKVar4 = ::::Item + iVar3;
        if (((((pKVar4->m_nBindState == 0) && ((pKVar4->m_forbitProp).bForbitDrop == '\0')) &&
             (iVar6 = (pKVar4->m_CommonAttrib).nItemGenre, iVar6 != 4)) &&
            ((iVar6 != 7 && (iVar6 == 6)))) &&
           (((pKVar4->m_CommonAttrib).nDetailType == 1 &&
            ((pKVar4->m_CommonAttrib).nParticularType == ::::g_GlobalSetting.m_nYuXiItemID)))) {
          UVar5 = g_Random(1000);
          if ((int)UVar5 < 500) {
            iVar6 = this->m_PlayerIdx;
          }
          else {
            iVar6 = this->m_PlayerIdx;
            if ((::::Npc[::::Player[iVar6].m_nIndex].m_Camp != 0) &&
               (::::Npc[::::Player[iVar6].m_nIndex].m_CurrentCamp != 0)) goto LAB_08080325;
          }
          KPlayerTask::SetClearVal(&::::Player[iVar6].m_cTask,::::g_GlobalSetting.m_nYuXiTask,0);
          KEmpire::OwnSeal(&KEmpire::ms_inst,"");
          KPlayer::GetAboutPos(::::Player + this->m_PlayerIdx,&local_44);
          BVar2 = Remove(this,iVar3);
          if (BVar2 != 0) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
            KObjSet::MakeObjItemInfo(iVar3,&local_b0);
            local_b8 = in_stack_fffffebc;
            for (uVar7 = 0; uVar7 < 0x6c; uVar7 = uVar7 + 1) {
              acStackY_20c[uVar7 + 0xa0] = local_b0.m_szName[uVar7 - 0x1c];
            }
            MapPos.nRegion = local_44.nRegion;
            MapPos.nSubWorld = local_44.nSubWorld;
            MapPos.nMapX = local_44.nMapX;
            MapPos.nMapY = local_44.nMapY;
            MapPos.nOffX = local_44.nOffX;
            MapPos.nOffY = local_44.nOffY;
            sItemInfo.m_nCount = in_stack_fffffe98;
            sItemInfo.m_nItemID = in_stack_fffffe94;
            sItemInfo.m_nItemWidth = in_stack_fffffe9c;
            sItemInfo.m_nItemHeight = in_stack_fffffea0;
            sItemInfo.m_nColorID = in_stack_fffffea4;
            sItemInfo.m_nMovieFlag = (int)in_stack_fffffea8;
            sItemInfo.m_nSoundFlag = in_stack_fffffeac;
            sItemInfo.m_szName[0] = (char)in_stack_fffffeb0;
            sItemInfo.m_szName[1] = (char)(in_stack_fffffeb0 >> 8);
            sItemInfo.m_szName[2] = (char)(in_stack_fffffeb0 >> 0x10);
            sItemInfo.m_szName[3] = (char)(in_stack_fffffeb0 >> 0x18);
            sItemInfo.m_szName[4] = (char)in_stack_fffffeb4;
            sItemInfo.m_szName[5] = (char)((uint)in_stack_fffffeb4 >> 8);
            sItemInfo.m_szName[6] = (char)((uint)in_stack_fffffeb4 >> 0x10);
            sItemInfo.m_szName[7] = (char)((uint)in_stack_fffffeb4 >> 0x18);
            sItemInfo.m_szName[8] = (char)in_stack_fffffeb8;
            sItemInfo.m_szName[9] = (char)((uint)in_stack_fffffeb8 >> 8);
            sItemInfo.m_szName[10] = (char)((uint)in_stack_fffffeb8 >> 0x10);
            sItemInfo.m_szName[0xb] = (char)((uint)in_stack_fffffeb8 >> 0x18);
            sItemInfo.m_szName[0xc] = (char)local_b8;
            sItemInfo.m_szName[0xd] = (char)((uint)local_b8 >> 8);
            sItemInfo.m_szName[0xe] = (char)((uint)local_b8 >> 0x10);
            sItemInfo.m_szName[0xf] = (char)((uint)local_b8 >> 0x18);
            sItemInfo.m_szName[0x10] = (char)in_stack_fffffec0;
            sItemInfo.m_szName[0x11] = (char)((uint)in_stack_fffffec0 >> 8);
            sItemInfo.m_szName[0x12] = (char)((uint)in_stack_fffffec0 >> 0x10);
            sItemInfo.m_szName[0x13] = (char)((uint)in_stack_fffffec0 >> 0x18);
            sItemInfo.m_szName[0x14] = (char)in_stack_fffffec4;
            sItemInfo.m_szName[0x15] = (char)((uint)in_stack_fffffec4 >> 8);
            sItemInfo.m_szName[0x16] = (char)((uint)in_stack_fffffec4 >> 0x10);
            sItemInfo.m_szName[0x17] = (char)((uint)in_stack_fffffec4 >> 0x18);
            sItemInfo.m_szName[0x18] = (char)in_stack_fffffec8;
            sItemInfo.m_szName[0x19] = (char)((uint)in_stack_fffffec8 >> 8);
            sItemInfo.m_szName[0x1a] = (char)((uint)in_stack_fffffec8 >> 0x10);
            sItemInfo.m_szName[0x1b] = (char)((uint)in_stack_fffffec8 >> 0x18);
            sItemInfo.m_szName[0x1c] = (char)in_stack_fffffecc;
            sItemInfo.m_szName[0x1d] = (char)((uint)in_stack_fffffecc >> 8);
            sItemInfo.m_szName[0x1e] = (char)((uint)in_stack_fffffecc >> 0x10);
            sItemInfo.m_szName[0x1f] = (char)((uint)in_stack_fffffecc >> 0x18);
            sItemInfo.m_szName[0x20] = (char)in_stack_fffffed0;
            sItemInfo.m_szName[0x21] = (char)((uint)in_stack_fffffed0 >> 8);
            sItemInfo.m_szName[0x22] = (char)((uint)in_stack_fffffed0 >> 0x10);
            sItemInfo.m_szName[0x23] = (char)((uint)in_stack_fffffed0 >> 0x18);
            sItemInfo.m_szName[0x24] = (char)in_stack_fffffed4;
            sItemInfo.m_szName[0x25] = (char)((uint)in_stack_fffffed4 >> 8);
            sItemInfo.m_szName[0x26] = (char)((uint)in_stack_fffffed4 >> 0x10);
            sItemInfo.m_szName[0x27] = (char)((uint)in_stack_fffffed4 >> 0x18);
            sItemInfo.m_szName[0x28] = (char)in_stack_fffffed8;
            sItemInfo.m_szName[0x29] = (char)((uint)in_stack_fffffed8 >> 8);
            sItemInfo.m_szName[0x2a] = (char)((uint)in_stack_fffffed8 >> 0x10);
            sItemInfo.m_szName[0x2b] = (char)((uint)in_stack_fffffed8 >> 0x18);
            sItemInfo.m_szName[0x2c] = (char)in_stack_fffffedc;
            sItemInfo.m_szName[0x2d] = (char)((uint)in_stack_fffffedc >> 8);
            sItemInfo.m_szName[0x2e] = (char)((uint)in_stack_fffffedc >> 0x10);
            sItemInfo.m_szName[0x2f] = (char)((uint)in_stack_fffffedc >> 0x18);
            sItemInfo.m_szName[0x30] = (char)in_stack_fffffee0;
            sItemInfo.m_szName[0x31] = (char)((uint)in_stack_fffffee0 >> 8);
            sItemInfo.m_szName[0x32] = (char)((uint)in_stack_fffffee0 >> 0x10);
            sItemInfo.m_szName[0x33] = (char)((uint)in_stack_fffffee0 >> 0x18);
            sItemInfo.m_szName[0x34] = (char)in_stack_fffffee4;
            sItemInfo.m_szName[0x35] = (char)((uint)in_stack_fffffee4 >> 8);
            sItemInfo.m_szName[0x36] = (char)((uint)in_stack_fffffee4 >> 0x10);
            sItemInfo.m_szName[0x37] = (char)((uint)in_stack_fffffee4 >> 0x18);
            sItemInfo.m_szName[0x38] = (char)in_stack_fffffee8;
            sItemInfo.m_szName[0x39] = (char)(in_stack_fffffee8 >> 8);
            sItemInfo.m_szName[0x3a] = (char)(in_stack_fffffee8 >> 0x10);
            sItemInfo.m_szName[0x3b] = (char)(in_stack_fffffee8 >> 0x18);
            sItemInfo.m_szName[0x3c] = (char)in_stack_fffffeec;
            sItemInfo.m_szName[0x3d] = (char)((uint)in_stack_fffffeec >> 8);
            sItemInfo.m_szName[0x3e] = (char)((uint)in_stack_fffffeec >> 0x10);
            sItemInfo.m_szName[0x3f] = (char)((uint)in_stack_fffffeec >> 0x18);
            sItemInfo.m_szName[0x40] = in_stack_fffffef0[0];
            sItemInfo.m_szName[0x41] = in_stack_fffffef0[1];
            sItemInfo.m_szName[0x42] = in_stack_fffffef0[2];
            sItemInfo.m_szName[0x43] = in_stack_fffffef0[3];
            sItemInfo.m_szName[0x44] = in_stack_fffffef0[4];
            sItemInfo.m_szName[0x45] = in_stack_fffffef0[5];
            sItemInfo.m_szName[0x46] = in_stack_fffffef0[6];
            sItemInfo.m_szName[0x47] = in_stack_fffffef0[7];
            sItemInfo.m_szName[0x48] = in_stack_fffffef0[8];
            sItemInfo.m_szName[0x49] = in_stack_fffffef0[9];
            sItemInfo.m_szName[0x4a] = in_stack_fffffef0[10];
            sItemInfo.m_szName[0x4b] = in_stack_fffffef0[0xb];
            sItemInfo.m_szName[0x4c] = in_stack_fffffef0[0xc];
            sItemInfo.m_szName[0x4d] = in_stack_fffffef0[0xd];
            sItemInfo.m_szName[0x4e] = in_stack_fffffef0[0xe];
            sItemInfo.m_szName[0x4f] = in_stack_fffffef0[0xf];
            iVar6 = KObjSet::Add(&::::ObjSet,::::Item[iVar3].m_CommonAttrib.nObjIdx,MapPos,sItemInfo
                                );
            if (iVar6 < 0) {
              g_LogItemWhenObjFailed(iVar3,this->m_PlayerIdx);
              KItemSet::Remove(&::::ItemSet,iVar3,this->m_PlayerIdx,enumItemCMode_ErrorLost_PK,1);
            }
            else {
              KObj::SetItemBelong(::::Object + iVar6,-1);
            }
            local_24 = (undefined4 *)0x0;
            local_29 = 0x86;
            uStack_26 = 0x1b;
            uStack_25 = 0;
            uStack_28 = 0x54;
                    /* try { // try from 080804ff to 08080938 has its CatchHandler @ 08080995 */
            local_24 = operator_new__(0x55);
            *local_24 = CONCAT13(uStack_26,CONCAT21(uStack_28,local_29));
            *(undefined1 *)(local_24 + 1) = uStack_25;
            memcpy((void *)((int)local_24 + 5),local_b0.m_szName,0x50);
            KPlayer::SendData(::::Player + this->m_PlayerIdx,local_24,uStack_28 + 1);
            if (::::g_GlobalSetting.m_nLogDeathLostItem == 1) {
                    /* Unresolved local var: int nDefQuality@[???]
                       Unresolved local var: int nDefDetailType@[???] */
              pKVar4 = ::::Item + iVar3;
              in_stack_fffffeb4 = (pKVar4->m_CommonAttrib).nItemQuality;
              if (in_stack_fffffeb4 == 1) {
                local_b8 = (pKVar4->m_CommonAttrib).nRecordIndex;
              }
              else {
                local_b8 = (pKVar4->m_CommonAttrib).nDetailType;
              }
                    /* Unresolved local var: int nCount@[???] */
              if (((pKVar4->m_CommonAttrib).bStack == 0) ||
                 (in_stack_fffffeec = pKVar4->m_nCurrentDur, in_stack_fffffeec < 1)) {
LAB_080805e4:
                in_stack_fffffeec = 1;
              }
              else {
                iVar6 = pKVar4->m_nMaxDurability;
                if (iVar6 < 1) {
                  iVar6 = 1;
                }
                if (iVar6 < in_stack_fffffeec) goto LAB_080805e4;
              }
              in_stack_fffffee8 = (uint)pKVar4->m_arybtExParam[0];
              in_stack_fffffee4 = (pKVar4->m_GeneratorParam).nGeneratorLevel[5];
              in_stack_fffffee0 = (pKVar4->m_GeneratorParam).nGeneratorLevel[4];
              in_stack_fffffedc = (pKVar4->m_GeneratorParam).nGeneratorLevel[3];
              in_stack_fffffed8 = (pKVar4->m_GeneratorParam).nGeneratorLevel[2];
              in_stack_fffffed4 = (pKVar4->m_GeneratorParam).nGeneratorLevel[1];
              in_stack_fffffed0 = (pKVar4->m_GeneratorParam).nGeneratorLevel[0];
              in_stack_fffffecc = (pKVar4->m_GeneratorParam).nLuck;
              in_stack_fffffec8 = (pKVar4->m_CommonAttrib).nSeries;
              in_stack_fffffec4 = (pKVar4->m_CommonAttrib).nLevel;
              in_stack_fffffec0 = (pKVar4->m_CommonAttrib).nParticularType;
              in_stack_fffffeb8 = (pKVar4->m_CommonAttrib).nItemGenre;
              in_stack_fffffeb0 = (pKVar4->m_GeneratorParam).uRandomSeed;
              in_stack_fffffeac = (pKVar4->m_GeneratorParam).nVersion;
              in_stack_fffffea8 = (pKVar4->m_CommonAttrib).szItemName;
              iVar6 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
              local_1c = 0;
              KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar6].m_SubWorldIndex,
                                 ::::Npc[iVar6].m_RegionIndex,::::Npc[iVar6].m_MapX,
                                 ::::Npc[iVar6].m_MapY,::::Npc[iVar6].m_OffX,::::Npc[iVar6].m_OffY,
                                 &local_20,&local_1c);
              in_stack_fffffea4 = (int)(((uint)(local_1c >> 0x1f) >> 0x1b) + local_1c) >> 5;
              iVar6 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
              local_1c = 0;
              KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar6].m_SubWorldIndex,
                                 ::::Npc[iVar6].m_RegionIndex,::::Npc[iVar6].m_MapX,
                                 ::::Npc[iVar6].m_MapY,::::Npc[iVar6].m_OffX,::::Npc[iVar6].m_OffY,
                                 &local_1c,&local_20);
              iVar6 = this->m_PlayerIdx;
              iVar1 = ::::Npc[::::Player[iVar6].m_nIndex].m_SubWorldIndex;
              if ((iVar1 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar1)) {
                in_stack_fffffe9c = 0;
              }
              else {
                in_stack_fffffe9c = ::::SubWorld[iVar1].m_SubWorldID;
              }
              in_stack_fffffea0 = (int)(((uint)(local_1c >> 0x1f) >> 0x1b) + local_1c) >> 5;
              in_stack_fffffe94 = ::::g_SubWorldSet.m_tmStruct.tm_min;
              in_stack_fffffe98 = ::::g_SubWorldSet.m_tmStruct.tm_sec;
              KSG_LogFile::printf_t
                        (&::::g_NewLogFile,
                         "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\tItemName[%s]ItemCreate:AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d)\tCount:%d\t"
                         ,::::Player[iVar6].m_AccountName,::::Player[iVar6].m_PlayerName,
                         ::::g_SubWorldSet.m_tmStruct.tm_year,::::g_SubWorldSet.m_tmStruct.tm_mon,
                         ::::g_SubWorldSet.m_tmStruct.tm_mday,::::g_SubWorldSet.m_tmStruct.tm_hour);
              KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_14);
            }
            if (local_24 != (undefined4 *)0x0) {
              operator_delete__(local_24);
            }
            local_24 = (undefined4 *)0x0;
            in_stack_fffffebc = local_b8;
          }
        }
        goto LAB_08080325;
      }
    }
  }
  return;
}

// ============================================================================
// KItemList::ThrowAwayAllMedicine
// Address : 0x080809b0  |  Size: 3876 bytes
// Symbol  : _ZN9KItemList20ThrowAwayAllMedicineEii
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: void ThrowAwayAllMedicine(KItemList * this, int nRoom, int nDetailType)
    */

void __thiscall KItemList::ThrowAwayAllMedicine(KItemList *this,int nRoom,int nDetailType)

{
  KMapPos MapPos;
  KMapPos MapPos_00;
  anon_struct_dwarf_44a9d2 sItemInfo;
  anon_struct_dwarf_44a9d2 sItemInfo_00;
  KItem *pKVar1;
  BOOL BVar2;
  int iVar3;
  uint uVar4;
  int iVar5;
  char acStackY_1bc [128];
  undefined4 in_stack_fffffee4;
  undefined4 in_stack_fffffee8;
  undefined4 in_stack_fffffeec;
  undefined4 in_stack_fffffef0;
  undefined4 in_stack_fffffef4;
  undefined1 in_stack_fffffef8 [88];
  anon_struct_dwarf_44a9d2 local_a4;
  KMapPos local_38;
  int local_20 [4];
  
                    /* Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???]
                       Unresolved local var: int nObj@[???]
                       Unresolved local var: KMapPos sMapPos@[???]
                       Unresolved local var: anon_struct.dwarf_23bf41 sInfo@[???] */
  if ((((uint)nRoom < 6) && ((1 << ((byte)nRoom & 0x1f) & 0x23U) != 0)) && ((uint)nDetailType < 6))
  {
    local_20[3] = 0;
    local_20[2] = 0;
    local_a4.m_nCount = 0;
    local_a4.m_nColorID = 0;
    local_a4.m_nMovieFlag = 1;
    local_a4.m_nSoundFlag = 1;
    if (nDetailType == 5) {
      iVar5 = 0;
      while (iVar5 = KInventory::GetNextItem
                               (this->m_Room,iVar5,local_20[3],local_20[2],local_20 + 3,local_20 + 2
                               ), iVar5 != 0) {
        if ((::::Item[iVar5].m_CommonAttrib.nItemGenre == 1) && (::::Item[iVar5].m_nBindState == 0))
        {
          KPlayer::GetAboutPos(::::Player + this->m_PlayerIdx,&local_38);
          BVar2 = Remove(this,iVar5);
          if (BVar2 != 0) {
            KObjSet::MakeObjItemInfo(iVar5,&local_a4);
            for (uVar4 = 0; uVar4 < 0x6c; uVar4 = uVar4 + 1) {
              acStackY_1bc[uVar4 + 0xa0] = local_a4.m_szName[uVar4 - 0x1c];
            }
            MapPos_00.nRegion = local_38.nRegion;
            MapPos_00.nSubWorld = local_38.nSubWorld;
            MapPos_00.nMapX = local_38.nMapX;
            MapPos_00.nMapY = local_38.nMapY;
            MapPos_00.nOffX = local_38.nOffX;
            MapPos_00.nOffY = local_38.nOffY;
            sItemInfo_00.m_nCount = in_stack_fffffee8;
            sItemInfo_00.m_nItemID = in_stack_fffffee4;
            sItemInfo_00.m_nItemWidth = in_stack_fffffeec;
            sItemInfo_00.m_nItemHeight = in_stack_fffffef0;
            sItemInfo_00.m_nColorID = in_stack_fffffef4;
            sItemInfo_00.m_nMovieFlag = in_stack_fffffef8._0_4_;
            sItemInfo_00.m_nSoundFlag = in_stack_fffffef8._4_4_;
            sItemInfo_00.m_szName[0] = in_stack_fffffef8[8];
            sItemInfo_00.m_szName[1] = in_stack_fffffef8[9];
            sItemInfo_00.m_szName[2] = in_stack_fffffef8[10];
            sItemInfo_00.m_szName[3] = in_stack_fffffef8[0xb];
            sItemInfo_00.m_szName[4] = in_stack_fffffef8[0xc];
            sItemInfo_00.m_szName[5] = in_stack_fffffef8[0xd];
            sItemInfo_00.m_szName[6] = in_stack_fffffef8[0xe];
            sItemInfo_00.m_szName[7] = in_stack_fffffef8[0xf];
            sItemInfo_00.m_szName[8] = in_stack_fffffef8[0x10];
            sItemInfo_00.m_szName[9] = in_stack_fffffef8[0x11];
            sItemInfo_00.m_szName[10] = in_stack_fffffef8[0x12];
            sItemInfo_00.m_szName[0xb] = in_stack_fffffef8[0x13];
            sItemInfo_00.m_szName[0xc] = in_stack_fffffef8[0x14];
            sItemInfo_00.m_szName[0xd] = in_stack_fffffef8[0x15];
            sItemInfo_00.m_szName[0xe] = in_stack_fffffef8[0x16];
            sItemInfo_00.m_szName[0xf] = in_stack_fffffef8[0x17];
            sItemInfo_00.m_szName[0x10] = in_stack_fffffef8[0x18];
            sItemInfo_00.m_szName[0x11] = in_stack_fffffef8[0x19];
            sItemInfo_00.m_szName[0x12] = in_stack_fffffef8[0x1a];
            sItemInfo_00.m_szName[0x13] = in_stack_fffffef8[0x1b];
            sItemInfo_00.m_szName[0x14] = in_stack_fffffef8[0x1c];
            sItemInfo_00.m_szName[0x15] = in_stack_fffffef8[0x1d];
            sItemInfo_00.m_szName[0x16] = in_stack_fffffef8[0x1e];
            sItemInfo_00.m_szName[0x17] = in_stack_fffffef8[0x1f];
            sItemInfo_00.m_szName[0x18] = in_stack_fffffef8[0x20];
            sItemInfo_00.m_szName[0x19] = in_stack_fffffef8[0x21];
            sItemInfo_00.m_szName[0x1a] = in_stack_fffffef8[0x22];
            sItemInfo_00.m_szName[0x1b] = in_stack_fffffef8[0x23];
            sItemInfo_00.m_szName[0x1c] = in_stack_fffffef8[0x24];
            sItemInfo_00.m_szName[0x1d] = in_stack_fffffef8[0x25];
            sItemInfo_00.m_szName[0x1e] = in_stack_fffffef8[0x26];
            sItemInfo_00.m_szName[0x1f] = in_stack_fffffef8[0x27];
            sItemInfo_00.m_szName[0x20] = in_stack_fffffef8[0x28];
            sItemInfo_00.m_szName[0x21] = in_stack_fffffef8[0x29];
            sItemInfo_00.m_szName[0x22] = in_stack_fffffef8[0x2a];
            sItemInfo_00.m_szName[0x23] = in_stack_fffffef8[0x2b];
            sItemInfo_00.m_szName[0x24] = in_stack_fffffef8[0x2c];
            sItemInfo_00.m_szName[0x25] = in_stack_fffffef8[0x2d];
            sItemInfo_00.m_szName[0x26] = in_stack_fffffef8[0x2e];
            sItemInfo_00.m_szName[0x27] = in_stack_fffffef8[0x2f];
            sItemInfo_00.m_szName[0x28] = in_stack_fffffef8[0x30];
            sItemInfo_00.m_szName[0x29] = in_stack_fffffef8[0x31];
            sItemInfo_00.m_szName[0x2a] = in_stack_fffffef8[0x32];
            sItemInfo_00.m_szName[0x2b] = in_stack_fffffef8[0x33];
            sItemInfo_00.m_szName[0x2c] = in_stack_fffffef8[0x34];
            sItemInfo_00.m_szName[0x2d] = in_stack_fffffef8[0x35];
            sItemInfo_00.m_szName[0x2e] = in_stack_fffffef8[0x36];
            sItemInfo_00.m_szName[0x2f] = in_stack_fffffef8[0x37];
            sItemInfo_00.m_szName[0x30] = in_stack_fffffef8[0x38];
            sItemInfo_00.m_szName[0x31] = in_stack_fffffef8[0x39];
            sItemInfo_00.m_szName[0x32] = in_stack_fffffef8[0x3a];
            sItemInfo_00.m_szName[0x33] = in_stack_fffffef8[0x3b];
            sItemInfo_00.m_szName[0x34] = in_stack_fffffef8[0x3c];
            sItemInfo_00.m_szName[0x35] = in_stack_fffffef8[0x3d];
            sItemInfo_00.m_szName[0x36] = in_stack_fffffef8[0x3e];
            sItemInfo_00.m_szName[0x37] = in_stack_fffffef8[0x3f];
            sItemInfo_00.m_szName[0x38] = in_stack_fffffef8[0x40];
            sItemInfo_00.m_szName[0x39] = in_stack_fffffef8[0x41];
            sItemInfo_00.m_szName[0x3a] = in_stack_fffffef8[0x42];
            sItemInfo_00.m_szName[0x3b] = in_stack_fffffef8[0x43];
            sItemInfo_00.m_szName[0x3c] = in_stack_fffffef8[0x44];
            sItemInfo_00.m_szName[0x3d] = in_stack_fffffef8[0x45];
            sItemInfo_00.m_szName[0x3e] = in_stack_fffffef8[0x46];
            sItemInfo_00.m_szName[0x3f] = in_stack_fffffef8[0x47];
            sItemInfo_00.m_szName[0x40] = in_stack_fffffef8[0x48];
            sItemInfo_00.m_szName[0x41] = in_stack_fffffef8[0x49];
            sItemInfo_00.m_szName[0x42] = in_stack_fffffef8[0x4a];
            sItemInfo_00.m_szName[0x43] = in_stack_fffffef8[0x4b];
            sItemInfo_00.m_szName[0x44] = in_stack_fffffef8[0x4c];
            sItemInfo_00.m_szName[0x45] = in_stack_fffffef8[0x4d];
            sItemInfo_00.m_szName[0x46] = in_stack_fffffef8[0x4e];
            sItemInfo_00.m_szName[0x47] = in_stack_fffffef8[0x4f];
            sItemInfo_00.m_szName[0x48] = in_stack_fffffef8[0x50];
            sItemInfo_00.m_szName[0x49] = in_stack_fffffef8[0x51];
            sItemInfo_00.m_szName[0x4a] = in_stack_fffffef8[0x52];
            sItemInfo_00.m_szName[0x4b] = in_stack_fffffef8[0x53];
            sItemInfo_00.m_szName[0x4c] = in_stack_fffffef8[0x54];
            sItemInfo_00.m_szName[0x4d] = in_stack_fffffef8[0x55];
            sItemInfo_00.m_szName[0x4e] = in_stack_fffffef8[0x56];
            sItemInfo_00.m_szName[0x4f] = in_stack_fffffef8[0x57];
            iVar3 = KObjSet::Add(&::::ObjSet,::::Item[iVar5].m_CommonAttrib.nObjIdx,MapPos_00,
                                 sItemInfo_00);
            if (iVar3 < 0) {
              g_LogItemWhenObjFailed(iVar5,this->m_PlayerIdx);
              KItemSet::Remove(&::::ItemSet,iVar5,this->m_PlayerIdx,
                               enumItemCMode_ErrorLost_ThrowAllItem,1);
            }
            else {
              KObj::SetItemBelong(::::Object + iVar3,-1);
            }
          }
        }
      }
      if (::::g_GlobalSetting.m_nLogThrowAwayAllMedicine == 1) {
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
        iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
        local_20[1] = 0;
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                           ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,::::Npc[iVar5].m_MapY,
                           ::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,local_20,local_20 + 1);
        iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
        local_20[1] = 0;
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                           ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,::::Npc[iVar5].m_MapY,
                           ::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,local_20 + 1,local_20);
        KSG_LogFile::printf_t
                  (&::::g_NewLogFile,
                   "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\t\t\t",
                   ::::Player[this->m_PlayerIdx].m_AccountName,
                   ::::Player[this->m_PlayerIdx].m_PlayerName,::::g_SubWorldSet.m_tmStruct.tm_year,
                   ::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday,
                   ::::g_SubWorldSet.m_tmStruct.tm_hour);
        KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_16);
      }
    }
    else {
      iVar5 = 0;
      while (iVar5 = KInventory::GetNextItem
                               (this->m_Room,iVar5,local_20[3],local_20[2],local_20 + 3,local_20 + 2
                               ), iVar5 != 0) {
        pKVar1 = ::::Item + iVar5;
        if ((((pKVar1->m_CommonAttrib).nItemGenre == 1) &&
            (nDetailType == (pKVar1->m_CommonAttrib).nDetailType)) && (pKVar1->m_nBindState == 0)) {
          KPlayer::GetAboutPos(::::Player + this->m_PlayerIdx,&local_38);
          BVar2 = Remove(this,iVar5);
          if (BVar2 != 0) {
            KObjSet::MakeObjItemInfo(iVar5,&local_a4);
            for (uVar4 = 0; uVar4 < 0x6c; uVar4 = uVar4 + 1) {
              acStackY_1bc[uVar4 + 0xa0] = local_a4.m_szName[uVar4 - 0x1c];
            }
            MapPos.nRegion = local_38.nRegion;
            MapPos.nSubWorld = local_38.nSubWorld;
            MapPos.nMapX = local_38.nMapX;
            MapPos.nMapY = local_38.nMapY;
            MapPos.nOffX = local_38.nOffX;
            MapPos.nOffY = local_38.nOffY;
            sItemInfo.m_nCount = in_stack_fffffee8;
            sItemInfo.m_nItemID = in_stack_fffffee4;
            sItemInfo.m_nItemWidth = in_stack_fffffeec;
            sItemInfo.m_nItemHeight = in_stack_fffffef0;
            sItemInfo.m_nColorID = in_stack_fffffef4;
            sItemInfo.m_nMovieFlag = in_stack_fffffef8._0_4_;
            sItemInfo.m_nSoundFlag = in_stack_fffffef8._4_4_;
            sItemInfo.m_szName[0] = in_stack_fffffef8[8];
            sItemInfo.m_szName[1] = in_stack_fffffef8[9];
            sItemInfo.m_szName[2] = in_stack_fffffef8[10];
            sItemInfo.m_szName[3] = in_stack_fffffef8[0xb];
            sItemInfo.m_szName[4] = in_stack_fffffef8[0xc];
            sItemInfo.m_szName[5] = in_stack_fffffef8[0xd];
            sItemInfo.m_szName[6] = in_stack_fffffef8[0xe];
            sItemInfo.m_szName[7] = in_stack_fffffef8[0xf];
            sItemInfo.m_szName[8] = in_stack_fffffef8[0x10];
            sItemInfo.m_szName[9] = in_stack_fffffef8[0x11];
            sItemInfo.m_szName[10] = in_stack_fffffef8[0x12];
            sItemInfo.m_szName[0xb] = in_stack_fffffef8[0x13];
            sItemInfo.m_szName[0xc] = in_stack_fffffef8[0x14];
            sItemInfo.m_szName[0xd] = in_stack_fffffef8[0x15];
            sItemInfo.m_szName[0xe] = in_stack_fffffef8[0x16];
            sItemInfo.m_szName[0xf] = in_stack_fffffef8[0x17];
            sItemInfo.m_szName[0x10] = in_stack_fffffef8[0x18];
            sItemInfo.m_szName[0x11] = in_stack_fffffef8[0x19];
            sItemInfo.m_szName[0x12] = in_stack_fffffef8[0x1a];
            sItemInfo.m_szName[0x13] = in_stack_fffffef8[0x1b];
            sItemInfo.m_szName[0x14] = in_stack_fffffef8[0x1c];
            sItemInfo.m_szName[0x15] = in_stack_fffffef8[0x1d];
            sItemInfo.m_szName[0x16] = in_stack_fffffef8[0x1e];
            sItemInfo.m_szName[0x17] = in_stack_fffffef8[0x1f];
            sItemInfo.m_szName[0x18] = in_stack_fffffef8[0x20];
            sItemInfo.m_szName[0x19] = in_stack_fffffef8[0x21];
            sItemInfo.m_szName[0x1a] = in_stack_fffffef8[0x22];
            sItemInfo.m_szName[0x1b] = in_stack_fffffef8[0x23];
            sItemInfo.m_szName[0x1c] = in_stack_fffffef8[0x24];
            sItemInfo.m_szName[0x1d] = in_stack_fffffef8[0x25];
            sItemInfo.m_szName[0x1e] = in_stack_fffffef8[0x26];
            sItemInfo.m_szName[0x1f] = in_stack_fffffef8[0x27];
            sItemInfo.m_szName[0x20] = in_stack_fffffef8[0x28];
            sItemInfo.m_szName[0x21] = in_stack_fffffef8[0x29];
            sItemInfo.m_szName[0x22] = in_stack_fffffef8[0x2a];
            sItemInfo.m_szName[0x23] = in_stack_fffffef8[0x2b];
            sItemInfo.m_szName[0x24] = in_stack_fffffef8[0x2c];
            sItemInfo.m_szName[0x25] = in_stack_fffffef8[0x2d];
            sItemInfo.m_szName[0x26] = in_stack_fffffef8[0x2e];
            sItemInfo.m_szName[0x27] = in_stack_fffffef8[0x2f];
            sItemInfo.m_szName[0x28] = in_stack_fffffef8[0x30];
            sItemInfo.m_szName[0x29] = in_stack_fffffef8[0x31];
            sItemInfo.m_szName[0x2a] = in_stack_fffffef8[0x32];
            sItemInfo.m_szName[0x2b] = in_stack_fffffef8[0x33];
            sItemInfo.m_szName[0x2c] = in_stack_fffffef8[0x34];
            sItemInfo.m_szName[0x2d] = in_stack_fffffef8[0x35];
            sItemInfo.m_szName[0x2e] = in_stack_fffffef8[0x36];
            sItemInfo.m_szName[0x2f] = in_stack_fffffef8[0x37];
            sItemInfo.m_szName[0x30] = in_stack_fffffef8[0x38];
            sItemInfo.m_szName[0x31] = in_stack_fffffef8[0x39];
            sItemInfo.m_szName[0x32] = in_stack_fffffef8[0x3a];
            sItemInfo.m_szName[0x33] = in_stack_fffffef8[0x3b];
            sItemInfo.m_szName[0x34] = in_stack_fffffef8[0x3c];
            sItemInfo.m_szName[0x35] = in_stack_fffffef8[0x3d];
            sItemInfo.m_szName[0x36] = in_stack_fffffef8[0x3e];
            sItemInfo.m_szName[0x37] = in_stack_fffffef8[0x3f];
            sItemInfo.m_szName[0x38] = in_stack_fffffef8[0x40];
            sItemInfo.m_szName[0x39] = in_stack_fffffef8[0x41];
            sItemInfo.m_szName[0x3a] = in_stack_fffffef8[0x42];
            sItemInfo.m_szName[0x3b] = in_stack_fffffef8[0x43];
            sItemInfo.m_szName[0x3c] = in_stack_fffffef8[0x44];
            sItemInfo.m_szName[0x3d] = in_stack_fffffef8[0x45];
            sItemInfo.m_szName[0x3e] = in_stack_fffffef8[0x46];
            sItemInfo.m_szName[0x3f] = in_stack_fffffef8[0x47];
            sItemInfo.m_szName[0x40] = in_stack_fffffef8[0x48];
            sItemInfo.m_szName[0x41] = in_stack_fffffef8[0x49];
            sItemInfo.m_szName[0x42] = in_stack_fffffef8[0x4a];
            sItemInfo.m_szName[0x43] = in_stack_fffffef8[0x4b];
            sItemInfo.m_szName[0x44] = in_stack_fffffef8[0x4c];
            sItemInfo.m_szName[0x45] = in_stack_fffffef8[0x4d];
            sItemInfo.m_szName[0x46] = in_stack_fffffef8[0x4e];
            sItemInfo.m_szName[0x47] = in_stack_fffffef8[0x4f];
            sItemInfo.m_szName[0x48] = in_stack_fffffef8[0x50];
            sItemInfo.m_szName[0x49] = in_stack_fffffef8[0x51];
            sItemInfo.m_szName[0x4a] = in_stack_fffffef8[0x52];
            sItemInfo.m_szName[0x4b] = in_stack_fffffef8[0x53];
            sItemInfo.m_szName[0x4c] = in_stack_fffffef8[0x54];
            sItemInfo.m_szName[0x4d] = in_stack_fffffef8[0x55];
            sItemInfo.m_szName[0x4e] = in_stack_fffffef8[0x56];
            sItemInfo.m_szName[0x4f] = in_stack_fffffef8[0x57];
            iVar3 = KObjSet::Add(&::::ObjSet,::::Item[iVar5].m_CommonAttrib.nObjIdx,MapPos,sItemInfo
                                );
            if (iVar3 < 0) {
              g_LogItemWhenObjFailed(iVar5,this->m_PlayerIdx);
              KItemSet::Remove(&::::ItemSet,iVar5,this->m_PlayerIdx,
                               enumItemCMode_ErrorLost_ThrowAllItem,1);
            }
            else {
              KObj::SetItemBelong(::::Object + iVar3,-1);
            }
          }
        }
      }
      if (::::g_GlobalSetting.m_nLogThrowAwayAllMedicine == 1) {
        if (nDetailType == 0) {
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20,local_20 + 1);
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20 + 1,local_20);
          KSG_LogFile::printf_t
                    (&::::g_NewLogFile,
                     "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\t\t\t",
                     ::::Player[this->m_PlayerIdx].m_AccountName,
                     ::::Player[this->m_PlayerIdx].m_PlayerName,::::g_SubWorldSet.m_tmStruct.tm_year
                     ,::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday,
                     ::::g_SubWorldSet.m_tmStruct.tm_hour);
          KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_17);
        }
        else if (nDetailType == 1) {
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20,local_20 + 1);
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20 + 1,local_20);
          KSG_LogFile::printf_t
                    (&::::g_NewLogFile,
                     "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\t\t\t",
                     ::::Player[this->m_PlayerIdx].m_AccountName,
                     ::::Player[this->m_PlayerIdx].m_PlayerName,::::g_SubWorldSet.m_tmStruct.tm_year
                     ,::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday,
                     ::::g_SubWorldSet.m_tmStruct.tm_hour);
          KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_18);
        }
        else if (nDetailType == 2) {
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20,local_20 + 1);
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20 + 1,local_20);
          KSG_LogFile::printf_t
                    (&::::g_NewLogFile,
                     "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\t\t\t",
                     ::::Player[this->m_PlayerIdx].m_AccountName,
                     ::::Player[this->m_PlayerIdx].m_PlayerName,::::g_SubWorldSet.m_tmStruct.tm_year
                     ,::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday,
                     ::::g_SubWorldSet.m_tmStruct.tm_hour);
          KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_19);
        }
        else if (nDetailType == 3) {
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20,local_20 + 1);
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20 + 1,local_20);
          KSG_LogFile::printf_t
                    (&::::g_NewLogFile,
                     "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\t\t\t",
                     ::::Player[this->m_PlayerIdx].m_AccountName,
                     ::::Player[this->m_PlayerIdx].m_PlayerName,::::g_SubWorldSet.m_tmStruct.tm_year
                     ,::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday,
                     ::::g_SubWorldSet.m_tmStruct.tm_hour);
          KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_20);
        }
        else if (nDetailType == 4) {
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20,local_20 + 1);
          iVar5 = ::::Player[this->m_PlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
          local_20[1] = 0;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                             ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,
                             ::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,
                             local_20 + 1,local_20);
          KSG_LogFile::printf_t
                    (&::::g_NewLogFile,
                     "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\t\t\t",
                     ::::Player[this->m_PlayerIdx].m_AccountName,
                     ::::Player[this->m_PlayerIdx].m_PlayerName,::::g_SubWorldSet.m_tmStruct.tm_year
                     ,::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday,
                     ::::g_SubWorldSet.m_tmStruct.tm_hour);
          KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_ItemList_21);
        }
      }
    }
  }
  return;
}
