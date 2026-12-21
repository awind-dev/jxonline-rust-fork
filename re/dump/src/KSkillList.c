/*
 * KSkillList
 * Quan ly danh sach ky nang nhan vat (toan bo 34 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_1777c3a0e3266c468f967ff6a3ec7b22766735d16c16704553b424faeceee985)
 * Functions: 34/34 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080fc430  (  52 bytes)  KSkillList::FindSame  [ok]
// 0x080fc470  (  94 bytes)  KSkillList::SetSkillMaxLevel  [ok]
// 0x080fc4d0  (  40 bytes)  KSkillList::FindFree  [ok]
// 0x080fc500  (  71 bytes)  KSkillList::SetNpcSkill  [ok]
// 0x080fc550  (  37 bytes)  KSkillList::GetCount  [ok]
// 0x080fc580  (  43 bytes)  KSkillList::GetAllSkillCurInc  [ok]
// 0x080fc5b0  (  69 bytes)  KSkillList::GetLevel  [ok]
// 0x080fc600  (  20 bytes)  KSkillList::CheckCD  [ok]
// 0x080fc620  (  86 bytes)  KSkillList::CheckCDBySkillId  [ok]
// 0x080fc680  ( 133 bytes)  KSkillList::CanCast  [ok]
// 0x080fc710  (  55 bytes)  KSkillList::IsForbitUse  [ok]
// 0x080fc750  (  43 bytes)  KSkillList::ForbitUseAllSkill  [ok]
// 0x080fc780  (  80 bytes)  KSkillList::SetNextCastTime  [ok]
// 0x080fc7d0  (  64 bytes)  KSkillList::GetNextCastTime  [ok]
// 0x080fc810  (  64 bytes)  KSkillList::GetLastCastDelay  [ok]
// 0x080fc850  ( 149 bytes)  KSkillList::GetNextSkill  [ok]
// 0x080fc8f0  (  88 bytes)  KSkillList::UpdateDBSkillList  [ok]
// 0x080fc950  ( 167 bytes)  KSkillList::GetSkillCountInfact  [ok]
// 0x080fca00  (  40 bytes)  KSkillList::~KSkillList  [ok]
// 0x080fca30  ( 155 bytes)  KSkillList::KSkillList  [ok]
// 0x080fcad0  ( 127 bytes)  KSkillList::GetCurrentLevel  [ok]
// 0x080fcb50  (  40 bytes)  KSkillList::~KSkillList  [ok]
// 0x080fcb80  ( 155 bytes)  KSkillList::KSkillList  [ok]
// 0x080fcc20  ( 154 bytes)  KSkillList::GetUsedSkillPoint  [ok]
// 0x080fccc0  ( 607 bytes)  KSkillList::UpdateAdditionData  [ok]
// 0x080fcf20  ( 604 bytes)  KSkillList::IncreaseLevel  [ok]
// 0x080fd180  ( 126 bytes)  KSkillList::Remove  [ok]
// 0x080fd200  ( 562 bytes)  KSkillList::Add  [ok]
// 0x080fd440  (1273 bytes)  KSkillList::IncreaseCurrentLevel  [ok]
// 0x080fd940  ( 377 bytes)  KSkillList::AddTemporary  [ok]
// 0x080fdac0  ( 251 bytes)  KSkillList::ActivePassivitySkill_OnLevelUp_TransLife  [ok]
// 0x080fdbc0  ( 178 bytes)  KSkillList::ClearSkillLevel  [ok]
// 0x080fdc80  ( 211 bytes)  KSkillList::GetIndexSkillExpPercent  [ok]
// 0x080fdd60  (1503 bytes)  KSkillList::AddSkillExp  [ok]

// ============================================================================
// KSkillList::FindSame
// Address : 0x080fc430  |  Size: 52 bytes
// Symbol  : _ZN10KSkillList8FindSameEi
// ============================================================================
/* DWARF original prototype: int FindSame(KSkillList * this, int nSkillID) */

int __thiscall KSkillList::FindSame(KSkillList *this,int nSkillID)

{
  int iVar1;
  
  ::::g_CallCount = ::::g_CallCount + 1;
  if (nSkillID != 0) {
    iVar1 = 1;
    do {
                    /* Unresolved local var: int i@[???] */
      if (this->m_Skills[1].SkillId == nSkillID) {
        return iVar1;
      }
      iVar1 = iVar1 + 1;
      this = (KSkillList *)&this->m_Skills[0].CastReqLevel;
    } while (iVar1 != 0x50);
  }
  return 0;
}

// ============================================================================
// KSkillList::SetSkillMaxLevel
// Address : 0x080fc470  |  Size: 94 bytes
// Symbol  : _ZN10KSkillList16SetSkillMaxLevelEii
// ============================================================================
/* DWARF original prototype: int SetSkillMaxLevel(KSkillList * this, int nSkillID, int nLevel) */

int __thiscall KSkillList::SetSkillMaxLevel(KSkillList *this,int nSkillID,int nLevel)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[???] */
  if ((nSkillID < 1) || (nLevel < 0)) {
    return 0;
  }
  iVar1 = FindSame(this,nSkillID);
  if ((iVar1 != 0) && (this->m_Skills[iVar1].SkillMaxLevel < nLevel)) {
    this->m_Skills[iVar1].SkillMaxLevel = nLevel;
  }
  return iVar1;
}

// ============================================================================
// KSkillList::FindFree
// Address : 0x080fc4d0  |  Size: 40 bytes
// Symbol  : _ZN10KSkillList8FindFreeEv
// ============================================================================
/* DWARF original prototype: int FindFree(KSkillList * this) */

int __thiscall KSkillList::FindFree(KSkillList *this)

{
  int iVar1;
  
  iVar1 = 1;
  do {
    if (this->m_Skills[1].SkillId == 0) {
      return iVar1;
    }
                    /* Unresolved local var: int i@[???] */
    iVar1 = iVar1 + 1;
    this = (KSkillList *)&this->m_Skills[0].CastReqLevel;
  } while (iVar1 != 0x50);
  return 0;
}

// ============================================================================
// KSkillList::SetNpcSkill
// Address : 0x080fc500  |  Size: 71 bytes
// Symbol  : _ZN10KSkillList11SetNpcSkillEiii
// ============================================================================
/* DWARF original prototype: void SetNpcSkill(KSkillList * this, int nSkillNo, int nSkillId, int
   nSkillLevel) */

void __thiscall KSkillList::SetNpcSkill(KSkillList *this,int nSkillNo,int nSkillId,int nSkillLevel)

{
  if ((((0 < nSkillNo) && (0 < nSkillLevel)) && (0 < nSkillId)) && (nSkillNo < 0x50)) {
    this->m_Skills[nSkillNo].SkillId = nSkillId;
    this->m_Skills[nSkillNo].CurrentSkillLevel = nSkillLevel;
    this->m_Skills[nSkillNo].SkillLevel = nSkillLevel;
    this->m_Skills[nSkillNo].SkillMaxLevel = nSkillLevel;
    this->m_Skills[nSkillNo].MaxTimes = 0;
    this->m_Skills[nSkillNo].RemainTimes = 0;
  }
  return;
}

// ============================================================================
// KSkillList::GetCount
// Address : 0x080fc550  |  Size: 37 bytes
// Symbol  : _ZNK10KSkillList8GetCountEv
// ============================================================================
/* DWARF original prototype: int GetCount(KSkillList * this) */

int __thiscall KSkillList::GetCount(KSkillList *this)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int nCount@[DW_OP_reg0(EAX)] */
  iVar1 = 0;
  iVar2 = 0;
  do {
                    /* Unresolved local var: int i@[???] */
    iVar1 = (iVar1 + 1) - (uint)(*(int *)((int)&this->m_Skills[1].SkillId + iVar2) == 0);
    iVar2 = iVar2 + 0x30;
  } while (iVar2 != 0xed0);
  return iVar1;
}

// ============================================================================
// KSkillList::GetAllSkillCurInc
// Address : 0x080fc580  |  Size: 43 bytes
// Symbol  : _ZN10KSkillList17GetAllSkillCurIncEv
// ============================================================================
/* DWARF original prototype: int GetAllSkillCurInc(KSkillList * this) */

int __thiscall KSkillList::GetAllSkillCurInc(KSkillList *this)

{
  KNode *pKVar1;
  
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: KSkillLevelIncNode * pNode@[???] */
  pKVar1 = (this->m_SkillIncreaseList).m_pHead;
  while( true ) {
    if (pKVar1 == (KNode *)0x0) {
      return 0;
    }
    if (pKVar1[1]._vptr_KNode == (_func_int_varargs **)0x0) break;
    pKVar1 = pKVar1->m_pNext;
  }
  return (int)pKVar1[1].m_pNext;
}

// ============================================================================
// KSkillList::GetLevel
// Address : 0x080fc5b0  |  Size: 69 bytes
// Symbol  : _ZN10KSkillList8GetLevelEi
// ============================================================================
/* DWARF original prototype: int GetLevel(KSkillList * this, int nSkillID) */

int __thiscall KSkillList::GetLevel(KSkillList *this,int nSkillID)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[???] */
  if (nSkillID != 0) {
    iVar1 = FindSame(this,nSkillID);
    if ((iVar1 != 0) && (iVar1 = this->m_Skills[iVar1].SkillLevel, iVar1 < 0x40)) {
      return iVar1;
    }
  }
  return 0;
}

// ============================================================================
// KSkillList::CheckCD
// Address : 0x080fc600  |  Size: 20 bytes
// Symbol  : _ZN10KSkillList7CheckCDEP11tagNpcSkillm
// ============================================================================
/* DWARF original prototype: BOOL CheckCD(KSkillList * this, NPCSKILL * pNpcSkill, DWORD dwTime) */

BOOL __thiscall KSkillList::CheckCD(KSkillList *this,NPCSKILL *pNpcSkill,DWORD dwTime)

{
  return (uint)(dwTime < pNpcSkill->NextCastTime);
}

// ============================================================================
// KSkillList::CheckCDBySkillId
// Address : 0x080fc620  |  Size: 86 bytes
// Symbol  : _ZN10KSkillList16CheckCDBySkillIdEim
// ============================================================================
/* DWARF original prototype: BOOL CheckCDBySkillId(KSkillList * this, int nSkillID, DWORD dwTime) */

BOOL __thiscall KSkillList::CheckCDBySkillId(KSkillList *this,int nSkillID,DWORD dwTime)

{
  int iVar1;
  BOOL BVar2;
  
                    /* Unresolved local var: int i@[???] */
  if (nSkillID != 0) {
    iVar1 = FindSame(this,nSkillID);
    if (iVar1 != 0) {
      BVar2 = CheckCD(this,this->m_Skills + iVar1,dwTime);
      return BVar2;
    }
  }
  return 0;
}

// ============================================================================
// KSkillList::CanCast
// Address : 0x080fc680  |  Size: 133 bytes
// Symbol  : _ZN10KSkillList7CanCastEimi
// ============================================================================
/* DWARF original prototype: BOOL CanCast(KSkillList * this, int nSkillID, DWORD dwTime, int
   nLauncherLevel) */

BOOL __thiscall KSkillList::CanCast(KSkillList *this,int nSkillID,DWORD dwTime,int nLauncherLevel)

{
  int iVar1;
  BOOL BVar2;
  
                    /* Unresolved local var: int i@[???] */
  if ((((nSkillID == 0) || (iVar1 = FindSame(this,nSkillID), iVar1 == 0)) ||
      (this->m_Skills[iVar1].CurrentSkillLevel < 1)) ||
     ((this->m_Skills[iVar1].bForbitUse != 0 ||
      (BVar2 = CheckCD(this,this->m_Skills + iVar1,dwTime), BVar2 == 1)))) {
    return 0;
  }
  if (nLauncherLevel < 1) {
    return 1;
  }
  return (uint)(this->m_Skills[iVar1].CastReqLevel <= nLauncherLevel);
}

// ============================================================================
// KSkillList::IsForbitUse
// Address : 0x080fc710  |  Size: 55 bytes
// Symbol  : _ZN10KSkillList11IsForbitUseEi
// ============================================================================
/* DWARF original prototype: BOOL IsForbitUse(KSkillList * this, int nSkillID) */

BOOL __thiscall KSkillList::IsForbitUse(KSkillList *this,int nSkillID)

{
  int iVar1;
  uint uVar2;
  
                    /* Unresolved local var: int i@[???] */
  iVar1 = FindSame(this,nSkillID);
  uVar2 = 0;
  if (0 < iVar1) {
    uVar2 = (uint)(this->m_Skills[iVar1].bForbitUse == 1);
  }
  return uVar2;
}

// ============================================================================
// KSkillList::ForbitUseAllSkill
// Address : 0x080fc750  |  Size: 43 bytes
// Symbol  : _ZN10KSkillList17ForbitUseAllSkillEi
// ============================================================================
/* DWARF original prototype: BOOL ForbitUseAllSkill(KSkillList * this, BOOL bIsForbit) */

BOOL __thiscall KSkillList::ForbitUseAllSkill(KSkillList *this,BOOL bIsForbit)

{
  int iVar1;
  
  iVar1 = 0;
  this->m_bForbitUseSkill = bIsForbit;
  do {
                    /* Unresolved local var: int i@[???] */
    if (*(int *)((int)&this->m_Skills[1].SkillId + iVar1) != 0) {
      *(BOOL *)((int)&this->m_Skills[1].bForbitUse + iVar1) = bIsForbit;
    }
    iVar1 = iVar1 + 0x30;
  } while (iVar1 != 0xed0);
  return 1;
}

// ============================================================================
// KSkillList::SetNextCastTime
// Address : 0x080fc780  |  Size: 80 bytes
// Symbol  : _ZN10KSkillList15SetNextCastTimeEimm
// ============================================================================
/* DWARF original prototype: void SetNextCastTime(KSkillList * this, int nSkillID, DWORD dwNowTime,
   DWORD dwDelayTime) */

void __thiscall
KSkillList::SetNextCastTime(KSkillList *this,int nSkillID,DWORD dwNowTime,DWORD dwDelayTime)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[???] */
  if (nSkillID != 0) {
    iVar1 = FindSame(this,nSkillID);
    if (iVar1 != 0) {
      this->m_Skills[iVar1].NextCastTime = dwDelayTime + dwNowTime;
      this->m_Skills[iVar1].LastCastDelay = dwDelayTime;
      return;
    }
  }
  return;
}

// ============================================================================
// KSkillList::GetNextCastTime
// Address : 0x080fc7d0  |  Size: 64 bytes
// Symbol  : _ZN10KSkillList15GetNextCastTimeEi
// ============================================================================
/* DWARF original prototype: DWORD GetNextCastTime(KSkillList * this, int nSkillID) */

DWORD __thiscall KSkillList::GetNextCastTime(KSkillList *this,int nSkillID)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[???] */
  if (nSkillID != 0) {
    iVar1 = FindSame(this,nSkillID);
    if (iVar1 != 0) {
      return this->m_Skills[iVar1].NextCastTime;
    }
  }
  return 0;
}

// ============================================================================
// KSkillList::GetLastCastDelay
// Address : 0x080fc810  |  Size: 64 bytes
// Symbol  : _ZN10KSkillList16GetLastCastDelayEi
// ============================================================================
/* DWARF original prototype: DWORD GetLastCastDelay(KSkillList * this, int nSkillID) */

DWORD __thiscall KSkillList::GetLastCastDelay(KSkillList *this,int nSkillID)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[???] */
  if (nSkillID != 0) {
    iVar1 = FindSame(this,nSkillID);
    if (iVar1 != 0) {
      return this->m_Skills[iVar1].LastCastDelay;
    }
  }
  return 0;
}

// ============================================================================
// KSkillList::GetNextSkill
// Address : 0x080fc850  |  Size: 149 bytes
// Symbol  : _ZN10KSkillList12GetNextSkillERiP11tagNpcSkill
// ============================================================================
/* DWARF original prototype: BOOL GetNextSkill(KSkillList * this, int * nIndex, NPCSKILL * pInfo) */

BOOL __thiscall KSkillList::GetNextSkill(KSkillList *this,int *nIndex,NPCSKILL *pInfo)

{
  int *piVar1;
  uint uVar2;
  
  uVar2 = *nIndex;
                    /* Unresolved local var: int i@[DW_OP_reg2(EDX)] */
  if ((uVar2 < 0x50) && ((int)uVar2 < 0x50)) {
    piVar1 = &this->m_Skills[uVar2 - 1].CastReqLevel;
    do {
                    /* Unresolved local var: NPCSKILL * pSkill@[DW_OP_reg1(ECX)] */
      if ((0 < piVar1[2]) && (piVar1[9] == 0)) {
        pInfo->SkillId = piVar1[2];
        pInfo->SkillLevel = piVar1[3];
        pInfo->MaxTimes = piVar1[4];
        pInfo->RemainTimes = piVar1[5];
        pInfo->NextCastTime = piVar1[6];
        pInfo->LastCastDelay = piVar1[7];
        pInfo->CurrentSkillLevel = piVar1[8];
        pInfo->bTempAdd = piVar1[9];
        pInfo->SkillExp = piVar1[10];
        pInfo->SkillMaxLevel = piVar1[0xb];
        pInfo->CastReqLevel = piVar1[0xc];
        pInfo->bForbitUse = piVar1[0xd];
        *nIndex = uVar2 + 1;
        return 1;
      }
      uVar2 = uVar2 + 1;
      piVar1 = piVar1 + 0xc;
    } while (uVar2 != 0x50);
  }
  return 0;
}

// ============================================================================
// KSkillList::UpdateDBSkillList
// Address : 0x080fc8f0  |  Size: 88 bytes
// Symbol  : _ZN10KSkillList17UpdateDBSkillListEPh
// ============================================================================
/* DWARF original prototype: int UpdateDBSkillList(KSkillList * this, BYTE * pSkillBuffer) */

int __thiscall KSkillList::UpdateDBSkillList(KSkillList *this,BYTE *pSkillBuffer)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int nCount@[???]
                       Unresolved local var: TDBSkillData * pSkillData@[DW_OP_reg1(ECX)] */
  iVar3 = -1;
  if (pSkillBuffer != (BYTE *)0x0) {
    iVar2 = 0;
    iVar3 = 0;
    do {
                    /* Unresolved local var: int i@[???] */
      iVar1 = *(int *)((int)&this->m_Skills[0].SkillId + iVar2);
      if ((0 < iVar1) && (*(int *)((int)&this->m_Skills[0].bTempAdd + iVar2) != 1)) {
        *(short *)pSkillBuffer = (short)iVar1;
        iVar3 = iVar3 + 1;
        *(short *)(pSkillBuffer + 2) =
             (short)*(undefined4 *)((int)&this->m_Skills[0].SkillLevel + iVar2);
        *(undefined4 *)(pSkillBuffer + 4) =
             *(undefined4 *)((int)&this->m_Skills[0].SkillExp + iVar2);
        pSkillBuffer = pSkillBuffer + 8;
      }
      iVar2 = iVar2 + 0x30;
    } while (iVar2 != 0xf00);
  }
  return iVar3;
}

// ============================================================================
// KSkillList::GetSkillCountInfact
// Address : 0x080fc950  |  Size: 167 bytes
// Symbol  : _ZN10KSkillList19GetSkillCountInfactEi
// ============================================================================
/* DWARF original prototype: int GetSkillCountInfact(KSkillList * this, BOOL bIncludeAll) */

int __thiscall KSkillList::GetSkillCountInfact(KSkillList *this,BOOL bIncludeAll)

{
  ulong ulSkillID;
  int iVar1;
  KSkill *pKVar2;
  int iVar3;
  int iVar4;
  
                    /* Unresolved local var: int nTotalSkillCount@[???] */
  iVar4 = 0;
  iVar3 = 0;
  do {
    ulSkillID = *(ulong *)((int)&this->m_Skills[0].SkillId + iVar3);
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if ((((0 < (int)ulSkillID) && (ulSkillID - 1 < 1999)) &&
        ((pKVar2 = ::::g_SkillManager.m_pOrdinSkill[ulSkillID - 1][0], pKVar2 != (KSkill *)0x0 ||
         (pKVar2 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,1),
         pKVar2 != (KSkill *)0x0)))) &&
       ((bIncludeAll != 0 ||
        (((iVar1 = (*(pKVar2->super_ISkill)._vptr_ISkill[0x14])(pKVar2), iVar1 == 0 &&
          (iVar1 = (*(pKVar2->super_ISkill)._vptr_ISkill[9])(pKVar2), iVar1 == 0)) &&
         (*(int *)((int)&this->m_Skills[0].SkillLevel + iVar3) != 0)))))) {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: ISkill * pSkill@[???] */
      iVar4 = iVar4 + 1;
    }
    iVar3 = iVar3 + 0x30;
  } while (iVar3 != 0xf00);
  return iVar4;
}

// ============================================================================
// KSkillList::~KSkillList
// Address : 0x080fca00  |  Size: 40 bytes
// Symbol  : _ZN10KSkillListD2Ev
// ============================================================================
/* DWARF original prototype: void ~KSkillList(KSkillList * this, int __in_chrg) */

void __thiscall KSkillList::~KSkillList(KSkillList *this,int __in_chrg)

{
                    /* try { // try from 080fca19 to 080fca1d has its CatchHandler @ 080fca20 */
  std::
  _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
  ::_M_erase(&(this->m_mpSkillAdditionInfo)._M_t,
             (_Rb_tree_node<std::pair<const_int,_TSkillAdditionInfo>_> *)
             (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_parent);
  return;
}

// ============================================================================
// KSkillList::KSkillList
// Address : 0x080fca30  |  Size: 155 bytes
// Symbol  : _ZN10KSkillListC2Ev
// ============================================================================
/* DWARF original prototype: void KSkillList(KSkillList * this) */

void __thiscall KSkillList::KSkillList(KSkillList *this)

{
  _Rb_tree_node_base *p_Var1;
  
  (this->m_SkillIncreaseList).m_pTail = (KNode *)0x0;
  p_Var1 = &(this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header;
  (this->m_SkillIncreaseList).m_nCount = 0;
  (this->m_SkillIncreaseList).m_pHead = (KNode *)0x0;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_node_count = 0;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_right = p_Var1;
  memset(this->m_Skills,0,0xf00);
  this->m_ulCanUseSkillWhenForbitSkill[0] = 0;
  this->m_ulCanUseSkillWhenForbitSkill[1] = 0;
  this->m_ulCanUseSkillWhenForbitSkill[2] = 0;
  this->m_nNpcIndex = 0;
  this->m_bForbitUseSkill = 0;
  return;
}

// ============================================================================
// KSkillList::GetCurrentLevel
// Address : 0x080fcad0  |  Size: 127 bytes
// Symbol  : _ZN10KSkillList15GetCurrentLevelEii
// ============================================================================
/* DWARF original prototype: int GetCurrentLevel(KSkillList * this, int nSkillID, BOOL
   bWithIncreaseLevel) */

int __thiscall KSkillList::GetCurrentLevel(KSkillList *this,int nSkillID,BOOL bWithIncreaseLevel)

{
  int iVar1;
  int iVar2;
  KNode *pKVar3;
  
                    /* Unresolved local var: int nSkillIdx@[???] */
  if (((nSkillID == 0) || (iVar1 = FindSame(this,nSkillID), iVar1 == 0)) ||
     (iVar1 = this->m_Skills[iVar1].CurrentSkillLevel, 0x3f < iVar1)) {
                    /* Unresolved local var: int nIncreaseLevel@[???] */
    return 0;
  }
                    /* Unresolved local var: KSkillLevelIncNode * pNode@[???] */
  if ((bWithIncreaseLevel == 0) &&
     (pKVar3 = (this->m_SkillIncreaseList).m_pHead, pKVar3 != (KNode *)0x0)) {
    iVar2 = 0;
    do {
      if ((pKVar3[1]._vptr_KNode == (_func_int_varargs **)0x0) ||
         ((_func_int_varargs **)nSkillID == pKVar3[1]._vptr_KNode)) {
        iVar2 = (int)&(pKVar3[1].m_pNext)->_vptr_KNode + iVar2;
      }
      pKVar3 = pKVar3->m_pNext;
    } while (pKVar3 != (KNode *)0x0);
  }
  else {
    iVar2 = 0;
  }
  return iVar1 - iVar2;
}

// ============================================================================
// KSkillList::~KSkillList
// Address : 0x080fcb50  |  Size: 40 bytes
// Symbol  : _ZN10KSkillListD1Ev
// ============================================================================
/* DWARF original prototype: void ~KSkillList(KSkillList * this, int __in_chrg) */

void __thiscall KSkillList::~KSkillList(KSkillList *this,int __in_chrg)

{
                    /* try { // try from 080fcb69 to 080fcb6d has its CatchHandler @ 080fcb70 */
  std::
  _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
  ::_M_erase(&(this->m_mpSkillAdditionInfo)._M_t,
             (_Rb_tree_node<std::pair<const_int,_TSkillAdditionInfo>_> *)
             (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_parent);
  return;
}

// ============================================================================
// KSkillList::KSkillList
// Address : 0x080fcb80  |  Size: 155 bytes
// Symbol  : _ZN10KSkillListC1Ev
// ============================================================================
/* DWARF original prototype: void KSkillList(KSkillList * this) */

void __thiscall KSkillList::KSkillList(KSkillList *this)

{
  _Rb_tree_node_base *p_Var1;
  
  (this->m_SkillIncreaseList).m_pTail = (KNode *)0x0;
  p_Var1 = &(this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header;
  (this->m_SkillIncreaseList).m_nCount = 0;
  (this->m_SkillIncreaseList).m_pHead = (KNode *)0x0;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_node_count = 0;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header._M_right = p_Var1;
  memset(this->m_Skills,0,0xf00);
  this->m_ulCanUseSkillWhenForbitSkill[0] = 0;
  this->m_ulCanUseSkillWhenForbitSkill[1] = 0;
  this->m_ulCanUseSkillWhenForbitSkill[2] = 0;
  this->m_nNpcIndex = 0;
  this->m_bForbitUseSkill = 0;
  return;
}

// ============================================================================
// KSkillList::GetUsedSkillPoint
// Address : 0x080fcc20  |  Size: 154 bytes
// Symbol  : _ZN10KSkillList17GetUsedSkillPointEv
// ============================================================================
/* DWARF original prototype: int GetUsedSkillPoint(KSkillList * this) */

int __thiscall KSkillList::GetUsedSkillPoint(KSkillList *this)

{
  ulong ulSkillID;
  int iVar1;
  KSkill *pKVar2;
  int iVar3;
  int nTotalSkillPoint;
  
  iVar3 = 0;
  nTotalSkillPoint = 0;
  do {
    ulSkillID = *(ulong *)((int)&this->m_Skills[0].SkillId + iVar3);
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if ((((0 < (int)ulSkillID) && (ulSkillID - 1 < 1999)) &&
        ((pKVar2 = ::::g_SkillManager.m_pOrdinSkill[ulSkillID - 1][0], pKVar2 != (KSkill *)0x0 ||
         (pKVar2 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,1),
         pKVar2 != (KSkill *)0x0)))) &&
       ((iVar1 = (*(pKVar2->super_ISkill)._vptr_ISkill[0x14])(pKVar2), iVar1 == 0 &&
        (iVar1 = (*(pKVar2->super_ISkill)._vptr_ISkill[9])(pKVar2), iVar1 == 0)))) {
      nTotalSkillPoint = nTotalSkillPoint + *(int *)((int)&this->m_Skills[0].SkillLevel + iVar3);
    }
    iVar3 = iVar3 + 0x30;
  } while (iVar3 != 0xf00);
  return nTotalSkillPoint;
}

// ============================================================================
// KSkillList::UpdateAdditionData
// Address : 0x080fccc0  |  Size: 607 bytes
// Symbol  : _ZN10KSkillList18UpdateAdditionDataEiii
// ============================================================================
/* DWARF original prototype: void UpdateAdditionData(KSkillList * this, int nIdx, int nOldLevel, int
   nNewLevel) */

void __thiscall
KSkillList::UpdateAdditionData(KSkillList *this,int nIdx,int nOldLevel,int nNewLevel)

{
  ulong uVar1;
  map<int,TSkillAdditionInfo,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
  *this_00;
  _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> _Var2;
  KSkill *pKVar3;
  int iVar4;
  KSkill *pKVar5;
  KSkill *local_44;
  _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> local_40;
  _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> local_3c;
  _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> local_38;
  _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> local_34 [4];
  pair<const_int,TSkillAdditionInfo> local_24;
  pair<const_int,TSkillAdditionInfo> local_1c;
  int local_14;
  
                    /* Unresolved local var: KSkill * pOldSkill@[???]
                       Unresolved local var: KSkill * pNewSkill@[???] */
  uVar1 = this->m_Skills[nIdx].SkillId;
  if ((((uVar1 - 1 < 2000) && (::::g_SkillManager.m_SkillInfo[uVar1 - 1].m_nTabFileRowId != 0)) &&
      ((uint)::::g_SkillManager.m_SkillInfo[uVar1 - 1].m_nSkillStyle < 0xf)) &&
     ((1 << ((byte)::::g_SkillManager.m_SkillInfo[uVar1 - 1].m_nSkillStyle & 0x1f) & 0x400fU) != 0))
  {
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if (((uVar1 - 1 < 1999) && (0 < nOldLevel)) && (nOldLevel < 0x40)) {
      local_44 = ::::g_SkillManager.m_pOrdinSkill[uVar1 - 2][nOldLevel + 0x3f];
      if (local_44 == (KSkill *)0x0) {
        local_44 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar1,nOldLevel);
      }
    }
    else {
      local_44 = (KSkill *)0x0;
    }
    uVar1 = this->m_Skills[nIdx].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if (((uVar1 - 1 < 1999) && (0 < nNewLevel)) && (nNewLevel < 0x40)) {
      pKVar5 = *(KSkill **)
                (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                (uVar1 * 0x40 + nNewLevel) * 4 + 0xc);
      if (pKVar5 == (KSkill *)0x0) {
        pKVar5 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar1,nNewLevel);
      }
    }
    else {
      pKVar5 = (KSkill *)0x0;
    }
    iVar4 = 0;
    this_00 = &this->m_mpSkillAdditionInfo;
    pKVar3 = pKVar5;
    do {
                    /* Unresolved local var: int i@[???] */
                    /* Unresolved local var: int nAddDmgSkillId@[???] */
      if ((local_44 != (KSkill *)0x0) &&
         (local_14 = *(int *)((int)&(local_44->m_cAdditionData).m_cData[0].nSkillId + iVar4),
         0 < local_14)) {
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> __i@[???] */
        std::
        _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
        ::lower_bound(local_34,&this_00->_M_t,&local_14);
        if ((&(this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header == local_34[0]._M_node) ||
           (_Var2._M_node = local_34[0]._M_node, local_14 < (int)local_34[0]._M_node[1]._M_color)) {
          local_24.second.nAdditionValue = 0;
          local_24.first = local_14;
          std::
          _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
          ::insert_unique(&local_38,&this_00->_M_t,local_34[0],&local_24);
          _Var2._M_node = local_38._M_node;
        }
        _Var2._M_node[1]._M_parent =
             (_Rb_tree_node_base *)
             ((int)_Var2._M_node[1]._M_parent -
             *(int *)((int)&(local_44->m_cAdditionData).m_cData[0].nPercent + iVar4));
      }
                    /* Unresolved local var: int nAddDmgSkillId@[???] */
      if ((pKVar5 != (KSkill *)0x0) &&
         (local_14 = (pKVar3->m_cAdditionData).m_cData[0].nSkillId, 0 < local_14)) {
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> __i@[???] */
        std::
        _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
        ::lower_bound(&local_3c,&this_00->_M_t,&local_14);
        if ((&(this->m_mpSkillAdditionInfo)._M_t._M_impl._M_header == local_3c._M_node) ||
           (_Var2._M_node = local_3c._M_node, local_14 < (int)local_3c._M_node[1]._M_color)) {
          local_1c.second.nAdditionValue = 0;
          local_1c.first = local_14;
          std::
          _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
          ::insert_unique(&local_40,&this_00->_M_t,local_3c,&local_1c);
          _Var2._M_node = local_40._M_node;
        }
        _Var2._M_node[1]._M_parent =
             (_Rb_tree_node_base *)
             ((int)&(_Var2._M_node[1]._M_parent)->_M_color +
             (pKVar3->m_cAdditionData).m_cData[0].nPercent);
      }
      iVar4 = iVar4 + 0xc;
      pKVar3 = (KSkill *)((pKVar3->super_SSkillTableData).m_szName + 8);
    } while (iVar4 != 0x48);
  }
  return;
}

// ============================================================================
// KSkillList::IncreaseLevel
// Address : 0x080fcf20  |  Size: 604 bytes
// Symbol  : _ZN10KSkillList13IncreaseLevelEii
// ============================================================================
/* DWARF original prototype: BOOL IncreaseLevel(KSkillList * this, int nIdx, int nLvl) */

BOOL __thiscall KSkillList::IncreaseLevel(KSkillList *this,int nIdx,int nLvl)

{
  int *piVar1;
  ulong ulSkillID;
  int iVar2;
  uint uVar3;
  int iVar4;
  KSkill *this_00;
  ulong uVar5;
  int nOldLevel;
  
                    /* Unresolved local var: KSkill * pOrdinSkill@[???] */
  if (0x4e < nIdx - 1U) {
    return 0;
  }
  if (nLvl == 0) {
    return 1;
  }
  iVar2 = this->m_Skills[nIdx].SkillLevel;
  iVar4 = this->m_Skills[nIdx].CurrentSkillLevel;
  if ((iVar2 == 0) && (0 < nLvl)) {
    iVar2 = GetAllSkillCurInc(this);
    this->m_Skills[nIdx].CurrentSkillLevel = iVar2 + iVar4;
  }
  else if (nLvl + iVar2 == 0) {
    iVar2 = GetAllSkillCurInc(this);
    this->m_Skills[nIdx].CurrentSkillLevel = iVar4 - iVar2;
  }
  uVar5 = nLvl + this->m_Skills[nIdx].CurrentSkillLevel;
  piVar1 = &this->m_Skills[nIdx].SkillLevel;
  *piVar1 = *piVar1 + nLvl;
  this->m_Skills[nIdx].CurrentSkillLevel = uVar5;
  this->m_Skills[nIdx].SkillExp = 0;
  if (uVar5 == 0) {
    uVar5 = this->m_Skills[nIdx].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if (0x7ce < uVar5 - 1) {
      return 0;
    }
    this_00 = ::::g_SkillManager.m_pOrdinSkill[uVar5 - 1][0];
    if (this_00 != (KSkill *)0x0) goto LAB_080fcfc3;
    this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar5,1);
  }
  else {
    ulSkillID = this->m_Skills[nIdx].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if (0x7ce < ulSkillID - 1) {
      return 0;
    }
    if ((int)uVar5 < 1) {
      return 0;
    }
    if (0x3f < (int)uVar5) {
      return 0;
    }
    this_00 = *(KSkill **)
               (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
               (ulSkillID * 0x40 + uVar5) * 4 + 0xc);
    if (this_00 != (KSkill *)0x0) goto LAB_080fcfc3;
    this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,uVar5);
  }
  if (this_00 == (KSkill *)0x0) {
    return 0;
  }
LAB_080fcfc3:
  uVar3 = (*(this_00->super_ISkill)._vptr_ISkill[4])(this_00);
  if ((uVar3 < 0xf) && ((1 << ((byte)uVar3 & 0x1f) & 0x400fU) != 0)) {
    UpdateAdditionData(this,nIdx,iVar4,this->m_Skills[nIdx].CurrentSkillLevel);
  }
  iVar2 = (*(this_00->super_ISkill)._vptr_ISkill[4])(this_00);
  if (iVar2 == 3) {
    if (this->m_Skills[nIdx].CurrentSkillLevel < 1) {
      KNpc::RemoveStateSkillEffect(::::Npc + this->m_nNpcIndex,this->m_Skills[nIdx].SkillId,0);
      return 1;
    }
    iVar2 = ::::Npc[this->m_nNpcIndex].m_Level;
    iVar4 = (*(this_00->super_ISkill)._vptr_ISkill[0x17])(this_00);
    if (iVar4 <= iVar2) {
      KSkill::Cast(this_00,this->m_nNpcIndex,-1,this->m_nNpcIndex,0,SKILL_SLT_Npc,1);
      return 1;
    }
  }
  return 1;
}

// ============================================================================
// KSkillList::Remove
// Address : 0x080fd180  |  Size: 126 bytes
// Symbol  : _ZN10KSkillList6RemoveEi
// ============================================================================
/* DWARF original prototype: void Remove(KSkillList * this, int nSkillID) */

void __thiscall KSkillList::Remove(KSkillList *this,int nSkillID)

{
  int iVar1;
  int nIdx;
  
                    /* Unresolved local var: int i@[???] */
  if (nSkillID - 1U < 1999) {
    nIdx = FindSame(this,nSkillID);
    if (nIdx != 0) {
      IncreaseLevel(this,nIdx,-this->m_Skills[nIdx].SkillLevel);
      iVar1 = this->m_Skills[nIdx].CurrentSkillLevel;
      this->m_Skills[nIdx].SkillExp = 0;
      if (0 < iVar1) {
        this->m_Skills[nIdx].bTempAdd = 1;
        return;
      }
      this->m_Skills[nIdx].SkillId = 0;
    }
  }
  return;
}

// ============================================================================
// KSkillList::Add
// Address : 0x080fd200  |  Size: 562 bytes
// Symbol  : _ZN10KSkillList3AddEiimiii
// ============================================================================
/* DWARF original prototype: int Add(KSkillList * this, int nSkillID, int nLevel, ulong ulSkillExp,
   int nMaxTimes, int RemainTimes, int MaxSkillLevel) */

int __thiscall
KSkillList::Add(KSkillList *this,int nSkillID,int nLevel,ulong ulSkillExp,int nMaxTimes,
               int RemainTimes,int MaxSkillLevel)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int local_1c;
  KSkill *local_14;
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int ntmpMaxSkillLevel@[???]
                       Unresolved local var: ISkill * pSkill@[???]
                       Unresolved local var: KPlayer * pPlayer@[???] */
  if ((nSkillID < 1) || (nLevel < 0)) {
    return 0;
  }
  if (MaxSkillLevel < 1) {
    local_1c = 0;
    if (nSkillID - 1U < 2000) {
      local_1c = *(int *)(::::g_UseSilverTimeout.m_szFile + nSkillID * 0x11c + 0x1c);
    }
  }
  else {
    local_1c = MaxSkillLevel;
  }
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if (((nSkillID - 1U < 1999) && (0 < nLevel)) && (nLevel < 0x40)) {
    local_14 = *(KSkill **)
                (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                (nSkillID * 0x40 + nLevel) * 4 + 0xc);
    if (local_14 == (KSkill *)0x0) {
      local_14 = KSkillManager::InstanceSkill(&::::g_SkillManager,nSkillID,nLevel);
    }
  }
  else {
    local_14 = (KSkill *)0x0;
  }
  iVar2 = KNpc::GetPlayerIdx(::::Npc + this->m_nNpcIndex);
  if ((::::Npc[this->m_nNpcIndex].m_Kind == 1) && (::::Player[iVar2].m_byRenascenceCount != '\0')) {
    local_1c = local_1c + ::::Player[iVar2].m_nSkillMaxLevelAddons;
  }
  iVar2 = FindSame(this,nSkillID);
  if (iVar2 == 0) {
    iVar2 = FindFree(this);
    if (iVar2 == 0) {
      return 0;
    }
    piVar1 = &this->m_Skills[iVar2 + -1].CastReqLevel;
    piVar1[3] = 0;
    piVar1[8] = 0;
    piVar1[9] = 0;
    piVar1[2] = nSkillID;
    IncreaseLevel(this,iVar2,nLevel);
    piVar1[4] = 0;
    piVar1[5] = 0;
    piVar1[10] = ulSkillExp;
    piVar1[0xb] = local_1c;
    piVar1[0xd] = this->m_bForbitUseSkill;
  }
  else {
                    /* Unresolved local var: int nInc@[???] */
    piVar1 = &this->m_Skills[iVar2 + -1].CastReqLevel;
    piVar1[4] = 0;
    piVar1[5] = 0;
    piVar1[9] = 0;
    IncreaseLevel(this,iVar2,nLevel - piVar1[3]);
    piVar1[10] = ulSkillExp;
    piVar1[0xb] = local_1c;
  }
  if (local_14 == (KSkill *)0x0) {
    piVar1[0xc] = 0;
    return iVar2;
  }
  iVar3 = (*(local_14->super_ISkill)._vptr_ISkill[0x17])(local_14);
  piVar1[0xc] = iVar3;
  return iVar2;
}

// ============================================================================
// KSkillList::IncreaseCurrentLevel
// Address : 0x080fd440  |  Size: 1273 bytes
// Symbol  : _ZN10KSkillList20IncreaseCurrentLevelEii
// ============================================================================
/* DWARF original prototype: BOOL IncreaseCurrentLevel(KSkillList * this, int nIndex, int nLvl) */

BOOL __thiscall KSkillList::IncreaseCurrentLevel(KSkillList *this,int nIndex,int nLvl)

{
  ulong ulSkillID;
  uint uVar1;
  ulong uVar2;
  int iVar3;
  int iVar4;
  KSkill *pKVar5;
  int iVar6;
  ulong uVar7;
  KSkillList *pKVar8;
  int local_1c;
  
  if (nIndex == 0) {
    local_1c = 1;
    pKVar8 = this;
    do {
      uVar7 = pKVar8->m_Skills[1].CurrentSkillLevel;
      uVar2 = uVar7;
      if ((0 < pKVar8->m_Skills[1].SkillId) && (0 < pKVar8->m_Skills[1].SkillLevel)) {
                    /* Unresolved local var: int nNewLevel@[???] */
        uVar2 = nLvl + uVar7;
        if (0x40 < (int)uVar2) {
          uVar2 = 0x40;
        }
        pKVar8->m_Skills[1].CurrentSkillLevel = uVar2;
      }
      if ((int)uVar2 < 1) {
                    /* Unresolved local var: ISkill * pSkill@[???] */
        uVar2 = pKVar8->m_Skills[1].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
        if ((uVar2 - 1 < 1999) &&
           ((pKVar5 = ::::g_SkillManager.m_pOrdinSkill[uVar2 - 1][0], pKVar5 != (KSkill *)0x0 ||
            (pKVar5 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar2,1),
            pKVar5 != (KSkill *)0x0)))) {
          iVar3 = (*(pKVar5->super_ISkill)._vptr_ISkill[4])(pKVar5);
          if (iVar3 == 3) {
            KNpc::RemoveStateSkillEffect(::::Npc + this->m_nNpcIndex,pKVar8->m_Skills[1].SkillId,0);
          }
          goto LAB_080fd4a4;
        }
      }
      else {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nOldLevel@[???]
                       Unresolved local var: KSkill * pSkill@[???] */
        ulSkillID = pKVar8->m_Skills[1].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
        if (((ulSkillID - 1 < 1999) && ((int)uVar2 < 0x40)) &&
           ((pKVar5 = *(KSkill **)
                       (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                       (ulSkillID * 0x40 + uVar2) * 4 + 0xc), pKVar5 != (KSkill *)0x0 ||
            (pKVar5 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,uVar2),
            pKVar5 != (KSkill *)0x0)))) {
          iVar3 = (*(pKVar5->super_ISkill)._vptr_ISkill[4])(pKVar5);
          if ((iVar3 == 3) &&
             (iVar3 = ::::Npc[this->m_nNpcIndex].m_Level,
             iVar4 = (*(pKVar5->super_ISkill)._vptr_ISkill[0x17])(pKVar5), iVar4 <= iVar3)) {
            KSkill::Cast(pKVar5,this->m_nNpcIndex,-1,this->m_nNpcIndex,0,SKILL_SLT_Npc,1);
          }
LAB_080fd4a4:
          if (pKVar8->m_Skills[1].CurrentSkillLevel != uVar7) {
                    /* Unresolved local var: ISkill * pSkill@[???] */
            uVar2 = pKVar8->m_Skills[1].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
            if (0x7ce < uVar2 - 1) {
              return 0;
            }
            pKVar5 = ::::g_SkillManager.m_pOrdinSkill[uVar2 - 1][0];
            if ((pKVar5 == (KSkill *)0x0) &&
               (pKVar5 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar2,1),
               pKVar5 == (KSkill *)0x0)) {
              return 0;
            }
            uVar1 = (*(pKVar5->super_ISkill)._vptr_ISkill[4])(pKVar5);
            if ((uVar1 < 0xf) && ((1 << ((byte)uVar1 & 0x1f) & 0x400fU) != 0)) {
              UpdateAdditionData(this,local_1c,uVar7,pKVar8->m_Skills[1].CurrentSkillLevel);
            }
          }
        }
      }
      local_1c = local_1c + 1;
      pKVar8 = (KSkillList *)&pKVar8->m_Skills[0].CastReqLevel;
      if (local_1c == 0x50) {
        return 1;
      }
    } while( true );
  }
  if (0x4e < nIndex - 1U) {
    return 1;
  }
                    /* Unresolved local var: int nOldLevel@[???]
                       Unresolved local var: int nNewLevel@[???] */
  iVar3 = this->m_Skills[nIndex].CurrentSkillLevel;
  uVar7 = nLvl + iVar3;
  if ((int)uVar7 < 0x41) {
    this->m_Skills[nIndex].CurrentSkillLevel = uVar7;
    if ((int)uVar7 < 1) goto LAB_080fd68a;
  }
  else {
    this->m_Skills[nIndex].CurrentSkillLevel = 0x40;
    uVar7 = 0x40;
  }
                    /* Unresolved local var: KSkill * pSkill@[???] */
  uVar2 = this->m_Skills[nIndex].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if (0x7ce < uVar2 - 1) {
    return 0;
  }
  if (0x3f < (int)uVar7) {
    return 0;
  }
  pKVar5 = *(KSkill **)
            (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
            (uVar2 * 0x40 + uVar7) * 4 + 0xc);
  if ((pKVar5 == (KSkill *)0x0) &&
     (pKVar5 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar2,uVar7),
     pKVar5 == (KSkill *)0x0)) {
    return 0;
  }
  iVar4 = (*(pKVar5->super_ISkill)._vptr_ISkill[4])(pKVar5);
  if ((iVar4 == 3) &&
     (iVar4 = ::::Npc[this->m_nNpcIndex].m_Level,
     iVar6 = (*(pKVar5->super_ISkill)._vptr_ISkill[0x17])(pKVar5), iVar6 <= iVar4)) {
    KSkill::Cast(pKVar5,this->m_nNpcIndex,-1,this->m_nNpcIndex,0,SKILL_SLT_Npc,1);
  }
LAB_080fd68a:
  if (this->m_Skills[nIndex].CurrentSkillLevel != iVar3) {
                    /* Unresolved local var: KSkill * pSkill@[???] */
    uVar7 = this->m_Skills[nIndex].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if (0x7ce < uVar7 - 1) {
      return 0;
    }
    pKVar5 = ::::g_SkillManager.m_pOrdinSkill[uVar7 - 1][0];
    if ((pKVar5 == (KSkill *)0x0) &&
       (pKVar5 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar7,1), pKVar5 == (KSkill *)0x0)
       ) {
      return 0;
    }
    uVar1 = (*(pKVar5->super_ISkill)._vptr_ISkill[4])(pKVar5);
    if ((uVar1 < 0xf) && ((1 << ((byte)uVar1 & 0x1f) & 0x400fU) != 0)) {
      UpdateAdditionData(this,nIndex,iVar3,this->m_Skills[nIndex].CurrentSkillLevel);
    }
  }
  if (this->m_Skills[nIndex].CurrentSkillLevel < 1) {
    uVar7 = this->m_Skills[nIndex].SkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if (0x7ce < uVar7 - 1) {
      return 0;
    }
    pKVar5 = ::::g_SkillManager.m_pOrdinSkill[uVar7 - 1][0];
    if ((pKVar5 == (KSkill *)0x0) &&
       (pKVar5 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar7,1), pKVar5 == (KSkill *)0x0)
       ) {
      return 0;
    }
    iVar3 = (*(pKVar5->super_ISkill)._vptr_ISkill[4])(pKVar5);
    if (iVar3 == 3) {
      KNpc::RemoveStateSkillEffect(::::Npc + this->m_nNpcIndex,this->m_Skills[nIndex].SkillId,0);
    }
    if (this->m_Skills[nIndex].bTempAdd != 0) {
      this->m_Skills[nIndex].SkillId = 0;
      this->m_Skills[nIndex].CurrentSkillLevel = 0;
      this->m_Skills[nIndex].SkillLevel = 0;
      this->m_Skills[nIndex].MaxTimes = 0;
      this->m_Skills[nIndex].RemainTimes = 0;
      this->m_Skills[nIndex].bTempAdd = 0;
      this->m_Skills[nIndex].SkillExp = 0;
    }
  }
  return 1;
}

// ============================================================================
// KSkillList::AddTemporary
// Address : 0x080fd940  |  Size: 377 bytes
// Symbol  : _ZN10KSkillList12AddTemporaryEii
// ============================================================================
/* DWARF original prototype: BOOL AddTemporary(KSkillList * this, int nChangeSkillId, int nLvl) */

BOOL __thiscall KSkillList::AddTemporary(KSkillList *this,int nChangeSkillId,int nLvl)

{
  KNode *pKVar1;
  _func_int_varargs **nSkillID;
  int local_14;
  
                    /* Unresolved local var: int nSkillId@[???]
                       Unresolved local var: int nIndex@[???]
                       Unresolved local var: KSkillLevelIncNode * pNode@[???] */
  if (nLvl == 0) {
    return 0;
  }
  nSkillID = (_func_int_varargs **)
             ((nChangeSkillId >> 0x1f ^ nChangeSkillId) - (nChangeSkillId >> 0x1f));
  if (nSkillID == (_func_int_varargs **)0x0) {
    local_14 = 0;
  }
  else {
    local_14 = FindSame(this,(int)nSkillID);
    if (local_14 == 0) {
      local_14 = FindFree(this);
      if (local_14 == 0) {
        return 0;
      }
      this->m_Skills[local_14].SkillId = (int)nSkillID;
      this->m_Skills[local_14].SkillLevel = 0;
      this->m_Skills[local_14].CurrentSkillLevel = 0;
      this->m_Skills[local_14].MaxTimes = 0;
      this->m_Skills[local_14].RemainTimes = 0;
      this->m_Skills[local_14].bTempAdd = 1;
      this->m_Skills[local_14].bForbitUse = this->m_bForbitUseSkill;
    }
  }
  pKVar1 = (this->m_SkillIncreaseList).m_pHead;
  while( true ) {
    if (pKVar1 == (KNode *)0x0) {
      pKVar1 = operator_new(0x18);
      pKVar1[1]._vptr_KNode = nSkillID;
      pKVar1[1].m_pNext = (KNode *)nLvl;
      pKVar1->m_pNext = (KNode *)0x0;
      pKVar1->m_pPrev = (KNode *)0x0;
      pKVar1->m_pList = (KList *)0x0;
      pKVar1->_vptr_KNode = (_func_int_varargs **)&PTR__KSkillLevelIncNode_08251b80;
      KList::Insert(&this->m_SkillIncreaseList,(KNode *)0x0,(this->m_SkillIncreaseList).m_pHead,
                    pKVar1);
      IncreaseCurrentLevel(this,local_14,nLvl);
      return 1;
    }
    if (pKVar1[1]._vptr_KNode == nSkillID) break;
    pKVar1 = pKVar1->m_pNext;
  }
  pKVar1[1].m_pNext = (KNode *)((int)&(pKVar1[1].m_pNext)->_vptr_KNode + nLvl);
  IncreaseCurrentLevel(this,local_14,nLvl);
  if (pKVar1[1].m_pNext == (KNode *)0x0) {
    KNode::Remove(pKVar1);
    (*pKVar1->_vptr_KNode[1])(pKVar1);
    return 1;
  }
  return 1;
}

// ============================================================================
// KSkillList::ActivePassivitySkill_OnLevelUp_TransLife
// Address : 0x080fdac0  |  Size: 251 bytes
// Symbol  : _ZN10KSkillList40ActivePassivitySkill_OnLevelUp_TransLifeEv
// ============================================================================
/* DWARF original prototype: BOOL ActivePassivitySkill_OnLevelUp_TransLife(KSkillList * this) */

BOOL __thiscall KSkillList::ActivePassivitySkill_OnLevelUp_TransLife(KSkillList *this)

{
  ulong ulSkillID;
  ulong ulSkillLevel;
  int iVar1;
  int iVar2;
  KSkill *this_00;
  int iVar3;
  BOOL bReturn;
  
  iVar3 = 0;
  bReturn = 0;
  do {
    ulSkillID = *(ulong *)((int)&this->m_Skills[1].SkillId + iVar3);
    if ((0 < (int)ulSkillID) &&
       (ulSkillLevel = *(ulong *)((int)&this->m_Skills[1].CurrentSkillLevel + iVar3),
       0 < (int)ulSkillLevel)) {
                    /* Unresolved local var: KSkill * pSkill@[???] */
      if (((0x7ce < ulSkillID - 1) || (0x3f < (int)ulSkillLevel)) ||
         ((this_00 = *(KSkill **)
                      (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                      (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc), this_00 == (KSkill *)0x0 &&
          (this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
          this_00 == (KSkill *)0x0)))) {
        return 0;
      }
      iVar1 = (*(this_00->super_ISkill)._vptr_ISkill[4])(this_00);
      if ((iVar1 == 3) &&
         (iVar1 = ::::Npc[this->m_nNpcIndex].m_Level,
         iVar2 = (*(this_00->super_ISkill)._vptr_ISkill[0x17])(this_00), iVar1 == iVar2)) {
        KSkill::Cast(this_00,this->m_nNpcIndex,-1,this->m_nNpcIndex,0,SKILL_SLT_Npc,1);
        bReturn = 1;
      }
    }
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KSkill * pSkill@[???] */
    iVar3 = iVar3 + 0x30;
    if (iVar3 == 0xed0) {
      return bReturn;
    }
  } while( true );
}

// ============================================================================
// KSkillList::ClearSkillLevel
// Address : 0x080fdbc0  |  Size: 178 bytes
// Symbol  : _ZN10KSkillList15ClearSkillLevelEv
// ============================================================================
/* DWARF original prototype: int ClearSkillLevel(KSkillList * this) */

int __thiscall KSkillList::ClearSkillLevel(KSkillList *this)

{
  ulong ulSkillID;
  int iVar1;
  KSkill *pKVar2;
  int iVar3;
  int nIdx;
  int nTotalSkillPoint;
  
  nIdx = 0;
  iVar3 = 0;
  nTotalSkillPoint = 0;
  do {
                    /* Unresolved local var: KSkill * pSkill@[???] */
    ulSkillID = *(ulong *)((int)&this->m_Skills[0].SkillId + iVar3);
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if ((((0 < (int)ulSkillID) && (ulSkillID - 1 < 1999)) &&
        ((pKVar2 = ::::g_SkillManager.m_pOrdinSkill[ulSkillID - 1][0], pKVar2 != (KSkill *)0x0 ||
         (pKVar2 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,1),
         pKVar2 != (KSkill *)0x0)))) &&
       ((iVar1 = (*(pKVar2->super_ISkill)._vptr_ISkill[0x14])(pKVar2), iVar1 == 0 &&
        (iVar1 = (*(pKVar2->super_ISkill)._vptr_ISkill[9])(pKVar2), iVar1 == 0)))) {
      iVar1 = *(int *)((int)&this->m_Skills[0].SkillLevel + iVar3);
      nTotalSkillPoint = nTotalSkillPoint + iVar1;
      IncreaseLevel(this,nIdx,-iVar1);
    }
    iVar3 = iVar3 + 0x30;
    nIdx = nIdx + 1;
  } while (nIdx != 0x50);
  return nTotalSkillPoint;
}

// ============================================================================
// KSkillList::GetIndexSkillExpPercent
// Address : 0x080fdc80  |  Size: 211 bytes
// Symbol  : _ZNK10KSkillList23GetIndexSkillExpPercentEi
// ============================================================================
/* DWARF original prototype: WORD GetIndexSkillExpPercent(KSkillList * this, int nSkillIndex) */

WORD __thiscall KSkillList::GetIndexSkillExpPercent(KSkillList *this,int nSkillIndex)

{
  ulong ulSkillID;
  ulong ulSkillLevel;
  uint uVar1;
  WORD WVar2;
  int iVar3;
  KSkill *pKVar4;
  
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if ((nSkillIndex - 1U < 0x4f) && (0 < this->m_Skills[nSkillIndex].SkillExp)) {
    ulSkillID = this->m_Skills[nSkillIndex].SkillId;
    ulSkillLevel = this->m_Skills[nSkillIndex].SkillLevel;
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if ((((ulSkillID - 1 < 1999) && ((0 < (int)ulSkillLevel && ((int)ulSkillLevel < 0x40)))) &&
        ((pKVar4 = *(KSkill **)
                    (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                    (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc), pKVar4 != (KSkill *)0x0 ||
         (pKVar4 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
         pKVar4 != (KSkill *)0x0)))) &&
       (iVar3 = (*(pKVar4->super_ISkill)._vptr_ISkill[9])(pKVar4), iVar3 != 0)) {
      uVar1 = this->m_Skills[nSkillIndex].SkillExp;
      if (uVar1 < pKVar4->m_dwNextLevelExp) {
        WVar2 = __divdi3(uVar1 << 10,((int)uVar1 >> 0x1f) << 10 | uVar1 >> 0x16,
                         pKVar4->m_dwNextLevelExp,0);
        return WVar2;
      }
      return 0x400;
    }
  }
  return 0;
}

// ============================================================================
// KSkillList::AddSkillExp
// Address : 0x080fdd60  |  Size: 1503 bytes
// Symbol  : _ZN10KSkillList11AddSkillExpEP12KMagicAttribi
// ============================================================================
/* DWARF original prototype: int AddSkillExp(KSkillList * this, KMagicAttrib * pAttrib, BOOL
   bPercent) */

int __thiscall KSkillList::AddSkillExp(KSkillList *this,KMagicAttrib *pAttrib,BOOL bPercent)

{
  ulong ulSkillID;
  ulong ulSkillLevel;
  KPartner *pKVar1;
  int iVar2;
  WORD WVar3;
  WORD WVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  DWORD DVar8;
  KPlayer *local_3f4;
  undefined2 local_3f0;
  KSkill *local_3ec;
  int local_3dc;
  PLAYER_SCRIPTACTION_SYNC local_3ca;
  undefined1 local_36;
  undefined2 local_35;
  undefined1 local_33;
  DWORD local_32;
  undefined2 local_2d;
  undefined2 local_2b;
  WORD local_29;
  undefined1 local_27;
  ulong local_26;
  int local_22;
  int local_1e;
  WORD local_1a;
  KFightPartner *local_18;
  PARTNER_SKILL_TYPE local_14;
  
                    /* Unresolved local var: KPlayer * pPlayer@[???]
                       Unresolved local var: int nSkillID@[???]
                       Unresolved local var: int nSkillIdx@[???] */
  iVar5 = this->m_nNpcIndex;
  if (iVar5 < 1) {
    return 0;
  }
  if (::::g_GlobalSetting.m_nMaxNpcCount <= iVar5) {
    return 0;
  }
  if (::::Npc[iVar5].m_Kind == 1) {
    iVar5 = KNpc::GetPlayerIdx(::::Npc + iVar5);
    if (iVar5 == 0) {
      iVar5 = this->m_nNpcIndex;
      goto LAB_080fdda1;
    }
    iVar5 = KNpc::GetPlayerIdx(::::Npc + this->m_nNpcIndex);
    local_3f4 = ::::Player + iVar5;
  }
  else {
LAB_080fdda1:
    if (((::::Npc[iVar5].m_Kind == 2) &&
        (pKVar1 = ::::Npc[iVar5].m_pPartner, pKVar1 != (KPartner *)0x0)) &&
       (pKVar1->m_eType == type_fightnpc)) {
      local_3f4 = pKVar1->m_pPlayer;
    }
    else {
      local_3f4 = (KPlayer *)0x0;
    }
  }
  ulSkillID = pAttrib->nValue[0];
  if (0x7ce < ulSkillID - 1) {
    return 0;
  }
  iVar5 = FindSame(this,ulSkillID);
  if (iVar5 == 0) {
    return 0;
  }
                    /* Unresolved local var: KSkill * pSkill@[???]
                       Unresolved local var: int nLastSkillLevel@[???]
                       Unresolved local var: WORD wLastPercent@[???]
                       Unresolved local var: int nNextSkillExp@[???]
                       Unresolved local var: int nAddSkillExp@[???] */
  ulSkillLevel = this->m_Skills[iVar5].SkillLevel;
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if ((int)ulSkillLevel < 1) {
    return 0;
  }
  if (0x3f < (int)ulSkillLevel) {
    return 0;
  }
  local_3ec = ::::g_SkillManager.m_pOrdinSkill[ulSkillID - 2][ulSkillLevel + 0x3f];
  if ((local_3ec == (KSkill *)0x0) &&
     (local_3ec = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
     local_3ec == (KSkill *)0x0)) {
    return 0;
  }
  iVar6 = (*(local_3ec->super_ISkill)._vptr_ISkill[9])(local_3ec);
  if (iVar6 == 0) {
    return 0;
  }
  iVar6 = this->m_Skills[iVar5].SkillLevel;
  WVar3 = GetIndexSkillExpPercent(this,iVar5);
  DVar8 = local_3ec->m_dwNextLevelExp;
  if (bPercent == 0) {
    local_3dc = pAttrib->nValue[1];
  }
  else {
    local_3dc = __divdi3((longlong)(int)DVar8 * (longlong)pAttrib->nValue[1],10000,0);
  }
  if ((uint)this->m_Skills[iVar5].SkillLevel <
      ::::g_SkillManager.m_SkillInfo[ulSkillID - 1].m_dwMaxLevel) {
                    /* Unresolved local var: int nNewExp@[???] */
    iVar7 = local_3dc + this->m_Skills[iVar5].SkillExp;
    if (iVar7 < 0) {
      if (local_3dc < 0) {
        iVar7 = 0;
        goto LAB_080fdeb6;
      }
      this->m_Skills[iVar5].SkillExp = 0x7fffffff;
    }
    else {
LAB_080fdeb6:
      this->m_Skills[iVar5].SkillExp = iVar7;
      if (iVar7 < (int)DVar8) goto LAB_080fdf0f;
    }
    this->m_Skills[iVar5].SkillExp = DVar8;
    if ((pAttrib->nValue[2] & 1) == 0) {
      IncreaseLevel(this,iVar5,1);
    }
    if (local_3f4 == (KPlayer *)0x0) {
      return 0;
    }
    if (::::Npc[this->m_nNpcIndex].m_Kind == 1) {
      iVar7 = this->m_Skills[iVar5].SkillLevel;
      DVar8 = (*(local_3ec->super_ISkill)._vptr_ISkill[0x15])(local_3ec);
      KPlayer::ExecuteScript(local_3f4,DVar8,"OnLevelUp",iVar7 + 1,0);
      goto LAB_080fdf1d;
    }
    if (::::Npc[this->m_nNpcIndex].m_Kind == 2) {
                    /* Unresolved local var: int nPartnerIdx@[???] */
      iVar7 = KPlayerPartnerCtrl::FindPartner
                        (&local_3f4->m_cPartnerCtrl,::::Npc[this->m_nNpcIndex].m_pPartner);
      if (-1 < iVar7) {
        iVar2 = this->m_Skills[iVar5].SkillLevel;
        DVar8 = (*(local_3ec->super_ISkill)._vptr_ISkill[0x15])(local_3ec);
        KPlayer::ExecuteScript(local_3f4,DVar8,"OnLevelUp",0,"dd",iVar2 + 1,iVar7 + 1);
      }
      goto LAB_080fdf1d;
    }
  }
LAB_080fdf0f:
  if (local_3f4 == (KPlayer *)0x0) {
    return 0;
  }
LAB_080fdf1d:
                    /* Unresolved local var: WORD wNowPercent@[???] */
  WVar4 = GetIndexSkillExpPercent(this,iVar5);
  if ((this->m_Skills[iVar5].SkillLevel != iVar6) || (((WVar3 ^ WVar4) & 0xfff8) != 0)) {
    DVar8 = ::::Npc[this->m_nNpcIndex].m_Kind;
    if (DVar8 == 1) {
                    /* Unresolved local var: PLAYER_SKILL_LEVEL_SYNC sSkill@[???] */
      local_27 = 0x5e;
      local_22 = this->m_Skills[iVar5].SkillLevel;
      local_1e = local_3f4->m_nSkillPoint;
      local_26 = ulSkillID;
      local_1a = WVar4;
      KPlayer::SendData(local_3f4,&local_27,0xf);
    }
    else if (DVar8 == 2) {
                    /* Unresolved local var: FIGHT_PARTNER_SKILL_SYNC sFightPartnerSkillSync@[???]
                       Unresolved local var: PARTNER_SKILL_TYPE ePartnerSkillType@[???]
                       Unresolved local var: KPartner * pPartner@[???]
                       Unresolved local var: KFightPartner * pFightPartner@[???] */
      local_32 = ::::Npc[this->m_nNpcIndex].m_dwID;
      local_18 = (KFightPartner *)0x0;
      pKVar1 = ::::Npc[this->m_nNpcIndex].m_pPartner;
      if (((pKVar1 != (KPartner *)0x0) &&
          (iVar7 = (**pKVar1->_vptr_KPartner)(pKVar1,1,&local_18), iVar7 != 0)) &&
         (local_18 != (KFightPartner *)0x0)) {
        KFightPartner::FindSkill(local_18,ulSkillID,&local_14);
      }
      local_3f0 = (undefined2)ulSkillID;
      local_35 = 0xe;
      local_2d = local_3f0;
      local_36 = 0xbc;
      local_2b = (undefined2)this->m_Skills[iVar5].SkillLevel;
      local_33 = 0x14;
      local_29 = WVar4;
      KPlayer::SendData(local_3f4,&local_36,0xf);
    }
    if (this->m_Skills[iVar5].SkillLevel != iVar6) {
                    /* Unresolved local var: PLAYER_SCRIPTACTION_SYNC UiInfo@[???]
                       Unresolved local var: int nMsgId@[???] */
      local_3ca.m_bUIId = '\x04';
      local_3ca.m_bOptionNum = '\x01';
      local_3ca.m_nOperateType = '\0';
      local_3ca.m_bParam1 = '\0';
      local_3ca.m_bParam2 = '\x01';
      if (::::Npc[this->m_nNpcIndex].m_Kind == 1) {
        iVar5 = (*(local_3ec->super_ISkill)._vptr_ISkill[3])(local_3ec);
        sprintf(local_3ca.m_pContent,::::G_SkillList_0,iVar5);
      }
      else if (::::Npc[this->m_nNpcIndex].m_Kind == 2) {
        iVar5 = (*(local_3ec->super_ISkill)._vptr_ISkill[3])(local_3ec);
        sprintf(local_3ca.m_pContent,::::G_SkillList_5,iVar5);
      }
      local_3ca.m_nBufferLen = strlen(local_3ca.m_pContent);
      KPlayer::DoScriptAction(local_3f4,&local_3ca);
      return 1;
    }
  }
  return 0;
}
