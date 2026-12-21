/*
 * KItemSet
 * Quan ly mang Item[], AbradeRange, CheckTradeLogFilter (toan bo 18 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_86d32c9b0573373f797fce638af5a8fdf5f9ef0b0bb4218ac5b7cc9977815811)
 * Functions: 18/18 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x08081d20  (  85 bytes)  KItemSet::SearchID  [ok]
// 0x08081d80  (  36 bytes)  KItemSet::FindFree  [ok]
// 0x08081db0  (  34 bytes)  KItemSet::SetID  [ok]
// 0x08081de0  (  83 bytes)  KItemSet::GetAbradeRange  [ok]
// 0x08081e40  (  24 bytes)  KItemSet::GetItemCount  [ok]
// 0x08081e60  (  71 bytes)  KItemSet::CheckTradeLogFilter  [ok]
// 0x080822e0  (  88 bytes)  KItemSet::BackItemInfo  [ok]
// 0x08082340  ( 612 bytes)  KItemSet::Add_Impl  [ok]
// 0x080825b0  ( 175 bytes)  KItemSet::Remove  [ok]
// 0x08082660  (  47 bytes)  KItemSet::CanLogThisItem  [ok]
// 0x08082690  (3855 bytes)  KItemSet::Init  [ok]
// 0x080835a0  ( 184 bytes)  KItemSet::~KItemSet  [ok]
// 0x08083670  ( 246 bytes)  KItemSet::Add  [ok]
// 0x08083770  ( 312 bytes)  KItemSet::KItemSet  [ok]
// 0x080838b0  ( 312 bytes)  KItemSet::KItemSet  [ok]
// 0x08083a90  ( 184 bytes)  KItemSet::~KItemSet  [ok]
// 0x08083b50  ( 813 bytes)  KItemSet::Add_Impl  [ok]
// 0x08083e80  ( 336 bytes)  KItemSet::Add  [ok]

// ============================================================================
// KItemSet::SearchID
// Address : 0x08081d20  |  Size: 85 bytes
// Symbol  : _ZN8KItemSet8SearchIDEm
// ============================================================================
/* DWARF original prototype: int SearchID(KItemSet * this, DWORD dwID) */

int __thiscall KItemSet::SearchID(KItemSet *this,DWORD dwID)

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
    if ((iVar2 == 0) || (::::Item[iVar2].m_dwID == dwID)) {
      return iVar2;
    }
    if (iVar2 < 0) {
      return 0;
    }
  }
  return 0;
}

// ============================================================================
// KItemSet::FindFree
// Address : 0x08081d80  |  Size: 36 bytes
// Symbol  : _ZN8KItemSet8FindFreeEv
// ============================================================================
/* DWARF original prototype: int FindFree(KItemSet * this) */

int __thiscall KItemSet::FindFree(KItemSet *this)

{
  KLinkNode *pKVar1;
  
  if (((this->m_FreeIdx).m_nSize < 1) ||
     (pKVar1 = (this->m_FreeIdx).pNode, pKVar1 == (KLinkNode *)0x0)) {
    return 0;
  }
  return pKVar1->nNext;
}

// ============================================================================
// KItemSet::SetID
// Address : 0x08081db0  |  Size: 34 bytes
// Symbol  : _ZN8KItemSet5SetIDEi
// ============================================================================
/* DWARF original prototype: void SetID(KItemSet * this, int nIdx) */

void __thiscall KItemSet::SetID(KItemSet *this,int nIdx)

{
  ::::Item[nIdx].m_dwID = this->m_dwIDCreator;
  this->m_dwIDCreator = this->m_dwIDCreator + 1;
  return;
}

// ============================================================================
// KItemSet::GetAbradeRange
// Address : 0x08081de0  |  Size: 83 bytes
// Symbol  : _ZN8KItemSet14GetAbradeRangeEP5KItemii
// ============================================================================
/* DWARF original prototype: int GetAbradeRange(KItemSet * this, KItem * pItem, int nType, int
   nPart) */

int __thiscall KItemSet::GetAbradeRange(KItemSet *this,KItem *pItem,int nType,int nPart)

{
  int iVar1;
  
  if (((uint)nType < 3) && ((uint)nPart < 0xf)) {
    if (((pItem->m_CommonAttrib).nItemQuality != 4) || (pItem->m_arybtExParam[0] < 6)) {
      return this->m_nItemAbradeRate[nType][nPart];
    }
    iVar1 = this->m_nAdvPlatinaAbradeRate[nType][nPart];
  }
  else {
    iVar1 = 0;
  }
  return iVar1;
}

// ============================================================================
// KItemSet::GetItemCount
// Address : 0x08081e40  |  Size: 24 bytes
// Symbol  : _ZN8KItemSet12GetItemCountEi
// ============================================================================
/* DWARF original prototype: int GetItemCount(KItemSet * this, int nItemGenre) */

int __thiscall KItemSet::GetItemCount(KItemSet *this,int nItemGenre)

{
  if (nItemGenre == -1) {
    return this->m_nNumItems;
  }
  return 0;
}

// ============================================================================
// KItemSet::CheckTradeLogFilter
// Address : 0x08081e60  |  Size: 71 bytes
// Symbol  : _ZN8KItemSet19CheckTradeLogFilterEi
// ============================================================================
/* DWARF original prototype: int CheckTradeLogFilter(KItemSet * this, int nDetailType) */

int __thiscall KItemSet::CheckTradeLogFilter(KItemSet *this,int nDetailType)

{
  int iVar1;
  int iVar2;
  
  iVar2 = -1;
  if (-1 < nDetailType) {
                    /* Unresolved local var: int i@[???] */
    if (this->m_nTradeLogFilterNum < 1) {
LAB_08081ea0:
      iVar2 = -1;
    }
    else {
      iVar1 = this->m_nTradeLogFilter[0];
      iVar2 = 0;
      while (iVar1 != nDetailType) {
        if (iVar2 + 1 == this->m_nTradeLogFilterNum) goto LAB_08081ea0;
        iVar1 = this->m_nTradeLogFilter[iVar2 + 1];
        iVar2 = iVar2 + 1;
      }
    }
  }
  return iVar2;
}

// ============================================================================
// KItemSet::BackItemInfo
// Address : 0x080822e0  |  Size: 88 bytes
// Symbol  : _ZN8KItemSet12BackItemInfoEv
// ============================================================================
/* DWARF original prototype: void BackItemInfo(KItemSet * this) */

void __thiscall KItemSet::BackItemInfo(KItemSet *this)

{
  anon_struct_dwarf_b6116 *paVar1;
  
  if (this->m_psItemInfo != (anon_struct_dwarf_b6116 *)0x0) {
    if (this->m_psBackItemInfo == (anon_struct_dwarf_b6116 *)0x0) {
      paVar1 = operator_new__(0x280);
      this->m_psBackItemInfo = paVar1;
    }
    memcpy(this->m_psBackItemInfo,this->m_psItemInfo,0x280);
  }
  return;
}

// ============================================================================
// KItemSet::Add_Impl
// Address : 0x08082340  |  Size: 612 bytes
// Symbol  : _ZN8KItemSet8Add_ImplEP5KItemiN8DupedDef8OP_LEVELERNS2_9OP_RESULTE
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Enum "anon_enum.dwarf_26142e": Some values do not have unique names */
/* DWARF original prototype: int Add_Impl(KItemSet * this, KItem * pItem, int nPlayerIndex,
   anon_enum.dwarf_26142e dupedOpLevel, anon_enum.dwarf_261459 * dupedRet) */

int __thiscall
KItemSet::Add_Impl(KItemSet *this,KItem *pItem,int nPlayerIndex,anon_enum_dwarf_26142e dupedOpLevel,
                  anon_enum_dwarf_261459 *dupedRet)

{
  int iVar1;
  int nIdx;
  int iVar2;
  int iVar3;
  TItemInfo *pTVar4;
  KItem *pKVar5;
  int i;
  
  nIdx = FindFree(this);
  if (nIdx != 0) {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nGenre@[???] */
    memcpy(::::Item + nIdx,pItem,0x278);
    pKVar5 = ::::Item + nIdx;
    if (((pKVar5 != (KItem *)0x0) && (iVar1 = (pKVar5->m_CommonAttrib).nItemGenre, -1 < iVar1)) &&
       (iVar1 < 8)) {
      for (iVar3 = 0;
          iVar3 < ((int)::::g_ForbitItem.m_arItems[iVar1].
                        super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                        ._M_impl._M_finish -
                   (int)::::g_ForbitItem.m_arItems[iVar1].
                        super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                        ._M_impl._M_start >> 2) * 0x3f2b3885; iVar3 = iVar3 + 1) {
                    /* Unresolved local var: TItemInfo * info@[???] */
        pTVar4 = ::::g_ForbitItem.m_arItems[iVar1].
                 super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                 ._M_impl._M_start + iVar3;
        if ((((-1 < pTVar4->nLevel) && (pTVar4->nLevel != (pKVar5->m_CommonAttrib).nLevel)) ||
            ((pTVar4->nGenre != -1 && (pTVar4->nGenre != iVar1)))) ||
           ((pTVar4->nQuality != -1 && (pTVar4->nQuality != (pKVar5->m_CommonAttrib).nItemQuality)))
           ) goto LAB_080823c6;
        iVar2 = (pKVar5->m_CommonAttrib).nItemQuality;
        if ((iVar2 == 1) || (iVar2 == 4)) {
          if (pTVar4->bDetailRang == '\0') {
            if ((pTVar4->nDetailType == -1) ||
               (pTVar4->nDetailType == (pKVar5->m_CommonAttrib).nRecordIndex + 1)) {
LAB_0808245b:
              (pKVar5->m_forbitProp).bForbitMove = (pTVar4->forbitProp).bForbitMove;
              (pKVar5->m_forbitProp).bForbitThrowAway = (pTVar4->forbitProp).bForbitThrowAway;
              (pKVar5->m_forbitProp).bForbitTrade = (pTVar4->forbitProp).bForbitTrade;
              (pKVar5->m_forbitProp).bForbitSell = (pTVar4->forbitProp).bForbitSell;
              (pKVar5->m_forbitProp).bIsValuable = (pTVar4->forbitProp).bIsValuable;
              (pKVar5->m_forbitProp).bForbitDrop = (pTVar4->forbitProp).bForbitDrop;
              goto LAB_080824a9;
            }
          }
          else if ((pTVar4->bDetailRang == '\x01') &&
                  (iVar2 = (pKVar5->m_CommonAttrib).nRecordIndex + 1, pTVar4->nDetailType <= iVar2))
          {
LAB_08082558:
            if (iVar2 <= pTVar4->nDetailType2) goto LAB_0808245b;
          }
        }
        else if (pTVar4->bParticulRang == '\0') {
          if ((pTVar4->nParticulType == -1) ||
             (pTVar4->nParticulType == (pKVar5->m_CommonAttrib).nParticularType)) goto LAB_0808243b;
        }
        else if ((pTVar4->bParticulRang == '\x01') &&
                ((iVar2 = (pKVar5->m_CommonAttrib).nParticularType, pTVar4->nParticulType <= iVar2
                 && (iVar2 <= pTVar4->nParticulType2)))) {
LAB_0808243b:
          if (pTVar4->bDetailRang == '\0') {
            if ((pTVar4->nDetailType == -1) ||
               (pTVar4->nDetailType == (pKVar5->m_CommonAttrib).nDetailType)) goto LAB_0808245b;
          }
          else if ((pTVar4->bDetailRang == '\x01') &&
                  (iVar2 = (pKVar5->m_CommonAttrib).nDetailType, pTVar4->nDetailType <= iVar2))
          goto LAB_08082558;
        }
LAB_080823c6:
      }
      (pKVar5->m_forbitProp).bForbitMove = '\0';
      (pKVar5->m_forbitProp).bForbitThrowAway = '\0';
      (pKVar5->m_forbitProp).bForbitTrade = '\0';
      (pKVar5->m_forbitProp).bForbitSell = '\0';
      (pKVar5->m_forbitProp).bIsValuable = '\0';
    }
LAB_080824a9:
    SetID(this,nIdx);
    KLinkArray::Remove(&this->m_FreeIdx,nIdx);
    KLinkArray::Insert(&this->m_UseIdx,nIdx);
    this->m_nNumItems = this->m_nNumItems + 1;
  }
  return nIdx;
}

// ============================================================================
// KItemSet::Remove
// Address : 0x080825b0  |  Size: 175 bytes
// Symbol  : _ZN8KItemSet6RemoveEii19enumItemConsumeModei
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL Remove(KItemSet * this, int nIdx, int nOwnPlayerIdx,
   enumItemConsumeMode mode, BOOL bEraseInMap) */

BOOL __thiscall
KItemSet::Remove(KItemSet *this,int nIdx,int nOwnPlayerIdx,enumItemConsumeMode mode,BOOL bEraseInMap
                )

{
  BOOL BVar1;
  
  if ((nIdx < 1) || (::::g_GlobalSetting.m_nMaxItemCount <= nIdx)) {
    BVar1 = 0;
  }
  else {
    KDupedItemBase<KItem>::Remove(&this->m_dupedItemDeal,nIdx,bEraseInMap);
    KSG_IBItemHelper::OnItemRemove(&::::g_IBItemHelper,::::Item + nIdx,nOwnPlayerIdx,mode);
    KItem::Remove(::::Item + nIdx);
    KLinkArray::Remove(&this->m_UseIdx,nIdx);
    KLinkArray::Insert(&this->m_FreeIdx,nIdx);
    BVar1 = 1;
    this->m_nNumItems = this->m_nNumItems + -1;
  }
  return BVar1;
}

// ============================================================================
// KItemSet::CanLogThisItem
// Address : 0x08082660  |  Size: 47 bytes
// Symbol  : _ZN8KItemSet14CanLogThisItemEP5KItem
// ============================================================================
/* DWARF original prototype: BOOL CanLogThisItem(KItemSet * this, KItem * pItem) */

BOOL __thiscall KItemSet::CanLogThisItem(KItemSet *this,KItem *pItem)

{
  BOOL BVar1;
  ItemOption local_10;
  
                    /* Unresolved local var: ItemOption opt@[???] */
  local_10.nGenre = (pItem->m_CommonAttrib).nItemGenre;
  local_10.nDetailType = (pItem->m_CommonAttrib).nDetailType;
  local_10.nParticularType = (pItem->m_CommonAttrib).nParticularType;
  BVar1 = KGlobalValue::IsInItemOptions(&::::g_GlobalSetting,&local_10);
  return BVar1;
}

// ============================================================================
// KItemSet::Init
// Address : 0x08082690  |  Size: 3855 bytes
// Symbol  : _ZN8KItemSet4InitEv
// ============================================================================
/* WARNING: Enum "MARK_FLAG": Some values do not have unique names */
/* DWARF original prototype: void Init(KItemSet * this) */

void __thiscall KItemSet::Init(KItemSet *this)

{
  anon_struct_dwarf_b6116 *paVar1;
  BOOL BVar2;
  int (*paiVar3) [15];
  int iVar4;
  int iVar5;
  int *piVar6;
  char *__in_chrg;
  KIniFile local_e0;
  KIniFile local_88;
  char local_30 [32];
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: KIniFile cTradeLogIni@[???]
                       Unresolved local var: KIniFile IniFile@[???] */
  KLinkArray::Init(&this->m_FreeIdx,::::g_GlobalSetting.m_nMaxItemCount);
  KLinkArray::Init(&this->m_UseIdx,::::g_GlobalSetting.m_nMaxItemCount);
  iVar5 = ::::g_GlobalSetting.m_nMaxItemCount + -1;
  if (0 < iVar5) {
    do {
      KLinkArray::Insert(&this->m_FreeIdx,iVar5);
      iVar5 = iVar5 + -1;
    } while (iVar5 != 0);
  }
  if (this->m_psItemInfo != (anon_struct_dwarf_b6116 *)0x0) {
    operator_delete__(this->m_psItemInfo);
  }
  this->m_psItemInfo = (anon_struct_dwarf_b6116 *)0x0;
  paVar1 = operator_new__(0x280);
  this->m_psItemInfo = paVar1;
  memset(paVar1,0,0x280);
  if (this->m_psBackItemInfo != (anon_struct_dwarf_b6116 *)0x0) {
    operator_delete__(this->m_psBackItemInfo);
  }
  this->m_psBackItemInfo = (anon_struct_dwarf_b6116 *)0x0;
  paVar1 = operator_new__(0x280);
  this->m_psBackItemInfo = paVar1;
  memset(paVar1,0,0x280);
  KSG_LogFile::InitWithDate(&::::g_ItemLogFile,"Logs/KSG_ItemLog","log",1);
  KSG_LogFile::InitWithDate(&this->m_ExpiredItemLogFile,"Logs/IB_ItemExpired","log",1);
  (this->m_dupedItemDeal).m_markFlag = mark_dupe_limit;
  KIniFile::KIniFile(&local_88);
                    /* try { // try from 080827e4 to 080828f0 has its CatchHandler @ 0808357b */
  BVar2 = KIniFile::Load(&local_88,"\\settings\\item\\ItemTradeLogFilter.ini");
  if (BVar2 == 0) {
                    /* try { // try from 08083550 to 08083554 has its CatchHandler @ 0808357b */
    printf(::::L_ItemSet_0,"\\settings\\item\\ItemTradeLogFilter.ini");
    iVar5 = 0;
    do {
      this->m_nTradeLogFilter[iVar5] = -1;
      iVar5 = iVar5 + 1;
    } while (iVar5 != 200);
    this->m_nTradeLogFilterNum = 0;
  }
  else {
    iVar5 = 0;
    do {
                    /* Unresolved local var: char[32] szKey@[???] */
      this->m_nTradeLogFilter[iVar5] = -1;
      iVar5 = iVar5 + 1;
    } while (iVar5 != 200);
    this->m_nTradeLogFilterNum = 0;
    KIniFile::GetInteger(&local_88,"DetailType","FilterNum",0,&this->m_nTradeLogFilterNum);
    if (200 < this->m_nTradeLogFilterNum) {
      this->m_nTradeLogFilterNum = 200;
    }
    iVar5 = 0;
    piVar6 = &this->m_sLoseEquipItem[0xe].nX;
    while (iVar5 < this->m_nTradeLogFilterNum) {
      iVar5 = iVar5 + 1;
      sprintf(local_30,"%d",iVar5);
      KIniFile::GetInteger(&local_88,"DetailType",local_30,-1,piVar6 + 3);
      piVar6 = piVar6 + 1;
    }
  }
  iVar5 = 0;
  do {
    iVar4 = 0;
    paiVar3 = this->m_nItemAbradeRate + iVar5;
    do {
      iVar4 = iVar4 + 1;
      (*paiVar3)[0] = 0;
      paiVar3[3][0] = 0;
      paiVar3 = (int (*) [15])(*paiVar3 + 1);
    } while (iVar4 != 0xf);
    iVar5 = iVar5 + 1;
  } while (iVar5 != 3);
  KIniFile::KIniFile(&local_e0);
                    /* try { // try from 080828fc to 0808350f has its CatchHandler @ 08083593 */
  KIniFile::Load(&local_e0,"\\settings\\item\\AbradeRate.ini");
  KIniFile::GetInteger(&local_e0,"Repair","ItemPriceScale",100,&(this->m_sRepairParam).nPriceScale);
  KIniFile::GetInteger(&local_e0,"Repair","MagicPriceScale",10,&(this->m_sRepairParam).nMagicScale);
  KIniFile::GetInteger
            (&local_e0,"Repair","WarningBaseline",5,&(this->m_sRepairParam).nWarningBaseline);
  KIniFile::GetInteger(&local_e0,"Attack","Weapon",0x100,this->m_nItemAbradeRate[0] + 3);
  KIniFile::GetInteger(&local_e0,"Attack","Head",0,this->m_nItemAbradeRate[0]);
  KIniFile::GetInteger(&local_e0,"Attack","Body",0,this->m_nItemAbradeRate[0] + 1);
  KIniFile::GetInteger(&local_e0,"Attack","Belt",0,this->m_nItemAbradeRate[0] + 2);
  KIniFile::GetInteger(&local_e0,"Attack","Foot",0,this->m_nItemAbradeRate[0] + 4);
  KIniFile::GetInteger(&local_e0,"Attack","Cuff",0,this->m_nItemAbradeRate[0] + 5);
  KIniFile::GetInteger(&local_e0,"Attack","Amulet",0,this->m_nItemAbradeRate[0] + 6);
  KIniFile::GetInteger(&local_e0,"Attack","Ring1",0,this->m_nItemAbradeRate[0] + 7);
  KIniFile::GetInteger(&local_e0,"Attack","Ring2",0,this->m_nItemAbradeRate[0] + 8);
  KIniFile::GetInteger(&local_e0,"Attack","Pendant",0,this->m_nItemAbradeRate[0] + 9);
  KIniFile::GetInteger(&local_e0,"Attack","Horse",0,this->m_nItemAbradeRate[0] + 10);
  KIniFile::GetInteger(&local_e0,"Attack","Mask",0,this->m_nItemAbradeRate[0] + 0xb);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Attack","Weapon",0x100,this->m_nAdvPlatinaAbradeRate[0] + 3);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Attack","Head",0,this->m_nAdvPlatinaAbradeRate[0]);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Attack","Body",0,this->m_nAdvPlatinaAbradeRate[0] + 1);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Attack","Belt",0,this->m_nAdvPlatinaAbradeRate[0] + 2);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Attack","Foot",0,this->m_nAdvPlatinaAbradeRate[0] + 4);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Attack","Cuff",0,this->m_nAdvPlatinaAbradeRate[0] + 5);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Attack","Amulet",0,this->m_nAdvPlatinaAbradeRate[0] + 6);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Attack","Ring1",0,this->m_nAdvPlatinaAbradeRate[0] + 7)
  ;
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Attack","Ring2",0,this->m_nAdvPlatinaAbradeRate[0] + 8)
  ;
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Attack","Pendant",0,this->m_nAdvPlatinaAbradeRate[0] + 9);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Attack","Horse",0,this->m_nAdvPlatinaAbradeRate[0] + 10);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Attack","Mask",0,this->m_nAdvPlatinaAbradeRate[0] + 0xb);
  KIniFile::GetInteger(&local_e0,"Defend","Weapon",0,this->m_nItemAbradeRate[1] + 3);
  KIniFile::GetInteger(&local_e0,"Defend","Head",0x40,this->m_nItemAbradeRate[1]);
  KIniFile::GetInteger(&local_e0,"Defend","Body",0x40,this->m_nItemAbradeRate[1] + 1);
  KIniFile::GetInteger(&local_e0,"Defend","Belt",0x40,this->m_nItemAbradeRate[1] + 2);
  KIniFile::GetInteger(&local_e0,"Defend","Foot",0x40,this->m_nItemAbradeRate[1] + 4);
  KIniFile::GetInteger(&local_e0,"Defend","Cuff",0x40,this->m_nItemAbradeRate[1] + 5);
  KIniFile::GetInteger(&local_e0,"Defend","Amulet",0,this->m_nItemAbradeRate[1] + 6);
  KIniFile::GetInteger(&local_e0,"Defend","Ring1",0,this->m_nItemAbradeRate[1] + 7);
  KIniFile::GetInteger(&local_e0,"Defend","Ring2",0,this->m_nItemAbradeRate[1] + 8);
  KIniFile::GetInteger(&local_e0,"Defend","Pendant",0,this->m_nItemAbradeRate[1] + 9);
  KIniFile::GetInteger(&local_e0,"Defend","Horse",0,this->m_nItemAbradeRate[1] + 10);
  KIniFile::GetInteger(&local_e0,"Defend","Mask",0,this->m_nItemAbradeRate[1] + 0xb);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Weapon",0,this->m_nAdvPlatinaAbradeRate[1] + 3);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Defend","Head",0x40,this->m_nAdvPlatinaAbradeRate[1]);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Body",0x40,this->m_nAdvPlatinaAbradeRate[1] + 1);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Belt",0x40,this->m_nAdvPlatinaAbradeRate[1] + 2);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Foot",0x40,this->m_nAdvPlatinaAbradeRate[1] + 4);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Cuff",0x40,this->m_nAdvPlatinaAbradeRate[1] + 5);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Amulet",0,this->m_nAdvPlatinaAbradeRate[1] + 6);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Defend","Ring1",0,this->m_nAdvPlatinaAbradeRate[1] + 7)
  ;
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Defend","Ring2",0,this->m_nAdvPlatinaAbradeRate[1] + 8)
  ;
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Pendant",0,this->m_nAdvPlatinaAbradeRate[1] + 9);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Horse",0,this->m_nAdvPlatinaAbradeRate[1] + 10);
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Defend","Mask",0,this->m_nAdvPlatinaAbradeRate[1] + 0xb);
  KIniFile::GetInteger(&local_e0,"Move","Weapon",0,this->m_nItemAbradeRate[2] + 3);
  KIniFile::GetInteger(&local_e0,"Move","Head",0,this->m_nItemAbradeRate[2]);
  KIniFile::GetInteger(&local_e0,"Move","Body",0,this->m_nItemAbradeRate[2] + 1);
  KIniFile::GetInteger(&local_e0,"Move","Belt",0,this->m_nItemAbradeRate[2] + 2);
  KIniFile::GetInteger(&local_e0,"Move","Foot",0x40,this->m_nItemAbradeRate[2] + 4);
  KIniFile::GetInteger(&local_e0,"Move","Cuff",0,this->m_nItemAbradeRate[2] + 5);
  KIniFile::GetInteger(&local_e0,"Move","Amulet",0,this->m_nItemAbradeRate[2] + 6);
  KIniFile::GetInteger(&local_e0,"Move","Ring1",0,this->m_nItemAbradeRate[2] + 7);
  KIniFile::GetInteger(&local_e0,"Move","Ring2",0,this->m_nItemAbradeRate[2] + 8);
  KIniFile::GetInteger(&local_e0,"Move","Pendant",0,this->m_nItemAbradeRate[2] + 9);
  KIniFile::GetInteger(&local_e0,"Move","Horse",0x40,this->m_nItemAbradeRate[2] + 10);
  KIniFile::GetInteger(&local_e0,"Move","Mask",0,this->m_nItemAbradeRate[2] + 0xb);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Weapon",0,this->m_nAdvPlatinaAbradeRate[2] + 3);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Head",0,this->m_nAdvPlatinaAbradeRate[2]);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Body",0,this->m_nAdvPlatinaAbradeRate[2] + 1);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Belt",0,this->m_nAdvPlatinaAbradeRate[2] + 2);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Foot",0x40,this->m_nAdvPlatinaAbradeRate[2] + 4)
  ;
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Cuff",0,this->m_nAdvPlatinaAbradeRate[2] + 5);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Amulet",0,this->m_nAdvPlatinaAbradeRate[2] + 6);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Ring1",0,this->m_nAdvPlatinaAbradeRate[2] + 7);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Ring2",0,this->m_nAdvPlatinaAbradeRate[2] + 8);
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Pendant",0,this->m_nAdvPlatinaAbradeRate[2] + 9)
  ;
  KIniFile::GetInteger
            (&local_e0,"AdvPlatina_Move","Horse",0x40,this->m_nAdvPlatinaAbradeRate[2] + 10);
  __in_chrg = "AdvPlatina_Move";
  KIniFile::GetInteger(&local_e0,"AdvPlatina_Move","Mask",0,this->m_nAdvPlatinaAbradeRate[2] + 0xb);
                    /* try { // try from 08083513 to 08083517 has its CatchHandler @ 0808357b */
  KIniFile::~KIniFile(&local_e0,(int)__in_chrg);
  KIniFile::~KIniFile(&local_88,(int)__in_chrg);
  return;
}

// ============================================================================
// KItemSet::~KItemSet
// Address : 0x080835a0  |  Size: 184 bytes
// Symbol  : _ZN8KItemSetD1Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: void ~KItemSet(KItemSet * this, int __in_chrg) */

void __thiscall KItemSet::~KItemSet(KItemSet *this,int __in_chrg)

{
  _Rb_tree_node<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_> *__x;
  
  if (this->m_psItemInfo != (anon_struct_dwarf_b6116 *)0x0) {
    operator_delete__(this->m_psItemInfo);
  }
  this->m_psItemInfo = (anon_struct_dwarf_b6116 *)0x0;
  if (this->m_psBackItemInfo != (anon_struct_dwarf_b6116 *)0x0) {
    operator_delete__(this->m_psBackItemInfo);
  }
  __x = (_Rb_tree_node<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_> *)
        (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_parent;
  this->m_psBackItemInfo = (anon_struct_dwarf_b6116 *)0x0;
                    /* try { // try from 080835f3 to 080835f7 has its CatchHandler @ 08083622 */
  std::
  _Rb_tree<DupedDef::tagDUPEDITEM_KEY,std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>,std::_Select1st<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>,std::less<DupedDef::tagDUPEDITEM_KEY>,std::allocator<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>_>
  ::_M_erase((_Rb_tree<DupedDef::tagDUPEDITEM_KEY,std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>,std::_Select1st<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>,std::less<DupedDef::tagDUPEDITEM_KEY>,std::allocator<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>_>
              *)&this->m_dupedItemDeal,__x);
                    /* try { // try from 08083601 to 08083605 has its CatchHandler @ 08083654 */
  KSG_LogFile::~KSG_LogFile(&this->m_ExpiredItemLogFile,(int)__x);
                    /* try { // try from 0808360c to 08083610 has its CatchHandler @ 08083650 */
  KLinkArray::~KLinkArray(&this->m_UseIdx,(int)__x);
  KLinkArray::~KLinkArray(&this->m_FreeIdx,__in_chrg);
  return;
}

// ============================================================================
// KItemSet::Add
// Address : 0x08083670  |  Size: 246 bytes
// Symbol  : _ZN8KItemSet3AddEP5KItemiN8DupedDef8OP_LEVELERNS2_9OP_RESULTEP8IItemEnv
// ============================================================================
/* WARNING: Enum "anon_enum.dwarf_26142e": Some values do not have unique names */
/* DWARF original prototype: int Add(KItemSet * this, KItem * pItem, int nPlayerIndex,
   anon_enum.dwarf_26142e dupedOpLevel, anon_enum.dwarf_261459 * dupedRet, IItemEnv * pEnv) */

int __thiscall
KItemSet::Add(KItemSet *this,KItem *pItem,int nPlayerIndex,anon_enum_dwarf_26142e dupedOpLevel,
             anon_enum_dwarf_261459 *dupedRet,IItemEnv *pEnv)

{
  int iVar1;
  BOOL BVar2;
  DWORD DVar3;
  int iVar4;
  KItem *pKVar5;
  
                    /* Unresolved local var: int nIndex@[???]
                       Unresolved local var: KItem * pClone@[???] */
  iVar1 = Add_Impl(this,pItem,nPlayerIndex,dupedOpLevel,dupedRet);
  if (0 < iVar1) {
    if (pEnv != (IItemEnv *)0x0) {
      pKVar5 = ::::Item + iVar1;
      BVar2 = CanLogThisItem(this,pKVar5);
      if (BVar2 != 0) {
        iVar4 = (**pEnv->_vptr_IItemEnv)(pEnv);
        KSG_LogFile::printf_t
                  (&::::g_ItemLogFile,
                   "CloneItem[%s] Genre:%d, DetailType:%d, ParticularType:%d, RandomSeed:%d, GenTime:%u, Env:%s\r\n"
                   ,(pKVar5->m_CommonAttrib).szItemName,(pKVar5->m_CommonAttrib).nItemGenre,
                   (pKVar5->m_CommonAttrib).nDetailType,(pKVar5->m_CommonAttrib).nParticularType,
                   (pKVar5->m_GeneratorParam).uRandomSeed,pKVar5->m_dwGenTime,iVar4);
      }
    }
    pKVar5 = ::::Item + iVar1;
    DVar3 = gCalcItemExchangeValue(pKVar5);
    pKVar5->m_dwExchangeValue = DVar3;
    pKVar5 = ::::Item + iVar1;
    DVar3 = gCalcItemFortuneValue(pKVar5);
    pKVar5->m_dwFortuneValue = DVar3;
  }
  return iVar1;
}

// ============================================================================
// KItemSet::KItemSet
// Address : 0x08083770  |  Size: 312 bytes
// Symbol  : _ZN8KItemSetC2Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Enum "MARK_FLAG": Some values do not have unique names */
/* DWARF original prototype: void KItemSet(KItemSet * this) */

void __thiscall KItemSet::KItemSet(KItemSet *this)

{
  _Rb_tree_node_base *p_Var1;
  PlayerItem *pPVar2;
  
  (this->m_FreeIdx).m_nCount = 0;
  (this->m_FreeIdx).m_nSize = 0;
  (this->m_FreeIdx).pNode = (KLinkNode *)0x0;
  (this->m_UseIdx).pNode = (KLinkNode *)0x0;
  (this->m_UseIdx).m_nCount = 0;
  (this->m_UseIdx).m_nSize = 0;
                    /* try { // try from 080837bd to 080837c1 has its CatchHandler @ 0808388e */
  KSG_LogFile::KSG_LogFile(&this->m_ExpiredItemLogFile,(LPCSTR)0x0);
  pPVar2 = this->m_sLoseItemFromEquipmentRoom;
  do {
    pPVar2->nItemPrice = -1;
    pPVar2 = pPVar2 + 1;
  } while (pPVar2 != this->m_sLoseEquipItem);
  pPVar2 = this->m_sLoseEquipItem;
  do {
    pPVar2->nItemPrice = -1;
    pPVar2 = pPVar2 + 1;
  } while (pPVar2 != (PlayerItem *)this->m_nTradeLogFilter);
  p_Var1 = &(this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_node_count = 0;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_parent =
       (_Rb_tree_node_base *)0x0;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_dupedItemDeal).m_markFlag = mark_none;
  memset(this->m_nItemAbradeRate,0,0xb4);
  this->m_dwIDCreator = 100;
  this->m_nNumItems = 0;
  (this->m_sRepairParam).nPriceScale = 0;
  (this->m_sRepairParam).nMagicScale = 0;
  (this->m_sRepairParam).nWarningBaseline = 0;
  this->m_psItemInfo = (anon_struct_dwarf_b6116 *)0x0;
  this->m_psBackItemInfo = (anon_struct_dwarf_b6116 *)0x0;
  return;
}

// ============================================================================
// KItemSet::KItemSet
// Address : 0x080838b0  |  Size: 312 bytes
// Symbol  : _ZN8KItemSetC1Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Enum "MARK_FLAG": Some values do not have unique names */
/* DWARF original prototype: void KItemSet(KItemSet * this) */

void __thiscall KItemSet::KItemSet(KItemSet *this)

{
  _Rb_tree_node_base *p_Var1;
  PlayerItem *pPVar2;
  
  (this->m_FreeIdx).m_nCount = 0;
  (this->m_FreeIdx).m_nSize = 0;
  (this->m_FreeIdx).pNode = (KLinkNode *)0x0;
  (this->m_UseIdx).pNode = (KLinkNode *)0x0;
  (this->m_UseIdx).m_nCount = 0;
  (this->m_UseIdx).m_nSize = 0;
                    /* try { // try from 080838fd to 08083901 has its CatchHandler @ 080839ce */
  KSG_LogFile::KSG_LogFile(&this->m_ExpiredItemLogFile,(LPCSTR)0x0);
  pPVar2 = this->m_sLoseItemFromEquipmentRoom;
  do {
    pPVar2->nItemPrice = -1;
    pPVar2 = pPVar2 + 1;
  } while (pPVar2 != this->m_sLoseEquipItem);
  pPVar2 = this->m_sLoseEquipItem;
  do {
    pPVar2->nItemPrice = -1;
    pPVar2 = pPVar2 + 1;
  } while (pPVar2 != (PlayerItem *)this->m_nTradeLogFilter);
  p_Var1 = &(this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_node_count = 0;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_parent =
       (_Rb_tree_node_base *)0x0;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_dupedItemDeal).m_markFlag = mark_none;
  memset(this->m_nItemAbradeRate,0,0xb4);
  this->m_dwIDCreator = 100;
  this->m_nNumItems = 0;
  (this->m_sRepairParam).nPriceScale = 0;
  (this->m_sRepairParam).nMagicScale = 0;
  (this->m_sRepairParam).nWarningBaseline = 0;
  this->m_psItemInfo = (anon_struct_dwarf_b6116 *)0x0;
  this->m_psBackItemInfo = (anon_struct_dwarf_b6116 *)0x0;
  return;
}

// ============================================================================
// KItemSet::~KItemSet
// Address : 0x08083a90  |  Size: 184 bytes
// Symbol  : _ZN8KItemSetD2Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: void ~KItemSet(KItemSet * this, int __in_chrg) */

void __thiscall KItemSet::~KItemSet(KItemSet *this,int __in_chrg)

{
  _Rb_tree_node<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_> *__x;
  
  if (this->m_psItemInfo != (anon_struct_dwarf_b6116 *)0x0) {
    operator_delete__(this->m_psItemInfo);
  }
  this->m_psItemInfo = (anon_struct_dwarf_b6116 *)0x0;
  if (this->m_psBackItemInfo != (anon_struct_dwarf_b6116 *)0x0) {
    operator_delete__(this->m_psBackItemInfo);
  }
  __x = (_Rb_tree_node<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_> *)
        (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_parent;
  this->m_psBackItemInfo = (anon_struct_dwarf_b6116 *)0x0;
                    /* try { // try from 08083ae3 to 08083ae7 has its CatchHandler @ 08083b12 */
  std::
  _Rb_tree<DupedDef::tagDUPEDITEM_KEY,std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>,std::_Select1st<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>,std::less<DupedDef::tagDUPEDITEM_KEY>,std::allocator<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>_>
  ::_M_erase((_Rb_tree<DupedDef::tagDUPEDITEM_KEY,std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>,std::_Select1st<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>,std::less<DupedDef::tagDUPEDITEM_KEY>,std::allocator<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>_>
              *)&this->m_dupedItemDeal,__x);
                    /* try { // try from 08083af1 to 08083af5 has its CatchHandler @ 08083b44 */
  KSG_LogFile::~KSG_LogFile(&this->m_ExpiredItemLogFile,(int)__x);
                    /* try { // try from 08083afc to 08083b00 has its CatchHandler @ 08083b40 */
  KLinkArray::~KLinkArray(&this->m_UseIdx,(int)__x);
  KLinkArray::~KLinkArray(&this->m_FreeIdx,__in_chrg);
  return;
}

// ============================================================================
// KItemSet::Add_Impl
// Address : 0x08083b50  |  Size: 813 bytes
// Symbol  : _ZN8KItemSet8Add_ImplEiPK9ITEMPARAMPii
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int Add_Impl(KItemSet * this, int nVersion, ITEMPARAM * pParam, int *
   pnMagicLevel, int nExtParamMask) */

int __thiscall
KItemSet::Add_Impl(KItemSet *this,int nVersion,ITEMPARAM *pParam,int *pnMagicLevel,int nExtParamMask
                  )

{
  KItem *pItem;
  int iVar1;
  int nIdx;
  BOOL BVar2;
  int iVar3;
  int iVar4;
  TItemInfo *pTVar5;
  int i;
  
                    /* Unresolved local var: KItem * pItem@[???]
                       Unresolved local var: KItemGenerator * curItemGen@[???]
                       Unresolved local var: BOOL bOK@[???] */
  nIdx = FindFree(this);
  if (nIdx == 0) {
    return 0;
  }
  if (nVersion == -1) {
    nVersion = ::::g_SubWorldSet.m_nGameVersion;
  }
  else if (::::g_SubWorldSet.m_nGameVersion < nVersion) {
    return 0;
  }
  if (-1 < nVersion) {
    pItem = ::::Item + nIdx;
    (pItem->m_GeneratorParam).nVersion = nVersion;
    (pItem->m_GeneratorParam).uRandomSeed = pParam->nRandSeed;
    if ((nExtParamMask & 1U) != 0) {
                    /* Unresolved local var: BYTE btOldValue@[???] */
      pItem->m_arybtExParam[0] = pParam->bExtParam0;
    }
    if ((nExtParamMask & 2U) != 0) {
                    /* Unresolved local var: BYTE btOldValue@[???] */
      pItem->m_arybtExParam[1] = pParam->bExtParam1;
    }
    BVar2 = KItemGenerator::Gen_Item
                      (::::g_pItemGen + nVersion,pItem,pParam->nGenre,pParam->nQuality,
                       pParam->nDetail,pParam->nParticular,pParam->nSeries,pParam->nLevel,
                       pnMagicLevel,pParam->nLuck,1);
    if (BVar2 != 0) {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nGenre@[???] */
      iVar1 = (pItem->m_CommonAttrib).nItemGenre;
      if ((-1 < iVar1) && (iVar1 < 8)) {
        for (iVar4 = 0;
            iVar4 < ((int)::::g_ForbitItem.m_arItems[iVar1].
                          super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                          ._M_impl._M_finish -
                     (int)::::g_ForbitItem.m_arItems[iVar1].
                          super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                          ._M_impl._M_start >> 2) * 0x3f2b3885; iVar4 = iVar4 + 1) {
                    /* Unresolved local var: TItemInfo * info@[???] */
          pTVar5 = ::::g_ForbitItem.m_arItems[iVar1].
                   super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                   ._M_impl._M_start + iVar4;
          if ((((-1 < pTVar5->nLevel) && (pTVar5->nLevel != (pItem->m_CommonAttrib).nLevel)) ||
              ((pTVar5->nGenre != -1 && (pTVar5->nGenre != iVar1)))) ||
             ((pTVar5->nQuality != -1 && (pTVar5->nQuality != (pItem->m_CommonAttrib).nItemQuality))
             )) goto LAB_08083c60;
          iVar3 = (pItem->m_CommonAttrib).nItemQuality;
          if ((iVar3 == 1) || (iVar3 == 4)) {
            if (pTVar5->bDetailRang == '\0') {
              if ((pTVar5->nDetailType == -1) ||
                 (pTVar5->nDetailType == (pItem->m_CommonAttrib).nRecordIndex + 1)) {
LAB_08083d23:
                (pItem->m_forbitProp).bForbitMove = (pTVar5->forbitProp).bForbitMove;
                (pItem->m_forbitProp).bForbitThrowAway = (pTVar5->forbitProp).bForbitThrowAway;
                (pItem->m_forbitProp).bForbitTrade = (pTVar5->forbitProp).bForbitTrade;
                (pItem->m_forbitProp).bForbitSell = (pTVar5->forbitProp).bForbitSell;
                (pItem->m_forbitProp).bIsValuable = (pTVar5->forbitProp).bIsValuable;
                (pItem->m_forbitProp).bForbitDrop = (pTVar5->forbitProp).bForbitDrop;
                goto LAB_08083d71;
              }
            }
            else if ((pTVar5->bDetailRang == '\x01') &&
                    (iVar3 = (pItem->m_CommonAttrib).nRecordIndex + 1, pTVar5->nDetailType <= iVar3)
                    ) {
LAB_08083d1a:
              if (iVar3 <= pTVar5->nDetailType2) goto LAB_08083d23;
            }
          }
          else if (pTVar5->bParticulRang == '\0') {
            if ((pTVar5->nParticulType == -1) ||
               (pTVar5->nParticulType == (pItem->m_CommonAttrib).nParticularType))
            goto LAB_08083cd7;
          }
          else if ((pTVar5->bParticulRang == '\x01') &&
                  ((iVar3 = (pItem->m_CommonAttrib).nParticularType, pTVar5->nParticulType <= iVar3
                   && (iVar3 <= pTVar5->nParticulType2)))) {
LAB_08083cd7:
            if (pTVar5->bDetailRang == '\0') {
              if ((pTVar5->nDetailType == -1) ||
                 (pTVar5->nDetailType == (pItem->m_CommonAttrib).nDetailType)) goto LAB_08083d23;
            }
            else if ((pTVar5->bDetailRang == '\x01') &&
                    (iVar3 = (pItem->m_CommonAttrib).nDetailType, pTVar5->nDetailType <= iVar3))
            goto LAB_08083d1a;
          }
LAB_08083c60:
        }
        (pItem->m_forbitProp).bForbitMove = '\0';
        (pItem->m_forbitProp).bForbitThrowAway = '\0';
        (pItem->m_forbitProp).bForbitTrade = '\0';
        (pItem->m_forbitProp).bForbitSell = '\0';
        (pItem->m_forbitProp).bIsValuable = '\0';
      }
LAB_08083d71:
      SetID(this,nIdx);
      KLinkArray::Remove(&this->m_FreeIdx,nIdx);
      KLinkArray::Insert(&this->m_UseIdx,nIdx);
      this->m_nNumItems = this->m_nNumItems + 1;
      return nIdx;
    }
  }
  return 0;
}

// ============================================================================
// KItemSet::Add
// Address : 0x08083e80  |  Size: 336 bytes
// Symbol  : _ZN8KItemSet3AddEiiiiiiiPiijP8IItemEnvhhi
// ============================================================================
/* DWARF original prototype: int Add(KItemSet * this, int nItemGenre, int nItemQuality, int nSeries,
   int nLevel, int nLuck, int nDetailType, int nParticularType, int * pnMagicLevel, int nVersion,
   UINT nRandomSeed, IItemEnv * pEnv, BYTE bExtParam0, BYTE bExtParam1, int nExtParamMask) */

int __thiscall
KItemSet::Add(KItemSet *this,int nItemGenre,int nItemQuality,int nSeries,int nLevel,int nLuck,
             int nDetailType,int nParticularType,int *pnMagicLevel,int nVersion,UINT nRandomSeed,
             IItemEnv *pEnv,BYTE bExtParam0,BYTE bExtParam1,int nExtParamMask)

{
  BOOL BVar1;
  DWORD DVar2;
  int iVar3;
  int iVar4;
  KItem *pKVar5;
  ITEMPARAM *pIVar6;
  ITEMPARAM local_34;
  
  pIVar6 = &local_34;
                    /* Unresolved local var: ITEMPARAM param@[???]
                       Unresolved local var: int nIndex@[???]
                       Unresolved local var: KItem * pItem@[???] */
  for (iVar4 = 9; iVar4 != 0; iVar4 = iVar4 + -1) {
    pIVar6->nGenre = 0;
    pIVar6 = (ITEMPARAM *)&pIVar6->nDetail;
  }
  local_34.nGenre = nItemGenre;
  local_34.nDetail = nDetailType;
  local_34.nParticular = nParticularType;
  local_34.nQuality = nItemQuality;
  local_34.nSeries = nSeries;
  local_34.nLevel = nLevel;
  local_34.nLuck = nLuck;
  local_34.nRandSeed = nRandomSeed;
  local_34.bExtParam0 = bExtParam0;
  local_34.bExtParam1 = bExtParam1;
  iVar4 = Add_Impl(this,nVersion,&local_34,pnMagicLevel,nExtParamMask);
  if (0 < iVar4) {
    if (pEnv != (IItemEnv *)0x0) {
      pKVar5 = ::::Item + iVar4;
      BVar1 = CanLogThisItem(this,pKVar5);
      if (BVar1 != 0) {
        iVar3 = (**pEnv->_vptr_IItemEnv)(pEnv);
        KSG_LogFile::printf_t
                  (&::::g_ItemLogFile,
                   "AddItem[%s] Genre:%d, Quality:%d, Series:%d, Level:%d, Luck:%d, DetailType:%d, ParticularType:%d, RandomSeed:%d, GenTime:%u, Env:%s\r\n"
                   ,(pKVar5->m_CommonAttrib).szItemName,nItemGenre,nItemQuality,nSeries,nLevel,nLuck
                   ,nDetailType,nParticularType,nRandomSeed,pKVar5->m_dwGenTime,iVar3);
      }
    }
    pKVar5 = ::::Item + iVar4;
    DVar2 = gCalcItemExchangeValue(pKVar5);
    pKVar5->m_dwExchangeValue = DVar2;
    pKVar5 = ::::Item + iVar4;
    DVar2 = gCalcItemFortuneValue(pKVar5);
    pKVar5->m_dwFortuneValue = DVar2;
  }
  return iVar4;
}
