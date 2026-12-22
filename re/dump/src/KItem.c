/*
 * KItem
 * Thuoc tinh, do ben, Abrade cua tung vat pham (47 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_d5492fde47b2fda42d5666641ad1414e160e4d9cbd27ae47ae1b8bac9a2bad39)
 * Functions: 47/47 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x0806e6a0  (  28 bytes)  KItem::GetRequirement  [ok]
// 0x0806e6c0  (  60 bytes)  KItem::SetAttribute_Req  [ok]
// 0x0806e700  ( 146 bytes)  KItem::SetAttribute_MA_Scale  [ok]
// 0x0806e7a0  (  44 bytes)  KItem::SetAttrib_Req  [ok]
// 0x0806e7d0  ( 107 bytes)  KItem::SetAttrib_MA  [ok]
// 0x0806e840  (  85 bytes)  KItem::SetBaseAttrib  [ok]
// 0x0806e8a0  (  85 bytes)  KItem::SetRequireAttrib  [ok]
// 0x0806e900  (   9 bytes)  KItem::SetMagicAttrib  [ok]
// 0x0806e910  (  85 bytes)  KItem::AbradePercent  [ok]
// 0x0806e970  (  50 bytes)  KItem::GetOrgMaxDurability  [ok]
// 0x0806e9b0  (  44 bytes)  KItem::GetTotalMagicLevel  [ok]
// 0x0806e9e0  (  78 bytes)  KItem::CanBeRepaired  [ok]
// 0x0806ea30  (  66 bytes)  KItem::GetPrice  [ok]
// 0x0806ea80  (  10 bytes)  KItem::GetItemValue  [ok]
// 0x0806ea90  (   7 bytes)  KItem::IsDupedItem  [ok]
// 0x0806eaa0  (   7 bytes)  KItem::ForBitForDupedItem  [ok]
// 0x0806eab0  (  10 bytes)  KItem::GetDescription  [ok]
// 0x0806eac0  (  92 bytes)  KItem::Trans2BrokenEquip  [ok]
// 0x0806eb20  ( 198 bytes)  KItem::ActivateExtMagicAttrib  [ok]
// 0x0806ebf0  (  67 bytes)  KItem::ApplyHiddenMagicAttribToNPC  [ok]
// 0x0806ec40  ( 240 bytes)  KItem::RemoveMagicAttribFromNPC  [ok]
// 0x0806ed30  ( 152 bytes)  KItem::ApplyMagicAttribToNPC  [ok]
// 0x0806edd0  ( 108 bytes)  KItem::RemoveBaseAttribFromNPC  [ok]
// 0x0806ee40  (  62 bytes)  KItem::RemoveBaseAndMagicAttribFromNPC  [ok]
// 0x0806ee80  (  75 bytes)  KItem::ApplyBaseAttribToNPC  [ok]
// 0x0806eed0  (  62 bytes)  KItem::ApplyBaseAndMagicAttribToNPC  [ok]
// 0x0806ef10  ( 394 bytes)  KItem::Script_GetRepairPrice  [ok]
// 0x0806f0a0  ( 183 bytes)  KItem::GetRepairPrice  [ok]
// 0x0806f160  ( 502 bytes)  KItem::Clear  [ok]
// 0x0806f450  ( 227 bytes)  KItem::Restore2NormalEquip  [ok]
// 0x0806f540  ( 110 bytes)  KItem::SetAttribute_Common  [ok]
// 0x0806f5b0  ( 587 bytes)  KItem::ModifyBrokenFlag  [ok]
// 0x0806f8d0  ( 128 bytes)  KItem::RemoveHiddenMagicAttribFromNPC  [ok]
// 0x0806fb80  ( 127 bytes)  KItem::Remove  [ok]
// 0x08070000  ( 461 bytes)  KItem::GetGmCommand  [ok]
// 0x080701d0  (  93 bytes)  KItem::GetDurRepairPrice  [ok]
// 0x08070230  ( 329 bytes)  KItem::IsSameForStackWith  [ok]
// 0x08070380  ( 113 bytes)  KItem::Abrade  [ok]
// 0x08070400  ( 509 bytes)  KItem::GetPlatinaMagicAttributes  [ok]
// 0x08070600  ( 262 bytes)  KItem::GetPtMagicAttrExValue  [ok]
// 0x08070710  ( 225 bytes)  KItem::SetAttribute_MA  [ok]
// 0x08070800  (  68 bytes)  KItem::SetAttrib_MA  [ok]
// 0x08070850  ( 209 bytes)  KItem::SetAttribute_Base  [ok]
// 0x08070930  (  84 bytes)  KItem::SetAttrib_Base  [ok]
// 0x08070990  (  87 bytes)  KItem::SetAttrib_CBR  [ok]
// 0x080709f0  ( 216 bytes)  KItem::MakeMagicAttrib  [ok]
// 0x08070ad0  ( 302 bytes)  KItem::SetExtSuiteAttrib  [ok]

// ============================================================================
// KItem::GetRequirement
// Address : 0x0806e6a0  |  Size: 28 bytes
// Symbol  : _ZN5KItem14GetRequirementEi
// ============================================================================
/* DWARF original prototype: KMagicAttrib * GetRequirement(KItem * this, int nReq) */

KMagicAttrib * __thiscall KItem::GetRequirement(KItem *this,int nReq)

{
  KMagicAttrib *pKVar1;
  
                    /* Unresolved local var: int nMax@[???] */
  pKVar1 = (KMagicAttrib *)0x0;
  if (nReq < 6) {
    pKVar1 = this->m_aryRequireAttrib + nReq;
  }
  return pKVar1;
}

// ============================================================================
// KItem::SetAttribute_Req
// Address : 0x0806e6c0  |  Size: 60 bytes
// Symbol  : _ZN5KItem16SetAttribute_ReqEPK9KEQCP_REQP12KMagicAttribi
// ============================================================================
void KItem::SetAttribute_Req(anon_struct_dwarf_1d4517 *pReq,KMagicAttrib *pAttrs,int nCount)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int i@[DW_OP_reg1(ECX)] */
  if (0 < nCount) {
    iVar2 = 0;
    do {
                    /* Unresolved local var: KMagicAttrib * pDst@[???]
                       Unresolved local var: anon_struct.dwarf_1d4517 * pSrc@[???] */
      pAttrs->nAttribType = pReq[iVar2].nType;
      iVar1 = pReq[iVar2].nPara;
      iVar2 = iVar2 + 1;
      pAttrs->nValue[1] = 0;
      pAttrs->nValue[2] = 0;
      pAttrs->nValue[0] = iVar1;
      pAttrs = pAttrs + 1;
    } while (iVar2 != nCount);
  }
  return;
}

// ============================================================================
// KItem::SetAttribute_MA_Scale
// Address : 0x0806e700  |  Size: 146 bytes
// Symbol  : _ZN5KItem21SetAttribute_MA_ScaleEPK16KMAGICATTR_SCALEPK5KMACPP12KMagicAttribiPi
// ============================================================================
void KItem::SetAttribute_MA_Scale
               (KMAGICATTR_SCALE *pScales,anon_struct_dwarf_1d4540 *pMA,KMagicAttrib *pAttrs,
               int nCount,int *pnCurDurability)

{
  int *piVar1;
  int iVar2;
  int *piVar3;
  KMAGICATTR_SCALE *pKVar4;
  int iVar5;
  int i;
  KMAGICATTR_SCALE *local_18;
  KMagicAttrib *local_14;
  
  if (0 < nCount) {
    i = 0;
    local_18 = pScales;
    local_14 = pAttrs;
    do {
                    /* Unresolved local var: anon_struct.dwarf_1d4540 * pSrc@[???]
                       Unresolved local var: KMagicAttrib * pDst@[???] */
      iVar5 = 1;
      local_14->nAttribType = pMA->nPropKind;
      pKVar4 = local_18;
      do {
                    /* Unresolved local var: int j@[???]
                       Unresolved local var: int nMin@[DW_OP_reg1(ECX)]
                       Unresolved local var: int nMax@[???]
                       Unresolved local var: KMAGICATTR_SCALE * pScale@[???] */
        iVar2 = pMA->aryRange[iVar5 + -1].nMin;
        piVar3 = &pKVar4->nNumerator;
        piVar1 = &pKVar4->nDenominator;
        pKVar4 = pKVar4 + 1;
        local_14->nValue[iVar5 + -1] =
             ((pMA->aryRange[iVar5 + -1].nMax - iVar2) * *piVar3) / *piVar1 + iVar2;
        iVar5 = iVar5 + 1;
      } while (iVar5 != 4);
      if ((local_14->nAttribType == 0x2b) && (pnCurDurability != (int *)0x0)) {
        *pnCurDurability = -1;
      }
      i = i + 1;
      pMA = pMA + 1;
      local_18 = local_18 + 3;
      local_14 = local_14 + 1;
    } while (i != nCount);
  }
  return;
}

// ============================================================================
// KItem::SetAttrib_Req
// Address : 0x0806e7a0  |  Size: 44 bytes
// Symbol  : _ZN5KItem13SetAttrib_ReqEPK9KEQCP_REQ
// ============================================================================
/* DWARF original prototype: BOOL SetAttrib_Req(KItem * this, anon_struct.dwarf_1d4517 * pReq) */

BOOL __thiscall KItem::SetAttrib_Req(KItem *this,anon_struct_dwarf_1d4517 *pReq)

{
                    /* Unresolved local var: int nCount@[???] */
  SetAttribute_Req(pReq,this->m_aryRequireAttrib,6);
  return 1;
}

// ============================================================================
// KItem::SetAttrib_MA
// Address : 0x0806e7d0  |  Size: 107 bytes
// Symbol  : _ZN5KItem12SetAttrib_MAEPK12KMagicAttrib
// ============================================================================
/* DWARF original prototype: BOOL SetAttrib_MA(KItem * this, KMagicAttrib * pMA) */

BOOL __thiscall KItem::SetAttrib_MA(KItem *this,KMagicAttrib *pMA)

{
  int iVar1;
  BOOL BVar2;
  int iVar3;
  
                    /* Unresolved local var: int nCount@[???] */
  BVar2 = 0;
  if (pMA != (KMagicAttrib *)0x0) {
    iVar3 = 0;
    do {
      while( true ) {
        *(undefined4 *)((int)this->m_aryMagicAttrib[0].nValue + iVar3 + -4) =
             *(undefined4 *)((int)pMA->nValue + iVar3 + -4);
        iVar1 = *(int *)((int)this->m_aryMagicAttrib[0].nValue + iVar3 + -4);
        *(undefined4 *)((int)this->m_aryMagicAttrib[0].nValue + iVar3) =
             *(undefined4 *)((int)pMA->nValue + iVar3);
        *(undefined4 *)((int)this->m_aryMagicAttrib[0].nValue + iVar3 + 4) =
             *(undefined4 *)((int)pMA->nValue + iVar3 + 4);
        *(undefined4 *)((int)this->m_aryMagicAttrib[0].nValue + iVar3 + 8) =
             *(undefined4 *)((int)pMA->nValue + iVar3 + 8);
        if (iVar1 != 0x2b) break;
        iVar3 = iVar3 + 0x10;
        this->m_nCurrentDur = -1;
        if (iVar3 == 0x60) goto LAB_0806e833;
      }
                    /* Unresolved local var: int i@[???] */
      iVar3 = iVar3 + 0x10;
    } while (iVar3 != 0x60);
LAB_0806e833:
    BVar2 = 1;
  }
  return BVar2;
}

// ============================================================================
// KItem::SetBaseAttrib
// Address : 0x0806e840  |  Size: 85 bytes
// Symbol  : _ZN5KItem13SetBaseAttribEPK12KMagicAttrib
// ============================================================================
/* DWARF original prototype: BOOL SetBaseAttrib(KItem * this, KMagicAttrib * pAttrib) */

BOOL __thiscall KItem::SetBaseAttrib(KItem *this,KMagicAttrib *pAttrib)

{
  BOOL BVar1;
  int iVar2;
  int iVar3;
  
  BVar1 = 0;
  if (pAttrib != (KMagicAttrib *)0x0) {
    iVar2 = 0;
    do {
                    /* Unresolved local var: int i@[???] */
      iVar3 = iVar2 + 1;
      this->m_aryBaseAttrib[0].nAttribType = pAttrib[iVar2].nAttribType;
      this->m_aryBaseAttrib[0].nValue[0] = pAttrib[iVar2].nValue[0];
      this->m_aryBaseAttrib[0].nValue[1] = pAttrib[iVar2].nValue[1];
      this->m_aryBaseAttrib[0].nValue[2] = pAttrib[iVar2].nValue[2];
      this = (KItem *)&(this->m_CommonAttrib).nObjIdx;
      iVar2 = iVar3;
    } while (iVar3 != 7);
    BVar1 = 1;
  }
  return BVar1;
}

// ============================================================================
// KItem::SetRequireAttrib
// Address : 0x0806e8a0  |  Size: 85 bytes
// Symbol  : _ZN5KItem16SetRequireAttribEPK12KMagicAttrib
// ============================================================================
/* DWARF original prototype: BOOL SetRequireAttrib(KItem * this, KMagicAttrib * pAttrib) */

BOOL __thiscall KItem::SetRequireAttrib(KItem *this,KMagicAttrib *pAttrib)

{
  BOOL BVar1;
  int iVar2;
  int iVar3;
  
  BVar1 = 0;
  if (pAttrib != (KMagicAttrib *)0x0) {
    iVar2 = 0;
    do {
                    /* Unresolved local var: int i@[???] */
      iVar3 = iVar2 + 1;
      this->m_aryRequireAttrib[0].nAttribType = pAttrib[iVar2].nAttribType;
      this->m_aryRequireAttrib[0].nValue[0] = pAttrib[iVar2].nValue[0];
      this->m_aryRequireAttrib[0].nValue[1] = pAttrib[iVar2].nValue[1];
      this->m_aryRequireAttrib[0].nValue[2] = pAttrib[iVar2].nValue[2];
      this = (KItem *)&(this->m_CommonAttrib).nObjIdx;
      iVar2 = iVar3;
    } while (iVar3 != 6);
    BVar1 = 1;
  }
  return BVar1;
}

// ============================================================================
// KItem::SetMagicAttrib
// Address : 0x0806e900  |  Size: 9 bytes
// Symbol  : _ZN5KItem14SetMagicAttribEPK12KMagicAttrib
// ============================================================================
/* DWARF original prototype: BOOL SetMagicAttrib(KItem * this, KMagicAttrib * pAttrib) */

BOOL __thiscall KItem::SetMagicAttrib(KItem *this,KMagicAttrib *pAttrib)

{
  BOOL BVar1;
  
  BVar1 = SetAttrib_MA(this,pAttrib);
  return BVar1;
}

// ============================================================================
// KItem::AbradePercent
// Address : 0x0806e910  |  Size: 85 bytes
// Symbol  : _ZN5KItem13AbradePercentEi
// ============================================================================
/* DWARF original prototype: int AbradePercent(KItem * this, int nPercent) */

int __thiscall KItem::AbradePercent(KItem *this,int nPercent)

{
  int iVar1;
  
  iVar1 = this->m_nCurrentDur;
  if (((iVar1 != -1) && (nPercent - 1U < 100)) && (0 < iVar1)) {
    iVar1 = iVar1 - (nPercent * iVar1) / 100;
    this->m_nCurrentDur = iVar1;
  }
  return iVar1;
}

// ============================================================================
// KItem::GetOrgMaxDurability
// Address : 0x0806e970  |  Size: 50 bytes
// Symbol  : _ZN5KItem19GetOrgMaxDurabilityEv
// ============================================================================
/* DWARF original prototype: int GetOrgMaxDurability(KItem * this) */

int __thiscall KItem::GetOrgMaxDurability(KItem *this)

{
  int *piVar1;
  int iVar2;
  
  iVar2 = 0;
  piVar1 = this->m_aryBaseAttrib[0].nValue;
  do {
                    /* Unresolved local var: int i@[DW_OP_reg1(ECX)] */
    if (this->m_aryBaseAttrib[0].nAttribType == 0x1f) {
      return *piVar1;
    }
    iVar2 = iVar2 + 1;
    piVar1 = piVar1 + 4;
    this = (KItem *)&(this->m_CommonAttrib).nObjIdx;
  } while (iVar2 != 7);
  return -1;
}

// ============================================================================
// KItem::GetTotalMagicLevel
// Address : 0x0806e9b0  |  Size: 44 bytes
// Symbol  : _ZN5KItem18GetTotalMagicLevelEv
// ============================================================================
/* DWARF original prototype: int GetTotalMagicLevel(KItem * this) */

int __thiscall KItem::GetTotalMagicLevel(KItem *this)

{
                    /* Unresolved local var: int nRet@[???] */
                    /* Unresolved local var: int i@[???] */
  return (this->m_GeneratorParam).nGeneratorLevel[1] + (this->m_GeneratorParam).nGeneratorLevel[0] +
         (this->m_GeneratorParam).nGeneratorLevel[2] + (this->m_GeneratorParam).nGeneratorLevel[3] +
         (this->m_GeneratorParam).nGeneratorLevel[4] + (this->m_GeneratorParam).nGeneratorLevel[5];
}

// ============================================================================
// KItem::CanBeRepaired
// Address : 0x0806e9e0  |  Size: 78 bytes
// Symbol  : _ZN5KItem13CanBeRepairedEv
// ============================================================================
/* DWARF original prototype: BOOL CanBeRepaired(KItem * this) */

BOOL __thiscall KItem::CanBeRepaired(KItem *this)

{
  int iVar1;
  BOOL BVar2;
  int iVar3;
  
                    /* Unresolved local var: int nMaxDur@[???] */
  if ((((this->m_CommonAttrib).nItemGenre == 0) && ((this->m_CommonAttrib).nDetailType != 0xb)) &&
     (this->m_nCurrentDur != -1)) {
    iVar1 = this->m_nMaxDurability;
    BVar2 = 1;
    if (iVar1 <= this->m_nCurrentDur) {
      iVar3 = GetOrgMaxDurability(this);
      return (uint)(iVar1 != iVar3);
    }
  }
  else {
    BVar2 = 0;
  }
  return BVar2;
}

// ============================================================================
// KItem::GetPrice
// Address : 0x0806ea30  |  Size: 66 bytes
// Symbol  : _ZN5KItem8GetPriceEv
// ============================================================================
/* DWARF original prototype: int GetPrice(KItem * this) */

int __thiscall KItem::GetPrice(KItem *this)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
  iVar1 = (this->m_CommonAttrib).nPrice;
  if (iVar1 < 1) {
    return 0;
  }
                    /* Unresolved local var: int nCount@[???] */
  if (((this->m_CommonAttrib).bStack != 0) && (iVar2 = this->m_nCurrentDur, 0 < iVar2)) {
    iVar3 = this->m_nMaxDurability;
    if (iVar3 < 1) {
      iVar3 = 1;
    }
    if (iVar2 <= iVar3) goto LAB_0806ea65;
  }
  iVar2 = 1;
LAB_0806ea65:
  return iVar2 * iVar1;
}

// ============================================================================
// KItem::GetItemValue
// Address : 0x0806ea80  |  Size: 10 bytes
// Symbol  : _ZN5KItem12GetItemValueEv
// ============================================================================
/* DWARF original prototype: int GetItemValue(KItem * this) */

int __thiscall KItem::GetItemValue(KItem *this)

{
  return 1;
}

// ============================================================================
// KItem::IsDupedItem
// Address : 0x0806ea90  |  Size: 7 bytes
// Symbol  : _ZN5KItem11IsDupedItemEv
// ============================================================================
/* DWARF original prototype: BOOL IsDupedItem(KItem * this) */

BOOL __thiscall KItem::IsDupedItem(KItem *this)

{
  return 0;
}

// ============================================================================
// KItem::ForBitForDupedItem
// Address : 0x0806eaa0  |  Size: 7 bytes
// Symbol  : _ZN5KItem18ForBitForDupedItemEv
// ============================================================================
/* DWARF original prototype: BOOL ForBitForDupedItem(KItem * this) */

BOOL __thiscall KItem::ForBitForDupedItem(KItem *this)

{
  return 0;
}

// ============================================================================
// KItem::GetDescription
// Address : 0x0806eab0  |  Size: 10 bytes
// Symbol  : _ZN5KItem14GetDescriptionEv
// ============================================================================
/* DWARF original prototype: LPCSTR GetDescription(KItem * this) */

LPCSTR __thiscall KItem::GetDescription(KItem *this)

{
  return "";
}

// ============================================================================
// KItem::Trans2BrokenEquip
// Address : 0x0806eac0  |  Size: 92 bytes
// Symbol  : _ZN5KItem17Trans2BrokenEquipEv
// ============================================================================
/* DWARF original prototype: BOOL Trans2BrokenEquip(KItem * this) */

BOOL __thiscall KItem::Trans2BrokenEquip(KItem *this)

{
  int iVar1;
  anon_struct_dwarf_1d53d6 *paVar2;
  
                    /* Unresolved local var: KLibOfBPT * pBPTLib@[???]
                       Unresolved local var: KBASICPROP_BROKEN_EQUIP * pBroken@[???] */
  iVar1 = (this->m_GeneratorParam).nVersion;
  paVar2 = _BPT_GetRecord<KBASICPROP_TOWNPORTAL>
                     (0,::::g_pItemGen[iVar1].m_BPTLib.m_BPTBrokenEquip.super_KBPT_TownPortal.
                        super_KBasicPropertyTable.m_nNumOfEntries,
                      ::::g_pItemGen[iVar1].m_BPTLib.m_BPTBrokenEquip.super_KBPT_TownPortal.
                      super_KBasicPropertyTable.m_pBuf);
  if (paVar2 != (anon_struct_dwarf_1d53d6 *)0x0) {
                    /* Unresolved local var: anon_struct.dwarf_1d5b9f * pCA@[???] */
    (this->m_CommonAttrib).nWidth = paVar2->m_nWidth;
    (this->m_CommonAttrib).nHeight = paVar2->m_nHeight;
    (this->m_CommonAttrib).nPrice = paVar2->m_nPrice;
  }
  return 1;
}

// ============================================================================
// KItem::ActivateExtMagicAttrib
// Address : 0x0806eb20  |  Size: 198 bytes
// Symbol  : _ZNK5KItem22ActivateExtMagicAttribEiib
// ============================================================================
/* DWARF original prototype: void ActivateExtMagicAttrib(KItem * this, int nNpcIndex, int nId, bool
   bActivate) */

void __thiscall KItem::ActivateExtMagicAttrib(KItem *this,int nNpcIndex,int nId,bool bActivate)

{
  KMagicAttrib local_18;
  
  if ((1 < (uint)nId) || (this->m_asExtMagicAttrib[nId].nAttribType < 1)) {
    return;
  }
                    /* Unresolved local var: KMagicAttrib Attrib@[???] */
  local_18.nAttribType = this->m_asExtMagicAttrib[nId].nAttribType;
  if (bActivate) {
    local_18.nValue[0] = this->m_asExtMagicAttrib[nId].nValue[0];
    local_18.nValue[1] = this->m_asExtMagicAttrib[nId].nValue[1];
    local_18.nValue[2] = this->m_asExtMagicAttrib[nId].nValue[2];
  }
  else {
    local_18.nValue[0] = -this->m_asExtMagicAttrib[nId].nValue[0];
    local_18.nValue[1] = -this->m_asExtMagicAttrib[nId].nValue[1];
    local_18.nValue[2] = -this->m_asExtMagicAttrib[nId].nValue[2];
  }
  KNpc::ModifyAttrib(::::Npc + nNpcIndex,nNpcIndex,&local_18,0);
  return;
}

// ============================================================================
// KItem::ApplyHiddenMagicAttribToNPC
// Address : 0x0806ebf0  |  Size: 67 bytes
// Symbol  : _ZN5KItem27ApplyHiddenMagicAttribToNPCEP4KNpci
// ============================================================================
/* DWARF original prototype: void ApplyHiddenMagicAttribToNPC(KItem * this, KNpc * pNpc, int
   nMagicActive) */

void __thiscall KItem::ApplyHiddenMagicAttribToNPC(KItem *this,KNpc *pNpc,int nMagicActive)

{
                    /* Unresolved local var: KMagicAttrib * pAttrib@[???] */
  if ((0 < nMagicActive) && (this->m_aryRequireAttrib[nMagicActive * 2 + 5].nAttribType != -1)) {
    KNpc::ModifyAttrib(pNpc,pNpc->m_Index,this->m_aryRequireAttrib + nMagicActive * 2 + 5,0);
  }
  return;
}

// ============================================================================
// KItem::RemoveMagicAttribFromNPC
// Address : 0x0806ec40  |  Size: 240 bytes
// Symbol  : _ZN5KItem24RemoveMagicAttribFromNPCEP4KNpci
// ============================================================================
/* DWARF original prototype: void RemoveMagicAttribFromNPC(KItem * this, KNpc * pNpc, int
   nMagicActive) */

void __thiscall KItem::RemoveMagicAttribFromNPC(KItem *this,KNpc *pNpc,int nMagicActive)

{
  int *piVar1;
  uint uVar2;
  KMagicAttrib local_20;
  
                    /* Unresolved local var: int nCount@[???] */
  uVar2 = 0;
  piVar1 = this->m_aryRequireAttrib[5].nValue + 2;
  do {
    if (piVar1[1] != -1) {
      if ((uVar2 & 1) == 0) {
        local_20.nAttribType = piVar1[1];
        local_20.nValue[0] = -piVar1[2];
        local_20.nValue[1] = -piVar1[3];
        local_20.nValue[2] = -piVar1[4];
        KNpc::ModifyAttrib(pNpc,pNpc->m_Index,&local_20,1);
      }
      else {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KMagicAttrib * pAttrib@[???]
                       Unresolved local var: KMagicAttrib RemoveAttrib@[???] */
        if (0 < nMagicActive) {
          local_20.nAttribType = piVar1[1];
          nMagicActive = nMagicActive + -1;
          local_20.nValue[0] = -piVar1[2];
          local_20.nValue[1] = -piVar1[3];
          local_20.nValue[2] = -piVar1[4];
          KNpc::ModifyAttrib(pNpc,pNpc->m_Index,&local_20,1);
        }
      }
    }
    piVar1 = piVar1 + 4;
    uVar2 = uVar2 + 1;
  } while (uVar2 != 6);
  return;
}

// ============================================================================
// KItem::ApplyMagicAttribToNPC
// Address : 0x0806ed30  |  Size: 152 bytes
// Symbol  : _ZN5KItem21ApplyMagicAttribToNPCEP4KNpci
// ============================================================================
/* DWARF original prototype: void ApplyMagicAttribToNPC(KItem * this, KNpc * pNpc, int nMagicActive)
    */

void __thiscall KItem::ApplyMagicAttribToNPC(KItem *this,KNpc *pNpc,int nMagicActive)

{
  KMagicAttrib *pData;
  int *piVar1;
  uint uVar2;
  
                    /* Unresolved local var: int nCount@[???] */
  uVar2 = 0;
  piVar1 = this->m_aryRequireAttrib[5].nValue + 2;
LAB_0806ed80:
  do {
    pData = (KMagicAttrib *)(piVar1 + 1);
    if (piVar1[1] != -1) {
      if ((uVar2 & 1) == 0) {
        uVar2 = uVar2 + 1;
        piVar1 = piVar1 + 4;
        KNpc::ModifyAttrib(pNpc,pNpc->m_Index,pData,0);
        if (uVar2 == 6) {
          return;
        }
        goto LAB_0806ed80;
      }
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KMagicAttrib * pAttrib@[???] */
      if (0 < nMagicActive) {
        nMagicActive = nMagicActive + -1;
        KNpc::ModifyAttrib(pNpc,pNpc->m_Index,pData,0);
      }
    }
    uVar2 = uVar2 + 1;
    piVar1 = piVar1 + 4;
    if (uVar2 == 6) {
      return;
    }
  } while( true );
}

// ============================================================================
// KItem::RemoveBaseAttribFromNPC
// Address : 0x0806edd0  |  Size: 108 bytes
// Symbol  : _ZN5KItem23RemoveBaseAttribFromNPCEP4KNpc
// ============================================================================
/* DWARF original prototype: void RemoveBaseAttribFromNPC(KItem * this, KNpc * pNpc) */

void __thiscall KItem::RemoveBaseAttribFromNPC(KItem *this,KNpc *pNpc)

{
  int *piVar1;
  int iVar2;
  KMagicAttrib local_20;
  
                    /* Unresolved local var: int nCount@[???] */
  iVar2 = 0;
  piVar1 = &(this->m_CommonAttrib).nRecordIndex;
  do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KMagicAttrib * pAttrib@[???] */
    if (piVar1[1] != -1) {
                    /* Unresolved local var: KMagicAttrib RemoveAttrib@[???] */
      local_20.nAttribType = piVar1[1];
      local_20.nValue[0] = -piVar1[2];
      local_20.nValue[1] = -piVar1[3];
      local_20.nValue[2] = -piVar1[4];
      KNpc::ModifyAttrib(pNpc,pNpc->m_Index,&local_20,1);
    }
    iVar2 = iVar2 + 1;
    piVar1 = piVar1 + 4;
  } while (iVar2 != 7);
  return;
}

// ============================================================================
// KItem::RemoveBaseAndMagicAttribFromNPC
// Address : 0x0806ee40  |  Size: 62 bytes
// Symbol  : _ZN5KItem31RemoveBaseAndMagicAttribFromNPCEP4KNpci
// ============================================================================
/* DWARF original prototype: void RemoveBaseAndMagicAttribFromNPC(KItem * this, KNpc * pNpc, int
   nMagicActive) */

void __thiscall KItem::RemoveBaseAndMagicAttribFromNPC(KItem *this,KNpc *pNpc,int nMagicActive)

{
  RemoveBaseAttribFromNPC(this,pNpc);
  RemoveMagicAttribFromNPC(this,pNpc,nMagicActive);
  return;
}

// ============================================================================
// KItem::ApplyBaseAttribToNPC
// Address : 0x0806ee80  |  Size: 75 bytes
// Symbol  : _ZN5KItem20ApplyBaseAttribToNPCEP4KNpc
// ============================================================================
/* DWARF original prototype: void ApplyBaseAttribToNPC(KItem * this, KNpc * pNpc) */

void __thiscall KItem::ApplyBaseAttribToNPC(KItem *this,KNpc *pNpc)

{
  int *piVar1;
  int iVar2;
  
                    /* Unresolved local var: int nCount@[???] */
  iVar2 = 0;
  piVar1 = &(this->m_CommonAttrib).nRecordIndex;
  do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KMagicAttrib * pAttrib@[???] */
    if (piVar1[1] != -1) {
      KNpc::ModifyAttrib(pNpc,pNpc->m_Index,(KMagicAttrib *)(piVar1 + 1),0);
    }
    iVar2 = iVar2 + 1;
    piVar1 = piVar1 + 4;
  } while (iVar2 != 7);
  return;
}

// ============================================================================
// KItem::ApplyBaseAndMagicAttribToNPC
// Address : 0x0806eed0  |  Size: 62 bytes
// Symbol  : _ZN5KItem28ApplyBaseAndMagicAttribToNPCEP4KNpci
// ============================================================================
/* DWARF original prototype: void ApplyBaseAndMagicAttribToNPC(KItem * this, KNpc * pNpc, int
   nMagicActive) */

void __thiscall KItem::ApplyBaseAndMagicAttribToNPC(KItem *this,KNpc *pNpc,int nMagicActive)

{
  ApplyBaseAttribToNPC(this,pNpc);
  ApplyMagicAttribToNPC(this,pNpc,nMagicActive);
  return;
}

// ============================================================================
// KItem::Script_GetRepairPrice
// Address : 0x0806ef10  |  Size: 394 bytes
// Symbol  : _ZN5KItem21Script_GetRepairPriceEv
// ============================================================================
/* DWARF original prototype: int Script_GetRepairPrice(KItem * this) */

int __thiscall KItem::Script_GetRepairPrice(KItem *this)

{
  _func_int_varargs *p_Var1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  BOOL BVar9;
  KLuaScript *this_00;
  int iVar10;
  int iVar11;
  int iVar12;
  int iVar13;
  int iVar14;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nResult@[???]
                       Unresolved local var: KLuaScript * pScript@[???]
                       Unresolved local var: int nTopIndex@[???] */
  BVar9 = CanBeRepaired(this);
  iVar14 = -1;
  if (BVar9 != 0) {
    this_00 = g_GetScript("\\script\\item\\repairitem.lua");
    iVar14 = -1;
    if (this_00 != (KLuaScript *)0x0) {
      KLuaScript::SafeCallBegin(this_00,&local_14);
      p_Var1 = (this_00->super_KScript)._vptr_KScript[7];
      iVar10 = GetTotalMagicLevel(this);
      iVar8 = ::::ItemSet.m_sRepairParam.nMagicScale;
      iVar7 = ::::ItemSet.m_sRepairParam.nPriceScale;
      iVar11 = GetPrice(this);
      iVar14 = this->m_nMaxDurability;
      iVar2 = this->m_nCurrentDur;
      iVar12 = GetOrgMaxDurability(this);
      iVar3 = (this->m_CommonAttrib).nDetailType;
      iVar4 = (this->m_CommonAttrib).nItemGenre;
      iVar5 = (this->m_CommonAttrib).nParticularType;
      iVar6 = (this->m_CommonAttrib).nItemQuality;
      iVar13 = KItemSet::SearchID(&::::ItemSet,this->m_dwID);
      iVar14 = (*p_Var1)(this_00,"get_repair_price",1,"dddddddddddd",iVar13,iVar4,iVar6,iVar3,iVar5,
                         iVar12,iVar14,iVar2,iVar11,iVar7,iVar8,iVar10);
      if (iVar14 == 0) {
        KLuaScript::SafeCallEnd(this_00,local_14);
        iVar14 = -1;
      }
      else {
                    /* Unresolved local var: int nResult@[???] */
        KLuaScript::GetValuesFromStack(this_00,"d",&local_18);
        KLuaScript::SafeCallEnd(this_00,local_14);
        iVar14 = local_18;
      }
    }
  }
  return iVar14;
}

// ============================================================================
// KItem::GetRepairPrice
// Address : 0x0806f0a0  |  Size: 183 bytes
// Symbol  : _ZN5KItem14GetRepairPriceEv
// ============================================================================
/* DWARF original prototype: int GetRepairPrice(KItem * this) */

int __thiscall KItem::GetRepairPrice(KItem *this)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int nPrice@[???]
                       Unresolved local var: int nMaxDur@[???]
                       Unresolved local var: int nSumMagic@[???] */
  iVar2 = Script_GetRepairPrice(this);
  if (iVar2 < 0) {
    if (((::::ItemSet.m_sRepairParam.nMagicScale != 0) && ((this->m_CommonAttrib).nItemGenre == 0))
       && (this->m_nCurrentDur != -1)) {
      iVar1 = this->m_nMaxDurability;
      iVar2 = GetTotalMagicLevel(this);
      if (0 < iVar1) {
        iVar2 = iVar2 + ::::ItemSet.m_sRepairParam.nMagicScale;
        iVar3 = GetPrice(this);
        return (iVar2 * ((((iVar3 * ::::ItemSet.m_sRepairParam.nPriceScale) / 100) *
                         (iVar1 - this->m_nCurrentDur)) / iVar1)) /
               ::::ItemSet.m_sRepairParam.nMagicScale;
      }
    }
    iVar2 = 0;
  }
  return iVar2;
}

// ============================================================================
// KItem::Clear
// Address : 0x0806f160  |  Size: 502 bytes
// Symbol  : _ZN5KItem5ClearEv
// ============================================================================
/* DWARF original prototype: void Clear(KItem * this) */

void __thiscall KItem::Clear(KItem *this)

{
  int iVar1;
  KMagicAttrib *pKVar2;
  anon_struct_dwarf_40297 *paVar3;
  
  this->m_dwExchangeValue = 0;
  this->m_dwFortuneValue = 0;
  this->m_wPlatinaMagicIdx[0] = 0;
  this->m_wPlatinaMagicIdx[1] = 0;
  memset(this,0,0x84);
  memset(this->m_aryBaseAttrib,0,0x70);
  memset(this->m_aryRequireAttrib,0,0x60);
  memset(this->m_aryMagicAttrib,0,0x60);
  pKVar2 = this->m_asExtMagicAttrib;
  for (iVar1 = 8; iVar1 != 0; iVar1 = iVar1 + -1) {
    pKVar2->nAttribType = 0;
    pKVar2 = (KMagicAttrib *)pKVar2->nValue;
  }
  paVar3 = &this->m_GeneratorParam;
  for (iVar1 = 9; iVar1 != 0; iVar1 = iVar1 + -1) {
    paVar3->uRandomSeed = 0;
    paVar3 = (anon_struct_dwarf_40297 *)paVar3->nGeneratorLevel;
  }
  this->m_dwID = 0;
  this->m_nBelongSuiteID = -1;
  this->m_nExtSuiteID = -1;
  this->m_nExtSuiteNo = 0;
  this->m_nCurrentDur = -1;
  this->m_nMaxDurability = -1;
  this->m_bStackCmpLevel = 0;
  this->m_bStackCmpSeries = 0;
  this->m_bStackCmpLuck = 0;
  this->m_arybStackCmpMagicLvl[0] = 0;
  this->m_arybStackCmpMagicLvl[1] = 0;
  this->m_arybStackCmpMagicLvl[2] = 0;
  this->m_arybStackCmpMagicLvl[3] = 0;
  this->m_arybStackCmpMagicLvl[4] = 0;
  this->m_arybStackCmpMagicLvl[5] = 0;
  this->m_arybtExParam[0] = '\0';
  this->m_arybtExParam[1] = '\0';
  this->m_wExParam = 0;
  this->m_dwLeftUsageTime = 0xffffffff;
  this->m_dwExpiredTime = 0;
  this->m_wCurrencyType = 0;
  this->m_wComeFromPlace = 0;
  (this->m_forbitProp).bForbitMove = '\0';
  (this->m_forbitProp).bForbitThrowAway = '\0';
  (this->m_forbitProp).bForbitTrade = '\0';
  (this->m_forbitProp).bForbitSell = '\0';
  (this->m_forbitProp).bForbitDrop = '\0';
  (this->m_forbitProp).bIsValuable = '\0';
  (this->m_forbitProp).bIsWrapable = '\0';
  (this->m_forbitProp).field_0x7 = 0;
  (this->m_forbitProp).nMaxWrapCount = 0;
  this->m_dwGenTime = 0;
  this->m_nBelong = 0;
  this->m_nGoodsPrice = 0;
  *(undefined4 *)&this->m_nItemGUID = 0;
  *(undefined4 *)((int)&this->m_nItemGUID + 4) = 0;
  this->m_nBindState = 0;
  this->m_dwNewFeatureNo = 0;
  return;
}

// ============================================================================
// KItem::Restore2NormalEquip
// Address : 0x0806f450  |  Size: 227 bytes
// Symbol  : _ZN5KItem19Restore2NormalEquipEv
// ============================================================================
/* DWARF original prototype: BOOL Restore2NormalEquip(KItem * this) */

BOOL __thiscall KItem::Restore2NormalEquip(KItem *this)

{
  int iVar1;
  int nItemQuality;
  KItemGenerator *pKVar2;
  BOOL BVar3;
  int nDetailType;
  KItem local_288;
  
                    /* Unresolved local var: KItemGenerator * curItemGen@[???]
                       Unresolved local var: KItem tempItem@[???]
                       Unresolved local var: int nDetailType@[???]
                       Unresolved local var: int nQuality@[???]
                       Unresolved local var: BOOL bOK@[???] */
  pKVar2 = ::::g_pItemGen;
  iVar1 = (this->m_GeneratorParam).nVersion;
  KItem(&local_288);
  nItemQuality = (this->m_CommonAttrib).nItemQuality;
  nDetailType = (this->m_CommonAttrib).nDetailType;
  if ((nItemQuality == 1) || (nItemQuality == 4)) {
    nDetailType = (this->m_CommonAttrib).nRecordIndex;
  }
                    /* try { // try from 0806f4e9 to 0806f4ed has its CatchHandler @ 0806f52b */
  BVar3 = KItemGenerator::Gen_BrokenEquipForOrg
                    (pKVar2 + iVar1,nItemQuality,nDetailType,(this->m_CommonAttrib).nParticularType,
                     (this->m_CommonAttrib).nSeries,(this->m_CommonAttrib).nLevel,
                     (this->m_GeneratorParam).nGeneratorLevel,(this->m_GeneratorParam).nLuck,
                     &local_288,1);
  if (BVar3 != 0) {
                    /* Unresolved local var: anon_struct.dwarf_1d5b9f * pCA@[???]
                       Unresolved local var: anon_struct.dwarf_1d5b9f * pCATemp@[???] */
    (this->m_CommonAttrib).nWidth = local_288.m_CommonAttrib.nWidth;
    (this->m_CommonAttrib).nHeight = local_288.m_CommonAttrib.nHeight;
    (this->m_CommonAttrib).nPrice = local_288.m_CommonAttrib.nPrice;
  }
  return BVar3;
}

// ============================================================================
// KItem::SetAttribute_Common
// Address : 0x0806f540  |  Size: 110 bytes
// Symbol  : _ZN5KItem19SetAttribute_CommonEPK19KBASICPROP_BASEDATAP17KItemCommonAttrib
// ============================================================================
void KItem::SetAttribute_Common(KBASICPROP_BASEDATA *pCommon,anon_struct_dwarf_1d5b9f *pCA)

{
  int iVar1;
  
  iVar1 = pCommon->m_nItemGenre;
  pCA->nItemQuality = 0;
  pCA->nItemGenre = iVar1;
  pCA->nDetailType = pCommon->m_nDetailType;
  pCA->nParticularType = pCommon->m_nParticularType;
  pCA->nObjIdx = pCommon->m_nObjIdx;
  pCA->bStack = pCommon->m_bStack;
  pCA->nWidth = pCommon->m_nWidth;
  pCA->nHeight = pCommon->m_nHeight;
  pCA->nPrice = pCommon->m_nPrice;
  pCA->nLevel = pCommon->m_nLevel;
  pCA->nSeries = pCommon->m_nSeries;
  strcpy(pCA->szItemName,pCommon->m_szName);
  pCA->nRecordIndex = 0;
  return;
}

// ============================================================================
// KItem::ModifyBrokenFlag
// Address : 0x0806f5b0  |  Size: 587 bytes
// Symbol  : _ZN5KItem16ModifyBrokenFlagEi
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: BOOL ModifyBrokenFlag(KItem * this, BOOL bBroken) */

BOOL __thiscall KItem::ModifyBrokenFlag(KItem *this,BOOL bBroken)

{
  int iVar1;
  int iVar2;
  int iVar3;
  TItemInfo *pTVar4;
  
                    /* Unresolved local var: int nOldGenre@[???] */
  iVar1 = (this->m_CommonAttrib).nItemGenre;
  if ((iVar1 != 0) && (iVar1 != 7)) {
    return 0;
  }
  if (bBroken == 0) {
    (this->m_CommonAttrib).nItemGenre = 0;
    iVar3 = (this->m_CommonAttrib).nItemGenre;
  }
  else {
    (this->m_CommonAttrib).nItemGenre = 7;
    iVar3 = (this->m_CommonAttrib).nItemGenre;
  }
  if (iVar1 != iVar3) {
    if (bBroken == 0) {
      Restore2NormalEquip(this);
    }
    else {
      Trans2BrokenEquip(this);
    }
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nGenre@[???] */
    if (((this != (KItem *)0x0) && (iVar1 = (this->m_CommonAttrib).nItemGenre, -1 < iVar1)) &&
       (iVar1 < 8)) {
      iVar3 = 0;
      do {
        if (((int)::::g_ForbitItem.m_arItems[iVar1].
                  super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                  ._M_impl._M_finish -
             (int)::::g_ForbitItem.m_arItems[iVar1].
                  super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                  ._M_impl._M_start >> 2) * 0x3f2b3885 <= iVar3) {
          (this->m_forbitProp).bForbitMove = '\0';
          (this->m_forbitProp).bForbitThrowAway = '\0';
          (this->m_forbitProp).bForbitTrade = '\0';
          (this->m_forbitProp).bForbitSell = '\0';
          (this->m_forbitProp).bIsValuable = '\0';
          return 1;
        }
                    /* Unresolved local var: TItemInfo * info@[???] */
        pTVar4 = ::::g_ForbitItem.m_arItems[iVar1].
                 super__Vector_base<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo,std::allocator<KForbitItemBase<KItem,_KIniFile,_8>::TItemInfo>_>
                 ._M_impl._M_start + iVar3;
        if ((((pTVar4->nLevel < 0) || (pTVar4->nLevel == (this->m_CommonAttrib).nLevel)) &&
            ((pTVar4->nGenre == -1 || (pTVar4->nGenre == iVar1)))) &&
           ((pTVar4->nQuality == -1 || (pTVar4->nQuality == (this->m_CommonAttrib).nItemQuality))))
        {
          iVar2 = (this->m_CommonAttrib).nItemQuality;
          if ((iVar2 == 1) || (iVar2 == 4)) {
            if (pTVar4->bDetailRang == '\0') {
              if ((pTVar4->nDetailType == -1) ||
                 (pTVar4->nDetailType == (this->m_CommonAttrib).nRecordIndex + 1))
              goto LAB_0806f700;
            }
            else if ((pTVar4->bDetailRang == '\x01') &&
                    (iVar2 = (this->m_CommonAttrib).nRecordIndex + 1, pTVar4->nDetailType <= iVar2))
            {
LAB_0806f783:
              if (iVar2 <= pTVar4->nDetailType2) {
LAB_0806f700:
                (this->m_forbitProp).bForbitMove = (pTVar4->forbitProp).bForbitMove;
                (this->m_forbitProp).bForbitThrowAway = (pTVar4->forbitProp).bForbitThrowAway;
                (this->m_forbitProp).bForbitTrade = (pTVar4->forbitProp).bForbitTrade;
                (this->m_forbitProp).bForbitSell = (pTVar4->forbitProp).bForbitSell;
                (this->m_forbitProp).bIsValuable = (pTVar4->forbitProp).bIsValuable;
                (this->m_forbitProp).bForbitDrop = (pTVar4->forbitProp).bForbitDrop;
                return 1;
              }
            }
          }
          else if (pTVar4->bParticulRang == '\0') {
            if ((pTVar4->nParticulType == -1) ||
               (pTVar4->nParticulType == (this->m_CommonAttrib).nParticularType)) goto LAB_0806f764;
          }
          else if ((pTVar4->bParticulRang == '\x01') &&
                  ((iVar2 = (this->m_CommonAttrib).nParticularType, pTVar4->nParticulType <= iVar2
                   && (iVar2 <= pTVar4->nParticulType2)))) {
LAB_0806f764:
            if (pTVar4->bDetailRang == '\0') {
              if ((pTVar4->nDetailType == -1) ||
                 (pTVar4->nDetailType == (this->m_CommonAttrib).nDetailType)) goto LAB_0806f700;
            }
            else if ((pTVar4->bDetailRang == '\x01') &&
                    (iVar2 = (this->m_CommonAttrib).nDetailType, pTVar4->nDetailType <= iVar2))
            goto LAB_0806f783;
          }
        }
        iVar3 = iVar3 + 1;
      } while( true );
    }
  }
  return 1;
}

// ============================================================================
// KItem::RemoveHiddenMagicAttribFromNPC
// Address : 0x0806f8d0  |  Size: 128 bytes
// Symbol  : _ZN5KItem30RemoveHiddenMagicAttribFromNPCEP4KNpci
// ============================================================================
/* DWARF original prototype: void RemoveHiddenMagicAttribFromNPC(KItem * this, KNpc * pNpc, int
   nMagicActive) */

void __thiscall KItem::RemoveHiddenMagicAttribFromNPC(KItem *this,KNpc *pNpc,int nMagicActive)

{
  KMagicAttrib local_14;
  
                    /* Unresolved local var: KMagicAttrib * pAttrib@[???] */
  if ((0 < nMagicActive) && (this->m_aryRequireAttrib[nMagicActive * 2 + 5].nAttribType != -1)) {
                    /* Unresolved local var: KMagicAttrib RemoveAttrib@[???] */
    local_14.nAttribType = this->m_aryRequireAttrib[nMagicActive * 2 + 5].nAttribType;
    local_14.nValue[0] = -this->m_aryRequireAttrib[nMagicActive * 2 + 5].nValue[0];
    local_14.nValue[1] = -this->m_aryRequireAttrib[nMagicActive * 2 + 5].nValue[1];
    local_14.nValue[2] = -this->m_aryRequireAttrib[nMagicActive * 2 + 5].nValue[2];
    KNpc::ModifyAttrib(pNpc,pNpc->m_Index,&local_14,1);
  }
  return;
}

// ============================================================================
// KItem::Remove
// Address : 0x0806fb80  |  Size: 127 bytes
// Symbol  : _ZN5KItem6RemoveEv
// ============================================================================
/* DWARF original prototype: void Remove(KItem * this) */

void __thiscall KItem::Remove(KItem *this)

{
  int iVar1;
  
  iVar1 = this->m_nBelong;
  if (iVar1 != 0) {
    KSG_LogFile::printf_t
              (&::::g_SysAlarmLogFile,::::L_ITEM_0,::::Player[iVar1].m_AccountName,
               ::::Player[iVar1].m_PlayerName,(this->m_CommonAttrib).szItemName,
               (this->m_CommonAttrib).nItemGenre,(this->m_CommonAttrib).nDetailType,
               (this->m_CommonAttrib).nParticularType,(this->m_CommonAttrib).nLevel,
               (this->m_CommonAttrib).nSeries);
  }
  Clear(this);
  return;
}

// ============================================================================
// KItem::GetGmCommand
// Address : 0x08070000  |  Size: 461 bytes
// Symbol  : _ZN5KItem12GetGmCommandEPcj
// ============================================================================
/* DWARF original prototype: LPCSTR GetGmCommand(KItem * this, LPSTR pszCmd, size_t nLen) */

LPCSTR __thiscall KItem::GetGmCommand(KItem *this,LPSTR pszCmd,size_t nLen)

{
  int param7;
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int nDetailType@[???]
                       Unresolved local var: int nQuality@[???]
                       Unresolved local var: int nRet@[???] */
  iVar2 = (this->m_CommonAttrib).nItemQuality;
  param7 = (this->m_CommonAttrib).nDetailType;
  if ((iVar2 == 1) || (iVar2 == 4)) {
    param7 = (this->m_CommonAttrib).nRecordIndex;
    *pszCmd = '\0';
    iVar1 = (this->m_CommonAttrib).nItemQuality;
  }
  else {
    *pszCmd = '\0';
    iVar1 = (this->m_CommonAttrib).nItemQuality;
  }
  if (iVar1 == 4) {
    iVar2 = snprintf(pszCmd,nLen - 1,
                     "AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%u,%u,%u)",
                     (this->m_GeneratorParam).nVersion,(this->m_GeneratorParam).uRandomSeed,iVar2,
                     (this->m_CommonAttrib).nItemGenre,param7,(this->m_CommonAttrib).nParticularType
                     ,(this->m_CommonAttrib).nLevel,(this->m_CommonAttrib).nSeries,
                     (this->m_GeneratorParam).nLuck,(this->m_GeneratorParam).nGeneratorLevel[0],
                     (this->m_GeneratorParam).nGeneratorLevel[1],
                     (this->m_GeneratorParam).nGeneratorLevel[2],
                     (this->m_GeneratorParam).nGeneratorLevel[3],
                     (this->m_GeneratorParam).nGeneratorLevel[4],
                     (this->m_GeneratorParam).nGeneratorLevel[5],(uint)this->m_arybtExParam[0],
                     (uint)this->m_wPlatinaMagicIdx[0],(uint)this->m_wPlatinaMagicIdx[1]);
  }
  else {
    iVar2 = snprintf(pszCmd,nLen - 1,"AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%u)",
                     (this->m_GeneratorParam).nVersion,(this->m_GeneratorParam).uRandomSeed,iVar2,
                     (this->m_CommonAttrib).nItemGenre,param7,(this->m_CommonAttrib).nParticularType
                     ,(this->m_CommonAttrib).nLevel,(this->m_CommonAttrib).nSeries,
                     (this->m_GeneratorParam).nLuck,(this->m_GeneratorParam).nGeneratorLevel[0],
                     (this->m_GeneratorParam).nGeneratorLevel[1],
                     (this->m_GeneratorParam).nGeneratorLevel[2],
                     (this->m_GeneratorParam).nGeneratorLevel[3],
                     (this->m_GeneratorParam).nGeneratorLevel[4],
                     (this->m_GeneratorParam).nGeneratorLevel[5],(uint)this->m_arybtExParam[0]);
  }
  if ((iVar2 < 1) || ((int)nLen <= iVar2)) {
    pszCmd[nLen - 1] = '\0';
    return pszCmd;
  }
  pszCmd[iVar2] = '\0';
  return pszCmd;
}

// ============================================================================
// KItem::GetDurRepairPrice
// Address : 0x080701d0  |  Size: 93 bytes
// Symbol  : _ZN5KItem17GetDurRepairPriceEv
// ============================================================================
/* DWARF original prototype: int GetDurRepairPrice(KItem * this) */

int __thiscall KItem::GetDurRepairPrice(KItem *this)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int curDur@[???]
                       Unresolved local var: int nMaxDur@[???]
                       Unresolved local var: int nRet@[DW_OP_reg0(EAX)] */
  iVar2 = this->m_nCurrentDur;
  iVar1 = this->m_nMaxDurability + -1;
  this->m_nCurrentDur = iVar1;
  if (0xffff < iVar1) {
    iVar1 = 0xffff;
  }
  this->m_nCurrentDur = iVar1;
  iVar1 = GetRepairPrice(this);
  if (0xffff < iVar2) {
    iVar2 = 0xffff;
  }
  this->m_nCurrentDur = iVar2;
  return iVar1;
}

// ============================================================================
// KItem::IsSameForStackWith
// Address : 0x08070230  |  Size: 329 bytes
// Symbol  : _ZN5KItem18IsSameForStackWithEPS_
// ============================================================================
/* DWARF original prototype: BOOL IsSameForStackWith(KItem * this, KItem * pItemStackWith) */

BOOL __thiscall KItem::IsSameForStackWith(KItem *this,KItem *pItemStackWith)

{
  BOOL BVar1;
  
  if ((((((((this->m_CommonAttrib).bStack == 0) || ((pItemStackWith->m_CommonAttrib).bStack == 0))
         || ((this->m_CommonAttrib).nItemGenre != (pItemStackWith->m_CommonAttrib).nItemGenre)) ||
        (((this->m_CommonAttrib).nDetailType != (pItemStackWith->m_CommonAttrib).nDetailType ||
         ((this->m_CommonAttrib).nParticularType != (pItemStackWith->m_CommonAttrib).nParticularType
         )))) || ((this->m_nBindState != pItemStackWith->m_nBindState ||
                  ((this->m_dwExpiredTime != pItemStackWith->m_dwExpiredTime ||
                   (this->m_dwLeftUsageTime != pItemStackWith->m_dwLeftUsageTime)))))) ||
      (((this->m_bStackCmpLevel != 0 &&
        ((this->m_CommonAttrib).nLevel != (pItemStackWith->m_CommonAttrib).nLevel)) ||
       ((((this->m_bStackCmpSeries != 0 &&
          ((this->m_CommonAttrib).nSeries != (pItemStackWith->m_CommonAttrib).nSeries)) ||
         ((this->m_bStackCmpLuck != 0 &&
          ((this->m_GeneratorParam).nLuck != (pItemStackWith->m_GeneratorParam).nLuck)))) ||
        ((this->m_arybStackCmpMagicLvl[0] != 0 &&
         ((pItemStackWith->m_GeneratorParam).nGeneratorLevel[0] !=
          (this->m_GeneratorParam).nGeneratorLevel[0])))))))) ||
     (((this->m_arybStackCmpMagicLvl[1] != 0 &&
       ((pItemStackWith->m_GeneratorParam).nGeneratorLevel[1] !=
        (this->m_GeneratorParam).nGeneratorLevel[1])) ||
      ((((this->m_arybStackCmpMagicLvl[2] != 0 &&
         ((pItemStackWith->m_GeneratorParam).nGeneratorLevel[2] !=
          (this->m_GeneratorParam).nGeneratorLevel[2])) ||
        ((this->m_arybStackCmpMagicLvl[3] != 0 &&
         ((pItemStackWith->m_GeneratorParam).nGeneratorLevel[3] !=
          (this->m_GeneratorParam).nGeneratorLevel[3])))) ||
       ((this->m_arybStackCmpMagicLvl[4] != 0 &&
        ((pItemStackWith->m_GeneratorParam).nGeneratorLevel[4] !=
         (this->m_GeneratorParam).nGeneratorLevel[4])))))))) {
    BVar1 = 0;
  }
  else {
    BVar1 = 1;
    if (this->m_arybStackCmpMagicLvl[5] != 0) {
      return (uint)((pItemStackWith->m_GeneratorParam).nGeneratorLevel[5] ==
                   (this->m_GeneratorParam).nGeneratorLevel[5]);
    }
  }
  return BVar1;
}

// ============================================================================
// KItem::Abrade
// Address : 0x08070380  |  Size: 113 bytes
// Symbol  : _ZN5KItem6AbradeEi
// ============================================================================
/* DWARF original prototype: int Abrade(KItem * this, int nRandRange) */

int __thiscall KItem::Abrade(KItem *this,int nRandRange)

{
  int iVar1;
  UINT UVar2;
  
  iVar1 = -1;
  if (nRandRange != 0) {
    iVar1 = this->m_nCurrentDur;
    if (iVar1 == -1) {
      if (((this->m_CommonAttrib).nItemQuality != 4) || (this->m_arybtExParam[0] < 6)) {
        return -1;
      }
    }
    else if (0 < iVar1) {
      UVar2 = g_Random(nRandRange);
      if (UVar2 == 0) {
        this->m_nCurrentDur = this->m_nCurrentDur + -1;
        return this->m_nCurrentDur;
      }
      iVar1 = this->m_nCurrentDur;
    }
  }
  return iVar1;
}

// ============================================================================
// KItem::GetPlatinaMagicAttributes
// Address : 0x08070400  |  Size: 509 bytes
// Symbol  : _ZN5KItem25GetPlatinaMagicAttributesEP16KActiveMagicAttri
// ============================================================================
/* DWARF original prototype: int GetPlatinaMagicAttributes(KItem * this, KActiveMagicAttr * pAttrs,
   int nMaxCount) */

int __thiscall KItem::GetPlatinaMagicAttributes(KItem *this,KActiveMagicAttr *pAttrs,int nMaxCount)

{
  int iVar1;
  KMagicAttrib *pKVar2;
  KBASICPROP_EQUIP_PLATINA *pKVar3;
  KPLATINA_MAGICRATE_VAL *pKVar4;
  KSkill *pKVar5;
  int *piVar6;
  int iVar7;
  int nSkillNo;
  int iVar8;
  int local_30;
  uint local_2c;
  int local_28;
  int aiStack_1c [3];
  
                    /* Unresolved local var: KLibOfBPT * pBPT@[???]
                       Unresolved local var: KBASICPROP_EQUIP_PLATINA * pProp@[???]
                       Unresolved local var: int nPlatinaLevel@[???]
                       Unresolved local var: int[2] arySkillID@[???]
                       Unresolved local var: int nCount@[???] */
  if (((this->m_CommonAttrib).nItemQuality == 4) &&
     (pKVar3 = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                         ((this->m_CommonAttrib).nRecordIndex,
                          ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.
                          m_BPTPlatinaEquip.super_KBasicPropertyTable.m_nNumOfEntries,
                          ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.
                          m_BPTPlatinaEquip.super_KBasicPropertyTable.m_pBuf),
     pKVar3 != (KBASICPROP_EQUIP_PLATINA *)0x0)) {
    local_2c = 1;
    if (this->m_arybtExParam[0] != 0) {
      local_2c = (uint)this->m_arybtExParam[0];
    }
    iVar8 = 0;
    nSkillNo = 1;
    local_30 = 0;
    aiStack_1c[1] = pKVar3->nSkillID1;
    aiStack_1c[2] = pKVar3->nSkillID2;
    do {
                    /* Unresolved local var: int nSkillID@[???]
                       Unresolved local var: KSkill * pSkill@[???]
                       Unresolved local var: BOOL bActive@[???]
                       Unresolved local var: int nDescCount@[???]
                       Unresolved local var: KMagicAttrib * pAttr@[???] */
      iVar1 = aiStack_1c[nSkillNo];
      if (0 < iVar1) {
        if (this->m_wPlatinaMagicIdx[nSkillNo + -1] == 0) {
                    /* Unresolved local var: int nRecordIndex@[???]
                       Unresolved local var: KPLATINA_MAGICRATE_VAL * pMagic@[???] */
          pKVar4 = KSkillManager::FindPlatinaMagicRate
                             (&::::g_SkillManager,(this->m_CommonAttrib).nRecordIndex,5,nSkillNo);
          if (pKVar4 == (KPLATINA_MAGICRATE_VAL *)0x0) {
            pKVar5 = KSkillManager::GetPlatinaSkill
                               (&::::g_SkillManager,iVar1,local_2c,
                                this->m_wPlatinaMagicIdx[nSkillNo + -1]);
            local_28 = 0;
          }
          else {
            pKVar5 = KSkillManager::GetPlatinaSkill
                               (&::::g_SkillManager,iVar1,6,pKVar4->wMagicIdx[0]);
            local_28 = 0;
          }
        }
        else {
          pKVar5 = KSkillManager::GetPlatinaSkill
                             (&::::g_SkillManager,iVar1,local_2c,
                              this->m_wPlatinaMagicIdx[nSkillNo + -1]);
          local_28 = 1;
        }
                    /* Unresolved local var: int j@[???] */
        if (((pKVar5 != (KSkill *)0x0) && (iVar1 = pKVar5->m_nStateAttribsNum, 0 < iVar1)) &&
           (iVar8 < nMaxCount)) {
          iVar7 = 0;
          piVar6 = (int *)((int)(pAttrs->super_KMagicAttrib).nValue + local_30 + -4);
          do {
            iVar8 = iVar8 + 1;
            iVar7 = iVar7 + 1;
            local_30 = local_30 + 0x14;
            *piVar6 = pKVar5->m_StateAttribs[0].nAttribType;
            piVar6[1] = pKVar5->m_StateAttribs[0].nValue[0];
            piVar6[2] = pKVar5->m_StateAttribs[0].nValue[1];
            pKVar2 = pKVar5->m_StateAttribs;
            pKVar5 = (KSkill *)((pKVar5->super_SSkillTableData).m_szName + 0xc);
            piVar6[3] = pKVar2->nValue[2];
            piVar6[4] = local_28;
            piVar6 = piVar6 + 5;
            if (iVar1 <= iVar7) break;
          } while (iVar8 < nMaxCount);
        }
      }
      nSkillNo = nSkillNo + 1;
    } while (nSkillNo != 3);
  }
  else {
                    /* Unresolved local var: int i@[???] */
    iVar8 = 0;
  }
  return iVar8;
}

// ============================================================================
// KItem::GetPtMagicAttrExValue
// Address : 0x08070600  |  Size: 262 bytes
// Symbol  : _ZN5KItem21GetPtMagicAttrExValueERx
// ============================================================================
/* DWARF original prototype: BOOL GetPtMagicAttrExValue(KItem * this, INT64 * nValue) */

BOOL __thiscall KItem::GetPtMagicAttrExValue(KItem *this,INT64 *nValue)

{
  int iVar1;
  KActiveMagicAttr local_48;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  
                    /* Unresolved local var: KActiveMagicAttr[2] pAttrs@[???]
                       Unresolved local var: int nCount@[???]
                       Unresolved local var: MAGICATTR[2] pParam@[???]
                       Unresolved local var: IRoleValEvaluator * g_pItemExchangeValue@[???]
                       Unresolved local var: int nIndex@[???] */
  if ((this->m_CommonAttrib).nItemQuality != 4) {
    return 0;
  }
  local_48.super_KMagicAttrib.nAttribType = 0;
  local_48.super_KMagicAttrib.nValue[2] = 0;
  local_48.super_KMagicAttrib.nValue[1] = 0;
  local_48.super_KMagicAttrib.nValue[0] = 0;
  local_34 = 0;
  local_28 = 0;
  local_2c = 0;
  local_30 = 0;
  GetPlatinaMagicAttributes(this,&local_48,2);
                    /* Unresolved local var: int i@[???] */
  if (local_48.bActive == 0) {
    local_20 = -1;
    local_1c = -1;
    local_18 = -1;
  }
  else {
    local_20 = local_48.super_KMagicAttrib.nAttribType;
    local_1c = local_48.super_KMagicAttrib.nValue[2];
    local_18 = local_48.super_KMagicAttrib.nValue[0];
  }
  if (local_24 == 0) {
    local_14 = 0xffffffff;
    local_10 = 0xffffffff;
    local_c = 0xffffffff;
  }
  else {
    local_14 = local_34;
    local_10 = local_28;
    local_c = local_30;
  }
  iVar1 = (*::::g_pItemExchangeValue->_vptr_IRoleValEvaluator[6])
                    (::::g_pItemExchangeValue,(this->m_CommonAttrib).nRecordIndex + 1,
                     (uint)this->m_arybtExParam[0],&local_20,nValue);
  return iVar1;
}

// ============================================================================
// KItem::SetAttribute_MA
// Address : 0x08070710  |  Size: 225 bytes
// Symbol  : _ZN5KItem15SetAttribute_MAEPK5KMACPP12KMagicAttribiPiP16KMAGICATTR_SCALE
// ============================================================================
void KItem::SetAttribute_MA
               (anon_struct_dwarf_1d4540 *pMA,KMagicAttrib *pAttrs,int nCount,int *pnCurDurability,
               KMAGICATTR_SCALE *pScales)

{
  int iVar1;
  int iVar2;
  UINT UVar3;
  int iVar4;
  KMAGICATTR_SCALE *pKVar5;
  int i;
  int local_20;
  KMAGICATTR_SCALE *local_1c;
  anon_struct_dwarf_1d4540 *local_18;
  KMagicAttrib *local_14;
  
  if (0 < nCount) {
    i = 0;
    local_1c = pScales;
    local_18 = pMA;
    local_14 = pAttrs;
    do {
                    /* Unresolved local var: anon_struct.dwarf_1d4540 * pSrc@[???]
                       Unresolved local var: KMagicAttrib * pDst@[???] */
      local_20 = 1;
      local_14->nAttribType = local_18->nPropKind;
      pKVar5 = local_1c;
      do {
                    /* Unresolved local var: int j@[???]
                       Unresolved local var: int nMin@[???]
                       Unresolved local var: int nMax@[???] */
        iVar1 = local_18->aryRange[local_20 + -1].nMax;
        iVar2 = local_18->aryRange[local_20 + -1].nMin;
        iVar4 = iVar1 - iVar2;
        UVar3 = g_Random(iVar4 + 1);
        local_14->nValue[local_20 + -1] = UVar3 + iVar2;
        if (pScales != (KMAGICATTR_SCALE *)0x0) {
                    /* Unresolved local var: KMAGICATTR_SCALE * pScale@[???] */
          if (iVar2 < iVar1) {
            pKVar5->nNumerator = (UVar3 + iVar2) - iVar2;
            pKVar5->nDenominator = iVar4;
          }
          else {
            pKVar5->nNumerator = 0;
            pKVar5->nDenominator = 1;
          }
        }
        local_20 = local_20 + 1;
        pKVar5 = pKVar5 + 1;
      } while (local_20 != 4);
      if ((local_14->nAttribType == 0x2b) && (pnCurDurability != (int *)0x0)) {
        *pnCurDurability = -1;
      }
      i = i + 1;
      local_1c = local_1c + 3;
      local_18 = local_18 + 1;
      local_14 = local_14 + 1;
    } while (i != nCount);
  }
  return;
}

// ============================================================================
// KItem::SetAttrib_MA
// Address : 0x08070800  |  Size: 68 bytes
// Symbol  : _ZN5KItem12SetAttrib_MAEPK5KMACPP16KMAGICATTR_SCALE
// ============================================================================
/* DWARF original prototype: BOOL SetAttrib_MA(KItem * this, anon_struct.dwarf_1d4540 * pMA,
   KMAGICATTR_SCALE * pScales) */

BOOL __thiscall
KItem::SetAttrib_MA(KItem *this,anon_struct_dwarf_1d4540 *pMA,KMAGICATTR_SCALE *pScales)

{
                    /* Unresolved local var: int nCount@[???] */
  if (pMA != (anon_struct_dwarf_1d4540 *)0x0) {
    SetAttribute_MA(pMA,this->m_aryMagicAttrib,6,&this->m_nCurrentDur,pScales);
  }
  return (uint)(pMA != (anon_struct_dwarf_1d4540 *)0x0);
}

// ============================================================================
// KItem::SetAttribute_Base
// Address : 0x08070850  |  Size: 209 bytes
// Symbol  : _ZN5KItem17SetAttribute_BaseEPK11KEQCP_BASICP12KMagicAttribiPiS5_Pm
// ============================================================================
void KItem::SetAttribute_Base
               (anon_struct_dwarf_1d44ee *pBasic,KMagicAttrib *pAttrs,int nCount,
               int *pnCurDurability,int *pnMaxDurability,DWORD *pdwLeftTime)

{
  int iVar1;
  int iVar2;
  UINT UVar3;
  DWORD DVar4;
  int *piVar5;
  int i;
  
  if (0 < nCount) {
    i = 0;
    piVar5 = pAttrs->nValue + 2;
    do {
      ((KMagicAttrib *)(piVar5 + -3))->nAttribType = pBasic->nType;
      iVar1 = (pBasic->sRange).nMin;
      UVar3 = g_Random(((pBasic->sRange).nMax + 1) - iVar1);
      iVar2 = ((KMagicAttrib *)(piVar5 + -3))->nAttribType;
      piVar5[-1] = 0;
      *piVar5 = 0;
      DVar4 = UVar3 + iVar1;
      piVar5[-2] = DVar4;
      if (iVar2 == 0x2c) {
        *pdwLeftTime = DVar4;
      }
      else {
                    /* Unresolved local var: KMagicAttrib * pDst@[???]
                       Unresolved local var: anon_struct.dwarf_1d44ee * pSrc@[???] */
        if (iVar2 == 0xbb) {
          piVar5[-2] = piVar5[-2] & 0xff;
          piVar5[-1] = (int)DVar4 >> 8;
        }
        else if ((iVar2 == 0x1f) && (pnCurDurability != (int *)0x0)) {
          *pnCurDurability = DVar4;
        }
      }
      i = i + 1;
      pBasic = pBasic + 1;
      piVar5 = piVar5 + 4;
    } while (i != nCount);
  }
  if (pnCurDurability != (int *)0x0) {
    if (*pnCurDurability == 0) {
      *pnCurDurability = -1;
    }
    if (pnMaxDurability != (int *)0x0) {
      *pnMaxDurability = *pnCurDurability;
    }
  }
  return;
}

// ============================================================================
// KItem::SetAttrib_Base
// Address : 0x08070930  |  Size: 84 bytes
// Symbol  : _ZN5KItem14SetAttrib_BaseEPK11KEQCP_BASIC
// ============================================================================
/* DWARF original prototype: BOOL SetAttrib_Base(KItem * this, anon_struct.dwarf_1d44ee * pBasic) */

BOOL __thiscall KItem::SetAttrib_Base(KItem *this,anon_struct_dwarf_1d44ee *pBasic)

{
                    /* Unresolved local var: int nCount@[???] */
  this->m_nCurrentDur = -1;
  SetAttribute_Base(pBasic,this->m_aryBaseAttrib,7,&this->m_nCurrentDur,&this->m_nMaxDurability,
                    &this->m_dwLeftUsageTime);
  return 1;
}

// ============================================================================
// KItem::SetAttrib_CBR
// Address : 0x08070990  |  Size: 87 bytes
// Symbol  : _ZN5KItem13SetAttrib_CBREPK20KBASICPROP_EQUIPMENT
// ============================================================================
/* DWARF original prototype: BOOL SetAttrib_CBR(KItem * this, KBASICPROP_EQUIPMENT * pData) */

BOOL __thiscall KItem::SetAttrib_CBR(KItem *this,KBASICPROP_EQUIPMENT *pData)

{
  if (pData != (KBASICPROP_EQUIPMENT *)0x0) {
    SetAttribute_Common(&pData->super_KBASICPROP_BASEDATA,(anon_struct_dwarf_1d5b9f *)this);
    SetAttrib_Base(this,(anon_struct_dwarf_1d44ee *)pData->m_aryPropBasic);
    SetAttrib_Req(this,(anon_struct_dwarf_1d4517 *)pData->m_aryPropReq);
  }
  return (uint)(pData != (KBASICPROP_EQUIPMENT *)0x0);
}

// ============================================================================
// KItem::MakeMagicAttrib
// Address : 0x080709f0  |  Size: 216 bytes
// Symbol  : _ZN5KItem15MakeMagicAttribEiR12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MakeMagicAttrib(KItem * this, int nMagicIndex, KMagicAttrib *
   Attrib) */

void __thiscall KItem::MakeMagicAttrib(KItem *this,int nMagicIndex,KMagicAttrib *Attrib)

{
  int iVar1;
  int iVar2;
  KItemGenerator *pKVar3;
  anon_struct_dwarf_1d4798 *paVar4;
  UINT nSeed;
  UINT UVar5;
  int iVar6;
  
                    /* Unresolved local var: KLibOfBPT * pBPTLib@[???]
                       Unresolved local var: anon_struct.dwarf_1d4798 * pMagic@[???]
                       Unresolved local var: UINT nOldSeed@[???] */
  pKVar3 = ::::g_pItemGen + ::::g_SubWorldSet.m_nGameVersion;
  if ((nMagicIndex < 1) || (pKVar3 == (KItemGenerator *)0x0)) {
    return;
  }
  paVar4 = _BPT_GetRecord<KMAGICATTRIB_TABFILE>
                     (nMagicIndex + -1,
                      (pKVar3->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                      super_KBasicPropertyTable.m_nNumOfEntries,
                      (pKVar3->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                      super_KBasicPropertyTable.m_pBuf);
  nSeed = g_GetRandomSeed();
  g_RandomSeed((this->m_GeneratorParam).uRandomSeed);
  iVar1 = (paVar4->m_MagicAttrib).nPropKind;
  if (iVar1 != -1) {
    iVar6 = 1;
    Attrib->nAttribType = iVar1;
    do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nMin@[???]
                       Unresolved local var: int nMax@[???] */
      iVar1 = (paVar4->m_MagicAttrib).aryRange[iVar6 + -1].nMin;
      iVar2 = (paVar4->m_MagicAttrib).aryRange[iVar6 + -1].nMax;
      if (iVar2 < iVar1) {
        UVar5 = 0x2711 - iVar1;
      }
      else {
        UVar5 = (iVar2 + 1) - iVar1;
      }
      UVar5 = g_Random(UVar5);
      Attrib->nValue[iVar6 + -1] = UVar5 + iVar1;
      iVar6 = iVar6 + 1;
    } while (iVar6 != 4);
  }
  g_RandomSeed(nSeed);
  return;
}

// ============================================================================
// KItem::SetExtSuiteAttrib
// Address : 0x08070ad0  |  Size: 302 bytes
// Symbol  : _ZN5KItem17SetExtSuiteAttribEv
// ============================================================================
/* DWARF original prototype: void SetExtSuiteAttrib(KItem * this) */

void __thiscall KItem::SetExtSuiteAttrib(KItem *this)

{
  int *piVar1;
  int iVar2;
  KBASICPROP_EQUIP_PLATINA *pKVar3;
  KBASICPROP_EQUIPMENT_GOLD *pKVar4;
  int iVar5;
  int iVar6;
  
                    /* Unresolved local var: KLibOfBPT * pBPTLib@[???]
                       Unresolved local var: int nQuality@[???] */
  iVar5 = (this->m_CommonAttrib).nItemQuality;
  if (iVar5 == 1) {
                    /* Unresolved local var: KBASICPROP_EQUIPMENT_GOLD * pEquip@[???] */
    iVar5 = 0;
    iVar6 = 0x1c0;
    pKVar4 = _BPT_GetRecord<KBASICPROP_EQUIPMENT_GOLD>
                       ((this->m_CommonAttrib).nRecordIndex,
                        ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.m_BPTGoldEq.
                        super_KBasicPropertyTable.m_nNumOfEntries,
                        ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.m_BPTGoldEq.
                        super_KBasicPropertyTable.m_pBuf);
    this->m_nExtSuiteID = (pKVar4->super_KBASICPROP_EQUIP_EXT_SUITE).m_nExtSuiteID;
    this->m_nExtSuiteNo = (pKVar4->super_KBASICPROP_EQUIP_EXT_SUITE).m_nExtSuiteNo;
    do {
                    /* Unresolved local var: int i@[???] */
      iVar2 = iVar6 + -0x2c;
      iVar6 = iVar6 + 0x10;
      piVar1 = (pKVar4->super_KBASICPROP_EQUIP_EXT_SUITE).m_anExtMagicIndex + iVar5;
      iVar5 = iVar5 + 1;
      MakeMagicAttrib(this,*piVar1,(KMagicAttrib *)((this->m_CommonAttrib).szItemName + iVar2));
    } while (iVar5 != 2);
  }
  else if (iVar5 == 4) {
                    /* Unresolved local var: KBASICPROP_EQUIP_PLATINA * pEquip@[???] */
    iVar5 = 0;
    iVar6 = 0x1c0;
    pKVar3 = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                       ((this->m_CommonAttrib).nRecordIndex,
                        ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.m_BPTPlatinaEquip.
                        super_KBasicPropertyTable.m_nNumOfEntries,
                        ::::g_pItemGen[::::g_SubWorldSet.m_nGameVersion].m_BPTLib.m_BPTPlatinaEquip.
                        super_KBasicPropertyTable.m_pBuf);
    this->m_nExtSuiteID = (pKVar3->super_KBASICPROP_EQUIP_EXT_SUITE).m_nExtSuiteID;
    this->m_nExtSuiteNo = (pKVar3->super_KBASICPROP_EQUIP_EXT_SUITE).m_nExtSuiteNo;
    do {
                    /* Unresolved local var: int i@[???] */
      iVar2 = iVar6 + -0x2c;
      iVar6 = iVar6 + 0x10;
      piVar1 = (pKVar3->super_KBASICPROP_EQUIP_EXT_SUITE).m_anExtMagicIndex + iVar5;
      iVar5 = iVar5 + 1;
      MakeMagicAttrib(this,*piVar1,(KMagicAttrib *)((this->m_CommonAttrib).szItemName + iVar2));
    } while (iVar5 != 2);
  }
  return;
}
