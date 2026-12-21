/*
 * KSubWorld
 * Quan ly ban do / SubWorld (toan bo 55 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_98fc5bff978805bff125538a96c6ca6fc1b277750b71bf76b66b2eed74caba5e)
 * Functions: 55/55 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x08108420  (  66 bytes)  KSubWorld::FindRegion  [ok]
// 0x08108470  ( 218 bytes)  KSubWorld::FindFreeRegion  [ok]
// 0x08108550  ( 137 bytes)  KSubWorld::Map2Mps  [ok]
// 0x081085e0  (  57 bytes)  KSubWorld::Map2Mps  [ok]
// 0x08108620  (   5 bytes)  KSubWorld::LoadTrap  [ok]
// 0x08108630  (  64 bytes)  KSubWorld::GetRegionIndex  [ok]
// 0x08108670  ( 290 bytes)  KSubWorld::Mps2Map  [ok]
// 0x081087a0  (  34 bytes)  KSubWorld::CheckExportNpcData  [ok]
// 0x081087d0  ( 196 bytes)  KSubWorld::GetRegionSearcher  [ok]
// 0x081088a0  ( 228 bytes)  KSubWorld::ActivateRegion  [ok]
// 0x081089a0  (  80 bytes)  KSubWorld::GetNpcRandLevel  [ok]
// 0x081089f0  (  73 bytes)  KSubWorld::GetNpcRandSeries  [ok]
// 0x08108a40  ( 153 bytes)  KSubWorld::DelTrap  [ok]
// 0x08108ae0  ( 167 bytes)  KSubWorld::AddTrap  [ok]
// 0x08108b90  (  73 bytes)  KSubWorld::GetTrapCount  [ok]
// 0x08108be0  (  58 bytes)  KSubWorld::ClearAllTrap  [ok]
// 0x08108c20  (  58 bytes)  KSubWorld::ClearAllObj  [ok]
// 0x08108c60  (  97 bytes)  KSubWorld::GetNpcWithName  [ok]
// 0x08108cd0  ( 118 bytes)  KSubWorld::LoadStatus  [ok]
// 0x08108d50  ( 135 bytes)  KSubWorld::LoadStatusList  [ok]
// 0x08108de0  ( 132 bytes)  KSubWorld::BroadCast  [ok]
// 0x08108e70  ( 147 bytes)  KSubWorld::GetBarrier  [ok]
// 0x08108f10  ( 387 bytes)  KSubWorld::TestBarrier  [ok]
// 0x081090a0  ( 259 bytes)  KSubWorld::TestBarrier  [ok]
// 0x081091b0  ( 198 bytes)  KSubWorld::CanPutObj  [ok]
// 0x08109280  ( 281 bytes)  KSubWorld::GetFreeObjPos  [ok]
// 0x081093a0  ( 114 bytes)  KSubWorld::RemovePlayer  [ok]
// 0x08109420  ( 140 bytes)  KSubWorld::AddPlayer  [ok]
// 0x081094b0  ( 106 bytes)  KSubWorld::Close  [ok]
// 0x08109520  ( 174 bytes)  KSubWorld::SendSyncData  [ok]
// 0x081095d0  (  30 bytes)  KSubWorld::SendSyncData  [ok]
// 0x081095f0  ( 114 bytes)  KSubWorld::GetMps  [ok]
// 0x08109670  ( 246 bytes)  KSubWorld::PlayerChangeRegion  [ok]
// 0x08109770  ( 187 bytes)  KSubWorld::MissleChangeRegion  [ok]
// 0x08109830  ( 411 bytes)  KSubWorld::NpcChangeRegion  [ok]
// 0x081099d0  ( 121 bytes)  KSubWorld::GetTrap  [ok]
// 0x08109a50  ( 454 bytes)  KSubWorld::TestBarrierMin  [ok]
// 0x08109c20  (  89 bytes)  KSubWorld::GetDistance  [ok]
// 0x08109c80  ( 275 bytes)  KSubWorld::ExecuteScript  [ok]
// 0x08109da0  (  95 bytes)  KSubWorld::ExecuteScript  [ok]
// 0x08109e00  ( 107 bytes)  KSubWorld::GetFirstPlayer  [ok]
// 0x0810a0f0  ( 360 bytes)  KSubWorld::CreateOneBoss  [ok]
// 0x0810a260  ( 146 bytes)  KSubWorld::GetNextPlayer  [ok]
// 0x0810a300  ( 242 bytes)  KSubWorld::FindNpcFromName  [ok]
// 0x0810a400  ( 178 bytes)  KSubWorld::RevivalAllNpc  [ok]
// 0x0810a810  ( 198 bytes)  KSubWorld::ClearAllNpcWithName  [ok]
// 0x0810a8e0  ( 156 bytes)  KSubWorld::ClearAllNpc  [ok]
// 0x0810a980  (3426 bytes)  KSubWorld::LoadMap  [ok]
// 0x0810b6f0  (  47 bytes)  KSubWorld::LoadTemplateMap  [ok]
// 0x0810b720  ( 266 bytes)  KSubWorld::ObjChangeRegion  [ok]
// 0x0810b830  ( 569 bytes)  KSubWorld::ProcessMsg  [ok]
// 0x0810ba70  ( 193 bytes)  KSubWorld::ActivateRegions  [ok]
// 0x0810bb40  ( 500 bytes)  KSubWorld::Activate  [ok]
// 0x0810bd40  (  99 bytes)  KSubWorld::MessageLoop  [ok]
// 0x0810bdb0  (3782 bytes)  KSubWorld::Copy  [ok]

// ============================================================================
// KSubWorld::FindRegion
// Address : 0x08108420  |  Size: 66 bytes
// Symbol  : _ZN9KSubWorld10FindRegionEi
// ============================================================================
/* DWARF original prototype: int FindRegion(KSubWorld * this, int nRegion) */

int __thiscall KSubWorld::FindRegion(KSubWorld *this,int nRegion)

{
  int iVar1;
  KRegion *pKVar2;
  int iVar3;
  KRegion *pKVar4;
  
                    /* Unresolved local var: int i@[DW_OP_reg1(ECX)] */
  if (this->m_nTotalRegion < 1) {
LAB_08108457:
    iVar3 = -1;
  }
  else {
    pKVar4 = this->m_Region;
    iVar3 = 0;
    iVar1 = pKVar4->m_RegionID;
    while (iVar1 != nRegion) {
      iVar3 = iVar3 + 1;
      if (iVar3 == this->m_nTotalRegion) goto LAB_08108457;
      pKVar2 = pKVar4 + 1;
      pKVar4 = pKVar4 + 1;
      iVar1 = pKVar2->m_RegionID;
    }
  }
  return iVar3;
}

// ============================================================================
// KSubWorld::FindFreeRegion
// Address : 0x08108470  |  Size: 218 bytes
// Symbol  : _ZN9KSubWorld14FindFreeRegionEii
// ============================================================================
/* DWARF original prototype: int FindFreeRegion(KSubWorld * this, int nX, int nY) */

int __thiscall KSubWorld::FindFreeRegion(KSubWorld *this,int nX,int nY)

{
  uint uVar1;
  KRegion *pKVar2;
  int iVar3;
  KRegion *pKVar4;
  int iVar5;
  int iVar6;
  
  if (nX == 0 && nY == 0) {
                    /* Unresolved local var: int i@[???] */
    if (0 < this->m_nTotalRegion) {
      pKVar4 = this->m_Region;
      iVar3 = 0;
      if (pKVar4->m_RegionID == -1) {
        return 0;
      }
      while (iVar3 = iVar3 + 1, iVar3 != this->m_nTotalRegion) {
        pKVar2 = pKVar4 + 1;
        pKVar4 = pKVar4 + 1;
        if (pKVar2->m_RegionID == -1) {
          return iVar3;
        }
      }
    }
  }
  else if (0 < this->m_nTotalRegion) {
                    /* Unresolved local var: int nRegoinX@[???]
                       Unresolved local var: int nRegoinY@[???] */
    pKVar4 = this->m_Region;
    uVar1 = pKVar4->m_RegionID;
    if (uVar1 == 0xffffffff) {
      return 0;
    }
    iVar6 = 0;
    iVar5 = nX - (uVar1 & 0xffff);
    iVar3 = nY - (uVar1 >> 0x10);
    if (2 < iVar3 * iVar3 + iVar5 * iVar5) {
      return 0;
    }
    while (iVar6 = iVar6 + 1, iVar6 != this->m_nTotalRegion) {
      uVar1 = pKVar4[1].m_RegionID;
      if ((uVar1 == 0xffffffff) ||
         (pKVar4 = pKVar4 + 1, iVar5 = nX - (uVar1 & 0xffff), iVar3 = nY - (uVar1 >> 0x10),
         2 < iVar3 * iVar3 + iVar5 * iVar5)) {
        return iVar6;
      }
    }
  }
                    /* Unresolved local var: int i@[???] */
  return -1;
}

// ============================================================================
// KSubWorld::Map2Mps
// Address : 0x08108550  |  Size: 137 bytes
// Symbol  : _ZN9KSubWorld7Map2MpsEiiiiiPiS0_
// ============================================================================
/* DWARF original prototype: void Map2Mps(KSubWorld * this, int nR, int nX, int nY, int nDx, int
   nDy, int * nRx, int * nRy) */

void __thiscall
KSubWorld::Map2Mps(KSubWorld *this,int nR,int nX,int nY,int nDx,int nDy,int *nRx,int *nRy)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int x@[???]
                       Unresolved local var: int y@[???] */
  if ((nR < 0) || (this->m_nTotalRegion <= nR)) {
    *nRx = 0;
    *nRy = 0;
  }
  else {
    iVar1 = this->m_nCellHeight;
    iVar2 = this->m_Region[nR].m_nRegionY;
    *nRx = nX * this->m_nCellWidth + this->m_Region[nR].m_nRegionX + (nDx >> 10);
    *nRy = nY * iVar1 + iVar2 + (nDy >> 10);
  }
  return;
}

// ============================================================================
// KSubWorld::Map2Mps
// Address : 0x081085e0  |  Size: 57 bytes
// Symbol  : _ZN9KSubWorld7Map2MpsEiiiiiiPiS0_
// ============================================================================
void KSubWorld::Map2Mps(int nRx,int nRy,int nX,int nY,int nDx,int nDy,int *pnX,int *pnY)

{
  *pnX = (nDx >> 10) + (nRx * 0x10 + nX) * 0x20;
  *pnY = (nDy >> 10) + (nRy * 0x20 + nY) * 0x20;
  return;
}

// ============================================================================
// KSubWorld::LoadTrap
// Address : 0x08108620  |  Size: 5 bytes
// Symbol  : _ZN9KSubWorld8LoadTrapEv
// ============================================================================
/* DWARF original prototype: void LoadTrap(KSubWorld * this) */

void __thiscall KSubWorld::LoadTrap(KSubWorld *this)

{
  return;
}

// ============================================================================
// KSubWorld::GetRegionIndex
// Address : 0x08108630  |  Size: 64 bytes
// Symbol  : _ZN9KSubWorld14GetRegionIndexEi
// ============================================================================
/* DWARF original prototype: int GetRegionIndex(KSubWorld * this, int nRegionID) */

int __thiscall KSubWorld::GetRegionIndex(KSubWorld *this,int nRegionID)

{
  short sVar1;
  short sVar2;
  
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: short nX@[???]
                       Unresolved local var: short nY@[???] */
  sVar2 = (short)((uint)nRegionID >> 0x10) - (short)this->m_nRegionBeginY;
  sVar1 = (short)nRegionID - (short)this->m_nRegionBeginX;
  if ((-1 < sVar1) && (-1 < sVar2)) {
    if (((int)sVar1 < this->m_nWorldRegionWidth) && ((int)sVar2 < this->m_nWorldRegionHeight)) {
      return (int)sVar2 * this->m_nWorldRegionWidth + (int)sVar1;
    }
  }
  return -1;
}

// ============================================================================
// KSubWorld::Mps2Map
// Address : 0x08108670  |  Size: 290 bytes
// Symbol  : _ZN9KSubWorld7Mps2MapEiiPiS0_S0_S0_S0_
// ============================================================================
/* DWARF original prototype: void Mps2Map(KSubWorld * this, int Rx, int Ry, int * nR, int * nX, int
   * nY, int * nDx, int * nDy) */

void __thiscall
KSubWorld::Mps2Map(KSubWorld *this,int Rx,int Ry,int *nR,int *nX,int *nY,int *nDx,int *nDy)

{
  uint uVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int x@[???]
                       Unresolved local var: int y@[???] */
  if ((this->m_nCellWidth != 0) && (iVar2 = this->m_nCellHeight, iVar2 != 0)) {
    uVar1 = Rx / (this->m_nCellWidth << 4);
    *nX = 0;
    *nY = 0;
    *nDx = 0;
    *nDy = 0;
    if ((int)uVar1 < this->m_nRegionBeginX + this->m_nWorldRegionWidth) {
      iVar2 = Ry / (iVar2 << 5);
      if (((iVar2 < this->m_nRegionBeginY + this->m_nWorldRegionHeight) &&
          (this->m_nRegionBeginX <= (int)uVar1)) && (this->m_nRegionBeginY <= iVar2)) {
        iVar2 = GetRegionIndex(this,iVar2 << 0x10 | uVar1 & 0xffff);
        *nR = iVar2;
        if (iVar2 < this->m_nTotalRegion) {
          iVar3 = Rx - this->m_Region[iVar2].m_nRegionX;
          iVar2 = Ry - this->m_Region[iVar2].m_nRegionY;
          *nX = iVar3 / this->m_nCellWidth;
          *nY = iVar2 / this->m_nCellHeight;
          *nDx = (iVar3 - *nX * this->m_nCellWidth) * 0x400;
          *nDy = (iVar2 - *nY * this->m_nCellHeight) * 0x400;
          return;
        }
        *nR = -1;
        return;
      }
    }
    *nR = -1;
  }
  return;
}

// ============================================================================
// KSubWorld::CheckExportNpcData
// Address : 0x081087a0  |  Size: 34 bytes
// Symbol  : _ZN9KSubWorld18CheckExportNpcDataEv
// ============================================================================
/* DWARF original prototype: BOOL CheckExportNpcData(KSubWorld * this) */

BOOL __thiscall KSubWorld::CheckExportNpcData(KSubWorld *this)

{
  uint uVar1;
  
  uVar1 = 0;
  if (this->m_nNpcAutoLevelFlag != 0) {
    uVar1 = (uint)(::::g_SubWorldSet.m_nExportNpcDataFlag != 0);
  }
  return uVar1;
}

// ============================================================================
// KSubWorld::GetRegionSearcher
// Address : 0x081087d0  |  Size: 196 bytes
// Symbol  : _ZN9KSubWorld17GetRegionSearcherEN15KRegionSearcher8enumTypeEiiiii
// ============================================================================
/* DWARF original prototype: KRegionSearcher GetRegionSearcher(KSubWorld * this, enumType
   eSearchType, int nRange, int nSearcherIdx, int nRelation, int nMapX, int nMapY) */

KRegionSearcher * __thiscall
KSubWorld::GetRegionSearcher
          (KRegionSearcher *__return_storage_ptr__,KSubWorld *this,enumType eSearchType,int nRange,
          int nSearcherIdx,int nRelation,int nMapX,int nMapY)

{
  int iVar1;
  
  if ((nMapX < 0) && (nMapY < 0)) {
    nMapX = 0;
    nMapY = 0;
    iVar1 = ::::Npc[nSearcherIdx].m_RegionIndex;
    if (-1 < iVar1) {
      nMapX = this->m_Region[iVar1].m_nRegionX / this->m_nCellWidth + ::::Npc[nSearcherIdx].m_MapX;
      nMapY = this->m_Region[iVar1].m_nRegionY / this->m_nCellHeight + ::::Npc[nSearcherIdx].m_MapY;
    }
  }
  KRegionSearcher::KRegionSearcher
            (__return_storage_ptr__,eSearchType,this,nMapX,nMapY,nRange,nSearcherIdx,nRelation);
  return __return_storage_ptr__;
}

// ============================================================================
// KSubWorld::ActivateRegion
// Address : 0x081088a0  |  Size: 228 bytes
// Symbol  : _ZN9KSubWorld14ActivateRegionEii
// ============================================================================
/* DWARF original prototype: void ActivateRegion(KSubWorld * this, int nIndex, BOOL bActive) */

void __thiscall KSubWorld::ActivateRegion(KSubWorld *this,int nIndex,BOOL bActive)

{
  int *piVar1;
  KITEM *pKVar2;
  KITEM *pKVar3;
  
  if (bActive == 0) {
                    /* Unresolved local var: KITEM * pItem@[???] */
    if (((-1 < nIndex) && (nIndex < (this->m_cRegionSet).m_nMaxCount)) &&
       (pKVar3 = (this->m_cRegionSet).m_pItems + nIndex, -1 < pKVar3->nIndex)) {
      if ((this->m_cRegionSet).m_pHead == pKVar3) {
        (this->m_cRegionSet).m_pHead = pKVar3->pNext;
      }
      pKVar2 = pKVar3->pPrev;
      if (pKVar2 != (KITEM *)0x0) {
        pKVar2->pNext = pKVar3->pNext;
      }
      if (pKVar3->pNext != (KITEM *)0x0) {
        pKVar3->pNext->pPrev = pKVar2;
      }
      pKVar3->nIndex = -1;
      piVar1 = &(this->m_cRegionSet).m_nCount;
      *piVar1 = *piVar1 + -1;
      pKVar3->pPrev = (KITEM *)0x0;
      pKVar3->pNext = (KITEM *)0x0;
      return;
    }
  }
  else {
                    /* Unresolved local var: KITEM * pItem@[???] */
    if (((-1 < nIndex) && (nIndex < (this->m_cRegionSet).m_nMaxCount)) &&
       (pKVar3 = (this->m_cRegionSet).m_pItems + nIndex, pKVar3->nIndex < 0)) {
      pKVar3->nIndex = nIndex;
      pKVar3->pPrev = (KITEM *)0x0;
      pKVar2 = (this->m_cRegionSet).m_pHead;
      pKVar3->pNext = pKVar2;
      if (pKVar2 != (KITEM *)0x0) {
        pKVar2->pPrev = pKVar3;
      }
      piVar1 = &(this->m_cRegionSet).m_nCount;
      *piVar1 = *piVar1 + 1;
      (this->m_cRegionSet).m_pHead = pKVar3;
      return;
    }
  }
  return;
}

// ============================================================================
// KSubWorld::GetNpcRandLevel
// Address : 0x081089a0  |  Size: 80 bytes
// Symbol  : _ZN9KSubWorld15GetNpcRandLevelEv
// ============================================================================
/* DWARF original prototype: int GetNpcRandLevel(KSubWorld * this) */

int __thiscall KSubWorld::GetNpcRandLevel(KSubWorld *this)

{
  int iVar1;
  int iVar2;
  UINT UVar3;
  
  if (this->m_nNpcAutoLevelFlag != 0) {
    iVar1 = this->m_nNpcAutoLevelMax;
    iVar2 = this->m_nNpcAutoLevelMin;
    if (iVar2 <= iVar1) {
      if (iVar1 == iVar2) {
        return iVar2;
      }
      UVar3 = g_Random((iVar1 + 1) - iVar2);
      return UVar3 + this->m_nNpcAutoLevelMin;
    }
  }
  return 1;
}

// ============================================================================
// KSubWorld::GetNpcRandSeries
// Address : 0x081089f0  |  Size: 73 bytes
// Symbol  : _ZN9KSubWorld16GetNpcRandSeriesEv
// ============================================================================
/* DWARF original prototype: int GetNpcRandSeries(KSubWorld * this) */

int __thiscall KSubWorld::GetNpcRandSeries(KSubWorld *this)

{
  UINT UVar1;
  int iVar2;
  
                    /* Unresolved local var: int nRand@[DW_OP_reg2(EDX)]
                       Unresolved local var: int i@[???] */
  if ((this->m_nNpcAutoSeriesFlag != 0) && (1 < this->m_nNpcAutoSeriesValue[4])) {
    UVar1 = g_Random(this->m_nNpcAutoSeriesValue[4]);
    iVar2 = 0;
    do {
      if ((int)UVar1 < this->m_nNpcAutoSeriesValue[iVar2]) {
        return iVar2;
      }
      iVar2 = iVar2 + 1;
    } while (iVar2 != 5);
  }
  return 0;
}

// ============================================================================
// KSubWorld::DelTrap
// Address : 0x08108a40  |  Size: 153 bytes
// Symbol  : _ZN9KSubWorld7DelTrapEii
// ============================================================================
/* DWARF original prototype: BOOL DelTrap(KSubWorld * this, int nMpsX, int nMpsY) */

BOOL __thiscall KSubWorld::DelTrap(KSubWorld *this,int nMpsX,int nMpsY)

{
  bool bVar1;
  int nOffY;
  int nOffX;
  int nMapY;
  int nMapX;
  int nRegionIdx;
  
  nRegionIdx = -1;
  nMapX = 0;
  nMapY = 0;
  nOffX = 0;
  nOffY = 0;
  Mps2Map(this,nMpsX,nMpsY,&nRegionIdx,&nMapX,&nMapY,&nOffX,&nOffY);
  bVar1 = -1 < nRegionIdx;
  if (bVar1) {
    KRegion::DelTrap(this->m_Region + nRegionIdx,nMapX,nMapY);
  }
  return (uint)bVar1;
}

// ============================================================================
// KSubWorld::AddTrap
// Address : 0x08108ae0  |  Size: 167 bytes
// Symbol  : _ZN9KSubWorld7AddTrapEiimm
// ============================================================================
/* DWARF original prototype: BOOL AddTrap(KSubWorld * this, int nMpsX, int nMpsY, DWORD dwTrapID,
   DWORD dwParam) */

BOOL __thiscall KSubWorld::AddTrap(KSubWorld *this,int nMpsX,int nMpsY,DWORD dwTrapID,DWORD dwParam)

{
  bool bVar1;
  int nOffY;
  int nOffX;
  int nMapY;
  int nMapX;
  int nRegionIdx;
  
  nRegionIdx = -1;
  nMapX = 0;
  nMapY = 0;
  nOffX = 0;
  nOffY = 0;
  Mps2Map(this,nMpsX,nMpsY,&nRegionIdx,&nMapX,&nMapY,&nOffX,&nOffY);
  bVar1 = -1 < nRegionIdx;
  if (bVar1) {
    KRegion::AddTrap(this->m_Region + nRegionIdx,nMapX,nMapY,dwTrapID,dwParam);
  }
  return (uint)bVar1;
}

// ============================================================================
// KSubWorld::GetTrapCount
// Address : 0x08108b90  |  Size: 73 bytes
// Symbol  : _ZN9KSubWorld12GetTrapCountEv
// ============================================================================
/* DWARF original prototype: int GetTrapCount(KSubWorld * this) */

int __thiscall KSubWorld::GetTrapCount(KSubWorld *this)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int nCount;
  
                    /* Unresolved local var: int i@[???] */
  nCount = 0;
  if (0 < this->m_nTotalRegion) {
    iVar3 = 0;
    iVar2 = 0;
    do {
      iVar3 = iVar3 + 1;
      iVar1 = iVar2 + -0x38;
      iVar2 = iVar2 + 0xcc4;
      iVar1 = KRegion::GetTrapCount((KRegion *)((int)this->m_Region->m_nConnectRegion + iVar1));
      nCount = nCount + iVar1;
    } while (iVar3 < this->m_nTotalRegion);
  }
  return nCount;
}

// ============================================================================
// KSubWorld::ClearAllTrap
// Address : 0x08108be0  |  Size: 58 bytes
// Symbol  : _ZN9KSubWorld12ClearAllTrapEv
// ============================================================================
/* DWARF original prototype: void ClearAllTrap(KSubWorld * this) */

void __thiscall KSubWorld::ClearAllTrap(KSubWorld *this)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int i@[???] */
  if (0 < this->m_nTotalRegion) {
    iVar3 = 0;
    iVar2 = 0;
    do {
      iVar3 = iVar3 + 1;
      iVar1 = iVar2 + -0x38;
      iVar2 = iVar2 + 0xcc4;
      KRegion::ClearAllTrap((KRegion *)((int)this->m_Region->m_nConnectRegion + iVar1));
    } while (iVar3 < this->m_nTotalRegion);
  }
  return;
}

// ============================================================================
// KSubWorld::ClearAllObj
// Address : 0x08108c20  |  Size: 58 bytes
// Symbol  : _ZN9KSubWorld11ClearAllObjEv
// ============================================================================
/* DWARF original prototype: void ClearAllObj(KSubWorld * this) */

void __thiscall KSubWorld::ClearAllObj(KSubWorld *this)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int i@[???] */
  if (0 < this->m_nTotalRegion) {
    iVar3 = 0;
    iVar2 = 0;
    do {
      iVar3 = iVar3 + 1;
      iVar1 = iVar2 + -0x38;
      iVar2 = iVar2 + 0xcc4;
      KRegion::ClearAllObj((KRegion *)((int)this->m_Region->m_nConnectRegion + iVar1));
    } while (iVar3 < this->m_nTotalRegion);
  }
  return;
}

// ============================================================================
// KSubWorld::GetNpcWithName
// Address : 0x08108c60  |  Size: 97 bytes
// Symbol  : _ZN9KSubWorld14GetNpcWithNameERSt4listIiSaIiEEPKc
// ============================================================================
/* DWARF original prototype: void GetNpcWithName(KSubWorld * this, list<int,std::allocator<int>_> *
   listNpc, LPCSTR pszName) */

void __thiscall
KSubWorld::GetNpcWithName(KSubWorld *this,list<int,std::allocator<int>_> *listNpc,LPCSTR pszName)

{
  DWORD dwNameID_00;
  int iVar1;
  int iVar2;
  DWORD dwNameID;
  
  if (pszName != (LPCSTR)0x0) {
    dwNameID_00 = g_FileName2Id(pszName);
                    /* Unresolved local var: int i@[???] */
    if (0 < this->m_nTotalRegion) {
      iVar2 = 0;
      iVar1 = 0;
      do {
        iVar2 = iVar2 + 1;
        KRegion::GetNpcWithName
                  ((KRegion *)((int)this->m_Region->m_nConnectRegion + iVar1 + -0x38),listNpc,
                   dwNameID_00);
        iVar1 = iVar1 + 0xcc4;
      } while (iVar2 < this->m_nTotalRegion);
    }
  }
  return;
}

// ============================================================================
// KSubWorld::LoadStatus
// Address : 0x08108cd0  |  Size: 118 bytes
// Symbol  : _ZN9KSubWorld10LoadStatusEPKc
// ============================================================================
/* DWARF original prototype: void LoadStatus(KSubWorld * this, LPCSTR pszStatus) */

void __thiscall KSubWorld::LoadStatus(KSubWorld *this,LPCSTR pszStatus)

{
  int iVar1;
  LPCSTR pCVar2;
  char *pcVar3;
  bool bVar4;
  undefined1 uStack00000000;
  
  iVar1 = 0xf;
  bVar4 = &uStack00000000 == &DAT_00000010;
  pCVar2 = pszStatus;
  pcVar3 = "NOTONGCLAIMWAR";
  do {
    if (iVar1 == 0) break;
    iVar1 = iVar1 + -1;
    bVar4 = *pCVar2 == *pcVar3;
    pCVar2 = pCVar2 + 1;
    pcVar3 = pcVar3 + 1;
  } while (bVar4);
  if (bVar4) {
    this->m_dwStatus = this->m_dwStatus | 1;
  }
  else {
    iVar1 = 0xc;
    pCVar2 = pszStatus;
    pcVar3 = "NATIONALWAR";
    do {
      if (iVar1 == 0) break;
      iVar1 = iVar1 + -1;
      bVar4 = *pCVar2 == *pcVar3;
      pCVar2 = pCVar2 + 1;
      pcVar3 = pcVar3 + 1;
    } while (bVar4);
    if (bVar4) {
      this->m_dwStatus = this->m_dwStatus | 2;
    }
    else {
      iVar1 = 0xc;
      pcVar3 = "NOTIMELIMIT";
      do {
        if (iVar1 == 0) break;
        iVar1 = iVar1 + -1;
        bVar4 = *pszStatus == *pcVar3;
        pszStatus = pszStatus + 1;
        pcVar3 = pcVar3 + 1;
      } while (bVar4);
      if (bVar4) {
        this->m_dwStatus = this->m_dwStatus | 4;
      }
    }
  }
  return;
}

// ============================================================================
// KSubWorld::LoadStatusList
// Address : 0x08108d50  |  Size: 135 bytes
// Symbol  : _ZN9KSubWorld14LoadStatusListEPKc
// ============================================================================
/* DWARF original prototype: void LoadStatusList(KSubWorld * this, LPCSTR pszStatList) */

void __thiscall KSubWorld::LoadStatusList(KSubWorld *this,LPCSTR pszStatList)

{
  char cVar1;
  uint uVar2;
  CHAR local_114 [260];
  
                    /* Unresolved local var: char[260] szParam@[???]
                       Unresolved local var: int nIdx@[???]
                       Unresolved local var: LPCSTR pszPos@[???] */
  uVar2 = 0;
  do {
    cVar1 = *pszStatList;
    if (cVar1 != ' ') {
      if (cVar1 < '!') {
        if (cVar1 == '\0') {
          local_114[uVar2] = '\0';
          LoadStatus(this,local_114);
          return;
        }
        if (cVar1 != '\t') goto LAB_08108d78;
      }
      else if (cVar1 == '|') {
        local_114[uVar2] = '\0';
        LoadStatus(this,local_114);
        uVar2 = 0;
      }
      else {
LAB_08108d78:
        if (uVar2 < 0x103) {
          local_114[uVar2] = cVar1;
          uVar2 = uVar2 + 1;
        }
      }
    }
    pszStatList = pszStatList + 1;
  } while( true );
}

// ============================================================================
// KSubWorld::BroadCast
// Address : 0x08108de0  |  Size: 132 bytes
// Symbol  : _ZN9KSubWorld9BroadCastEPKvj
// ============================================================================
/* DWARF original prototype: void BroadCast(KSubWorld * this, void * pBuffer, size_t uSize) */

void __thiscall KSubWorld::BroadCast(KSubWorld *this,void *pBuffer,size_t uSize)

{
  int iVar1;
  KPlayer *this_00;
  
                    /* Unresolved local var: int nIdx@[???] */
  iVar1 = KPlayerSet::GetFirstPlayer(&::::PlayerSet);
  while (iVar1 != 0) {
    this_00 = ::::Player + iVar1;
    if (((-1 < this_00->m_nNetConnectIdx) && (0 < this_00->m_nIndex)) &&
       (::::Npc[this_00->m_nIndex].m_SubWorldIndex == this->m_nIndex)) {
      KPlayer::SendData(this_00,pBuffer,uSize);
    }
    iVar1 = KPlayerSet::GetNextPlayer(&::::PlayerSet);
  }
  return;
}

// ============================================================================
// KSubWorld::GetBarrier
// Address : 0x08108e70  |  Size: 147 bytes
// Symbol  : _ZN9KSubWorld10GetBarrierEiii
// ============================================================================
/* DWARF original prototype: BYTE GetBarrier(KSubWorld * this, int nFightMode, int nMpsX, int nMpsY)
    */

BYTE __thiscall KSubWorld::GetBarrier(KSubWorld *this,int nFightMode,int nMpsX,int nMpsY)

{
  BYTE BVar1;
  int nOffY;
  int nOffX;
  int nMapY;
  int nMapX;
  int nRegion;
  
  Mps2Map(this,nMpsX,nMpsY,&nRegion,&nMapX,&nMapY,&nOffX,&nOffY);
  BVar1 = 0xff;
  if (nRegion != -1) {
    BVar1 = KRegion::GetBarrier(this->m_Region + nRegion,nFightMode,nMapX,nMapY,nOffX >> 10,
                                nOffY >> 10);
  }
  return BVar1;
}

// ============================================================================
// KSubWorld::TestBarrier
// Address : 0x08108f10  |  Size: 387 bytes
// Symbol  : _ZN9KSubWorld11TestBarrierEiiiiiiii
// ============================================================================
/* DWARF original prototype: BYTE TestBarrier(KSubWorld * this, int nFightMode, int nRegion, int
   nMapX, int nMapY, int nDx, int nDy, int nChangeX, int nChangeY) */

BYTE __thiscall
KSubWorld::TestBarrier
          (KSubWorld *this,int nFightMode,int nRegion,int nMapX,int nMapY,int nDx,int nDy,
          int nChangeX,int nChangeY)

{
  BYTE BVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int nOldMapX@[???]
                       Unresolved local var: int nOldMapY@[???]
                       Unresolved local var: int nOldRegion@[???]
                       Unresolved local var: int nXf@[???]
                       Unresolved local var: int nYf@[???] */
  iVar2 = nChangeY + nDy;
  iVar3 = nChangeX + nDx;
  if (iVar3 < 0) {
    nMapX = nMapX + -1;
    iVar3 = iVar3 + this->m_nCellWidth * 0x400;
  }
  else if (this->m_nCellWidth * 0x400 <= iVar3) {
    iVar3 = iVar3 + this->m_nCellWidth * -0x400;
    nMapX = nMapX + 1;
  }
  if (iVar2 < 0) {
    nMapY = nMapY + -1;
    iVar2 = iVar2 + this->m_nCellHeight * 0x400;
  }
  else if (this->m_nCellHeight * 0x400 <= iVar2) {
    iVar2 = iVar2 + this->m_nCellHeight * -0x400;
    nMapY = nMapY + 1;
  }
  if (nMapX < 0) {
    nRegion = this->m_Region[nRegion].m_nConnectRegion[2];
    if (nRegion == -1) {
      return 0xff;
    }
    nMapX = nMapX + 0x10;
  }
  else if (0xf < nMapX) {
    nRegion = this->m_Region[nRegion].m_nConnectRegion[6];
    if (nRegion == -1) {
      return 0xff;
    }
    nMapX = nMapX + -0x10;
  }
  if (nMapY < 0) {
    nRegion = this->m_Region[nRegion].m_nConnectRegion[4];
    if (nRegion == -1) {
      return 0xff;
    }
    nMapY = nMapY + 0x20;
  }
  else if (0x1f < nMapY) {
    nRegion = this->m_Region[nRegion].m_nConnectRegion[0];
    if (nRegion == -1) {
      return 0xff;
    }
    nMapY = nMapY + -0x20;
  }
  BVar1 = KRegion::GetBarrier(this->m_Region + nRegion,nFightMode,nMapX,nMapY,iVar3 >> 10,
                              iVar2 >> 10);
  return BVar1;
}

// ============================================================================
// KSubWorld::TestBarrier
// Address : 0x081090a0  |  Size: 259 bytes
// Symbol  : _ZN9KSubWorld11TestBarrierEiii
// ============================================================================
/* DWARF original prototype: BYTE TestBarrier(KSubWorld * this, int nFightMode, int nMpsX, int
   nMpsY) */

BYTE __thiscall KSubWorld::TestBarrier(KSubWorld *this,int nFightMode,int nMpsX,int nMpsY)

{
  int iVar1;
  int iVar2;
  BYTE BVar3;
  uint uVar4;
  int iVar5;
  int nMapX;
  int nMapY;
  int iVar6;
  KRegion *this_00;
  
                    /* Unresolved local var: int x@[???]
                       Unresolved local var: int y@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nCellX@[???]
                       Unresolved local var: int nCellY@[???]
                       Unresolved local var: int nOffX@[???]
                       Unresolved local var: int nOffY@[???] */
  iVar1 = this->m_nCellWidth;
  if ((iVar1 != 0) && (iVar2 = this->m_nCellHeight, iVar2 != 0)) {
    uVar4 = nMpsX / (iVar1 << 4);
    if ((int)uVar4 < this->m_nRegionBeginX + this->m_nWorldRegionWidth) {
      iVar5 = nMpsY / (iVar2 << 5);
      if ((((iVar5 < this->m_nRegionBeginY + this->m_nWorldRegionHeight) &&
           (this->m_nRegionBeginX <= (int)uVar4)) && (this->m_nRegionBeginY <= iVar5)) &&
         (iVar5 = GetRegionIndex(this,iVar5 << 0x10 | uVar4 & 0xffff), iVar5 < this->m_nTotalRegion)
         ) {
        this_00 = this->m_Region + iVar5;
        iVar6 = nMpsX - this_00->m_nRegionX;
        iVar5 = nMpsY - this_00->m_nRegionY;
        nMapX = iVar6 / iVar1;
        nMapY = iVar5 / iVar2;
        BVar3 = KRegion::GetBarrier(this_00,nFightMode,nMapX,nMapY,iVar6 - iVar1 * nMapX,
                                    iVar5 - iVar2 * nMapY);
        return BVar3;
      }
    }
  }
  return 0xff;
}

// ============================================================================
// KSubWorld::CanPutObj
// Address : 0x081091b0  |  Size: 198 bytes
// Symbol  : _ZN9KSubWorld9CanPutObjERK8tagPOINT
// ============================================================================
/* DWARF original prototype: BOOL CanPutObj(KSubWorld * this, POINT * pos) */

BOOL __thiscall KSubWorld::CanPutObj(KSubWorld *this,POINT *pos)

{
  BYTE BVar1;
  int iVar2;
  int nOffY;
  int nOffX;
  int nMapY;
  int nMapX;
  int nRegion;
  
  Mps2Map(this,pos->x,pos->y,&nRegion,&nMapX,&nMapY,&nOffX,&nOffY);
  if (-1 < nRegion) {
    BVar1 = KRegion::GetBarrier(this->m_Region + nRegion,-1,nMapX,nMapY,nOffX,nOffY);
    if (BVar1 == '\0') {
      iVar2 = KRegion::GetRef(this->m_Region + nRegion,nMapX,nMapY,obj_object);
      return (uint)(iVar2 == 0);
    }
  }
  return 0;
}

// ============================================================================
// KSubWorld::GetFreeObjPos
// Address : 0x08109280  |  Size: 281 bytes
// Symbol  : _ZN9KSubWorld13GetFreeObjPosER8tagPOINT
// ============================================================================
/* DWARF original prototype: void GetFreeObjPos(KSubWorld * this, POINT * pos) */

void __thiscall KSubWorld::GetFreeObjPos(KSubWorld *this,POINT *pos)

{
  int iVar1;
  int iVar2;
  BOOL BVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int nLayer;
  int i;
  int local_24;
  POINT local_18;
  
                    /* Unresolved local var: POINT posLocal@[???]
                       Unresolved local var: POINT posTemp@[???] */
  nLayer = 1;
  iVar1 = pos->y;
  iVar2 = pos->x;
  do {
    i = 0;
    local_24 = 0;
    do {
      iVar4 = iVar1 + local_24;
      iVar6 = (nLayer * 0x20 + iVar2) - local_24;
      local_18.x = iVar6;
      local_18.y = iVar4;
      BVar3 = CanPutObj(this,&local_18);
      if (BVar3 != 0) {
LAB_0810936c:
        pos->x = local_18.x;
        pos->y = local_18.y;
        return;
      }
      iVar5 = iVar2 + nLayer * -0x20 + local_24;
      local_18.x = iVar5;
      local_18.y = iVar4;
      BVar3 = CanPutObj(this,&local_18);
      if (BVar3 != 0) goto LAB_0810936c;
      iVar4 = iVar1 - local_24;
      local_18.x = iVar6;
      local_18.y = iVar4;
      BVar3 = CanPutObj(this,&local_18);
      if ((BVar3 != 0) ||
         (local_18.x = iVar5, local_18.y = iVar4, BVar3 = CanPutObj(this,&local_18), BVar3 != 0))
      goto LAB_0810936c;
      i = i + 1;
      local_24 = local_24 + 0x20;
    } while (i <= nLayer);
    do {
      nLayer = nLayer + 1;
      if (9 < nLayer) {
        return;
      }
    } while (nLayer < 0);
  } while( true );
}

// ============================================================================
// KSubWorld::RemovePlayer
// Address : 0x081093a0  |  Size: 114 bytes
// Symbol  : _ZN9KSubWorld12RemovePlayerEii
// ============================================================================
/* DWARF original prototype: void RemovePlayer(KSubWorld * this, int nRegion, int nIdx) */

void __thiscall KSubWorld::RemovePlayer(KSubWorld *this,int nRegion,int nIdx)

{
  BOOL BVar1;
  
  if ((((-1 < nRegion) && (nRegion < this->m_nTotalRegion)) && (0 < nIdx)) && (nIdx < 0x4b0)) {
    BVar1 = KRegion::RemovePlayer(this->m_Region + nRegion,nIdx);
    if (BVar1 != 0) {
      KRegion::DecZoneActiveCount(this->m_Region + nRegion,this);
      return;
    }
  }
  return;
}

// ============================================================================
// KSubWorld::AddPlayer
// Address : 0x08109420  |  Size: 140 bytes
// Symbol  : _ZN9KSubWorld9AddPlayerEii
// ============================================================================
/* DWARF original prototype: void AddPlayer(KSubWorld * this, int nRegion, int nIdx) */

void __thiscall KSubWorld::AddPlayer(KSubWorld *this,int nRegion,int nIdx)

{
  BOOL BVar1;
  
  if ((((-1 < nRegion) && (nRegion < this->m_nTotalRegion)) && (0 < nIdx)) && (nIdx < 0x4b0)) {
    BVar1 = KRegion::AddPlayer(this->m_Region + nRegion,nIdx);
    if (BVar1 != 0) {
      KRegion::IncZoneActiveCount(this->m_Region + nRegion,this);
      return;
    }
  }
  printf("Region:(%d) Player(%d)\n",nRegion,nIdx);
  return;
}

// ============================================================================
// KSubWorld::Close
// Address : 0x081094b0  |  Size: 106 bytes
// Symbol  : _ZN9KSubWorld5CloseEv
// ============================================================================
/* DWARF original prototype: void Close(KSubWorld * this) */

void __thiscall KSubWorld::Close(KSubWorld *this)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
  if (this->m_SubWorldID != -1) {
                    /* Unresolved local var: int i@[???] */
    if (0 < this->m_nTotalRegion) {
      iVar2 = 0;
      iVar3 = 0;
      do {
        iVar3 = iVar3 + 1;
        iVar1 = iVar2 + -0x38;
        iVar2 = iVar2 + 0xcc4;
        KRegion::Close((KRegion *)((int)this->m_Region->m_nConnectRegion + iVar1),this);
      } while (iVar3 < this->m_nTotalRegion);
    }
    KWorldMsg::Clear(&this->m_WorldMessage);
    this->m_nIndex = -1;
    this->m_SubWorldID = -1;
    this->m_nIndexInUniverse = 0;
  }
  return;
}

// ============================================================================
// KSubWorld::SendSyncData
// Address : 0x08109520  |  Size: 174 bytes
// Symbol  : _ZN9KSubWorld12SendSyncDataEii
// ============================================================================
/* DWARF original prototype: BOOL SendSyncData(KSubWorld * this, int nObservee, int nObserver) */

BOOL __thiscall KSubWorld::SendSyncData(KSubWorld *this,int nObservee,int nObserver)

{
  BOOL BVar1;
  undefined1 local_2a;
  int local_29;
  int local_21;
  undefined1 local_1d;
  DWORD local_1c;
  CHAR local_18 [16];
  
                    /* Unresolved local var: WORLD_SYNC WorldSync@[???] */
  local_2a = 0x49;
  local_21 = this->m_Region[::::Npc[::::Player[nObservee].m_nIndex].m_RegionIndex].m_RegionID;
  local_1d = (undefined1)this->m_nWeather;
  local_1c = this->m_dwCurrentTime;
  local_29 = this->m_MapTemplateID;
  g_StrCpyLen(local_18,(this->m_strSubWorldName)._M_dataplus._M_p,0x10);
  BVar1 = KPlayer::SendData(::::Player + nObserver,&local_2a,0x22);
  if (BVar1 == 0) {
    puts("player Packing world sync data failed...");
  }
  return (uint)(BVar1 != 0);
}

// ============================================================================
// KSubWorld::SendSyncData
// Address : 0x081095d0  |  Size: 30 bytes
// Symbol  : _ZN9KSubWorld12SendSyncDataEi
// ============================================================================
/* DWARF original prototype: BOOL SendSyncData(KSubWorld * this, int nPlayerIndex) */

BOOL __thiscall KSubWorld::SendSyncData(KSubWorld *this,int nPlayerIndex)

{
  BOOL BVar1;
  
  BVar1 = SendSyncData(this,nPlayerIndex,nPlayerIndex);
  return BVar1;
}

// ============================================================================
// KSubWorld::GetMps
// Address : 0x081095f0  |  Size: 114 bytes
// Symbol  : _ZN9KSubWorld6GetMpsEPiS0_iii
// ============================================================================
/* DWARF original prototype: void GetMps(KSubWorld * this, int * nX, int * nY, int nSpeed, int nDir,
   int nMaxDir) */

void __thiscall KSubWorld::GetMps(KSubWorld *this,int *nX,int *nY,int nSpeed,int nDir,int nMaxDir)

{
  int iVar1;
  INT IVar2;
  
  iVar1 = *nX;
  IVar2 = g_InternalDirSinCos(::::g_nCos,nDir,nMaxDir);
  *nX = (IVar2 * nSpeed >> 10) + iVar1;
  iVar1 = *nY;
  IVar2 = g_InternalDirSinCos(::::g_nSin,nDir,nMaxDir);
  *nY = (IVar2 * nSpeed >> 10) + iVar1;
  return;
}

// ============================================================================
// KSubWorld::PlayerChangeRegion
// Address : 0x08109670  |  Size: 246 bytes
// Symbol  : _ZN9KSubWorld18PlayerChangeRegionEiii
// ============================================================================
/* DWARF original prototype: void PlayerChangeRegion(KSubWorld * this, int nSrcRnidx, int nDesRnIdx,
   int nIdx) */

void __thiscall KSubWorld::PlayerChangeRegion(KSubWorld *this,int nSrcRnidx,int nDesRnIdx,int nIdx)

{
  char local_5d [77];
  
  if ((nIdx - 1U < 0x4af) && (-1 < nSrcRnidx)) {
    RemovePlayer(this,nSrcRnidx,nIdx);
    if (nDesRnIdx == -1) {
                    /* Unresolved local var: char[77] szLog@[???] */
      puts("Player change region to not exist..., kill it");
      memcpy(local_5d,
             "[ShutdownClient]\tPlayer(%d) change region(%d) to (%d) not exist..., kill it\n",0x4d);
      printf(local_5d,nIdx,nSrcRnidx,0xffffffff);
      KSG_LogFile::printf_t(&::::g_LoginOutLogFile,local_5d,nIdx,nSrcRnidx,0xffffffff);
      KPlayer::Shutdown(::::Player + nIdx);
    }
    else {
      if (-1 < nDesRnIdx) {
        AddPlayer(this,nDesRnIdx,nIdx);
      }
      KPlayer::RegisterProcessEvent(::::Player + nIdx,0);
    }
  }
  return;
}

// ============================================================================
// KSubWorld::MissleChangeRegion
// Address : 0x08109770  |  Size: 187 bytes
// Symbol  : _ZN9KSubWorld18MissleChangeRegionEiii
// ============================================================================
/* DWARF original prototype: void MissleChangeRegion(KSubWorld * this, int nSrcRnidx, int nDesRnIdx,
   int nIdx) */

void __thiscall KSubWorld::MissleChangeRegion(KSubWorld *this,int nSrcRnidx,int nDesRnIdx,int nIdx)

{
  if ((nIdx < 1) || (::::g_GlobalSetting.m_nMaxMissleCount <= nIdx)) {
    return;
  }
  if (nSrcRnidx != -1) {
    KRegion::RemoveMissle
              (::::SubWorld[::::Missle[nIdx].super_KMissleDataStruct.m_nSubWorldId].m_Region +
               nSrcRnidx,nIdx);
    if (nDesRnIdx == -1) {
      KMissleSet::Remove(&::::MissleSet,nIdx);
      return;
    }
  }
  KRegion::AddMissle(this->m_Region + nDesRnIdx,nIdx);
  return;
}

// ============================================================================
// KSubWorld::NpcChangeRegion
// Address : 0x08109830  |  Size: 411 bytes
// Symbol  : _ZN9KSubWorld15NpcChangeRegionEiii
// ============================================================================
/* DWARF original prototype: void NpcChangeRegion(KSubWorld * this, int nSrcRnidx, int nDesRnIdx,
   int nIdx) */

void __thiscall KSubWorld::NpcChangeRegion(KSubWorld *this,int nSrcRnidx,int nDesRnIdx,int nIdx)

{
  int *piVar1;
  KList *this_00;
  KNpc *pKVar2;
  KIndexNode *pNode;
  
  pKVar2 = ::::Npc;
  if (nIdx < 1) {
    return;
  }
  if (::::g_GlobalSetting.m_nMaxNpcCount <= nIdx) {
    return;
  }
  ::::Npc[nIdx].m_bActivateFlag = 1;
  if (nSrcRnidx == -1) {
    if (nDesRnIdx < 0) {
      return;
    }
    KRegion::AddNpc(this->m_Region + nDesRnIdx,this,nIdx);
    ::::Npc[nIdx].m_RegionIndex = nDesRnIdx;
    return;
  }
  if (nSrcRnidx == -2) {
    KNode::Remove(&::::Npc[nIdx].m_Node.super_KNode);
    piVar1 = &::::Npc[nIdx].m_Node.m_Ref;
    *piVar1 = *piVar1 + -1;
LAB_081098cc:
    if (-1 < nDesRnIdx) {
      KRegion::AddNpc(this->m_Region + nDesRnIdx,this,nIdx);
      goto LAB_081098ef;
    }
    if (nDesRnIdx != -2) goto LAB_081098ef;
  }
  else {
    if (nSrcRnidx < 0) goto LAB_081098cc;
                    /* Unresolved local var: KSubWorld * pSubWorld@[???] */
    KRegion::RemoveNpc(::::SubWorld[pKVar2[nIdx].m_SubWorldIndex].m_Region + nSrcRnidx,
                       ::::SubWorld + pKVar2[nIdx].m_SubWorldIndex,nIdx);
    if (nDesRnIdx != -2) {
      ::::Npc[nIdx].m_RegionIndex = -1;
      goto LAB_081098cc;
    }
  }
  pNode = &::::Npc[nIdx].m_Node;
  if (pNode != (KIndexNode *)0x0) {
    this_00 = ::::Npc[nIdx].m_Node.super_KNode.m_pList;
    if (this_00 != (KList *)0x0) {
      KList::Remove(this_00,::::Npc[nIdx].m_Node.super_KNode.m_pPrev,
                    ::::Npc[nIdx].m_Node.super_KNode.m_pNext,&pNode->super_KNode);
    }
    KList::Insert(&this->m_NoneRegionNpcList,(this->m_NoneRegionNpcList).m_pTail,(KNode *)0x0,
                  &pNode->super_KNode);
  }
  piVar1 = &::::Npc[nIdx].m_Node.m_Ref;
  *piVar1 = *piVar1 + 1;
LAB_081098ef:
  ::::Npc[nIdx].m_RegionIndex = nDesRnIdx;
  return;
}

// ============================================================================
// KSubWorld::GetTrap
// Address : 0x081099d0  |  Size: 121 bytes
// Symbol  : _ZN9KSubWorld7GetTrapEii
// ============================================================================
/* DWARF original prototype: KTRAP * GetTrap(KSubWorld * this, int nMpsX, int nMpsY) */

KTRAP * __thiscall KSubWorld::GetTrap(KSubWorld *this,int nMpsX,int nMpsY)

{
  KTRAP *pKVar1;
  int local_1c;
  int local_18;
  int nMapY;
  int nMapX;
  int nRegion;
  
                    /* Unresolved local var: int nOffX@[???]
                       Unresolved local var: int nOffY@[???] */
  nRegion = -1;
  Mps2Map(this,nMpsX,nMpsY,&nRegion,&nMapX,&nMapY,&local_18,&local_1c);
  pKVar1 = (KTRAP *)0x0;
  if (nRegion != -1) {
    pKVar1 = KRegion::GetTrap(this->m_Region + nRegion,nMapX,nMapY);
  }
  return pKVar1;
}

// ============================================================================
// KSubWorld::TestBarrierMin
// Address : 0x08109a50  |  Size: 454 bytes
// Symbol  : _ZN9KSubWorld14TestBarrierMinEiiiiiiii
// ============================================================================
/* DWARF original prototype: BYTE TestBarrierMin(KSubWorld * this, int nFightMode, int nRegion, int
   nMapX, int nMapY, int nDx, int nDy, int nChangeX, int nChangeY) */

BYTE __thiscall
KSubWorld::TestBarrierMin
          (KSubWorld *this,int nFightMode,int nRegion,int nMapX,int nMapY,int nDx,int nDy,
          int nChangeX,int nChangeY)

{
  BYTE BVar1;
  int iVar2;
  int nOffY;
  int nGridY;
  int nGridX;
  int nOffX;
  BOOL bCheckNpc;
  
                    /* Unresolved local var: int nOldMapX@[???]
                       Unresolved local var: int nOldMapY@[???]
                       Unresolved local var: int nOldRegion@[???] */
  nOffY = nChangeY + nDy;
  nOffX = nChangeX + nDx;
  if (nOffX < 0) {
    nGridX = nMapX + -1;
    nOffX = nOffX + this->m_nCellWidth * 0x400;
  }
  else {
    nGridX = nMapX;
    if (this->m_nCellWidth * 0x400 <= nOffX) {
      nOffX = nOffX + this->m_nCellWidth * -0x400;
      nGridX = nMapX + 1;
    }
  }
  if (nOffY < 0) {
    nGridY = nMapY + -1;
    nOffY = nOffY + this->m_nCellHeight * 0x400;
  }
  else {
    nGridY = nMapY;
    if (this->m_nCellHeight * 0x400 <= nOffY) {
      nOffY = nOffY + this->m_nCellHeight * -0x400;
      nGridY = nMapY + 1;
    }
  }
  if (nGridX < 0) {
    iVar2 = this->m_Region[nRegion].m_nConnectRegion[2];
    if (iVar2 == -1) {
      return 0xff;
    }
    nGridX = nGridX + 0x10;
  }
  else {
    iVar2 = nRegion;
    if (0xf < nGridX) {
      iVar2 = this->m_Region[nRegion].m_nConnectRegion[6];
      if (iVar2 == -1) {
        return 0xff;
      }
      nGridX = nGridX + -0x10;
    }
  }
  if (nGridY < 0) {
    iVar2 = this->m_Region[iVar2].m_nConnectRegion[4];
    if (iVar2 == -1) {
      return 0xff;
    }
    nGridY = nGridY + 0x20;
  }
  else if (0x1f < nGridY) {
    iVar2 = this->m_Region[iVar2].m_nConnectRegion[0];
    if (iVar2 == -1) {
      return 0xff;
    }
    nGridY = nGridY + -0x20;
  }
  if (((nGridX == nMapX) && (nGridY == nMapY)) && (iVar2 == nRegion)) {
    bCheckNpc = 0;
  }
  else {
    bCheckNpc = 1;
  }
  BVar1 = KRegion::GetBarrierMin
                    (this->m_Region + iVar2,nFightMode,nGridX,nGridY,nOffX,nOffY,bCheckNpc,0);
  return BVar1;
}

// ============================================================================
// KSubWorld::GetDistance
// Address : 0x08109c20  |  Size: 89 bytes
// Symbol  : _ZN9KSubWorld11GetDistanceEiiii
// ============================================================================
/* DWARF original prototype: int GetDistance(KSubWorld * this, int nRx1, int nRy1, int nRx2, int
   nRy2) */

int __thiscall KSubWorld::GetDistance(KSubWorld *this,int nRx1,int nRy1,int nRx2,int nRy2)

{
  double __x;
  double dVar1;
  
  __x = (double)((nRy1 - nRy2) * (nRy1 - nRy2) + (nRx1 - nRx2) * (nRx1 - nRx2));
  dVar1 = SQRT(__x);
  if (NAN(dVar1)) {
    dVar1 = sqrt(__x);
  }
  return (int)ROUND(dVar1);
}

// ============================================================================
// KSubWorld::ExecuteScript
// Address : 0x08109c80  |  Size: 275 bytes
// Symbol  : _ZN9KSubWorld13ExecuteScriptEjPKcS1_
// ============================================================================
/* DWARF original prototype: BOOL ExecuteScript(KSubWorld * this, size_t ulScriptId, LPCSTR
   szFunName, LPCSTR szParams) */

BOOL __thiscall
KSubWorld::ExecuteScript(KSubWorld *this,size_t ulScriptId,LPCSTR szFunName,LPCSTR szParams)

{
  KLuaScript *this_00;
  int iVar1;
  int nTopIndex;
  
                    /* Unresolved local var: int nResult@[???] */
                    /* Unresolved local var: KLuaScript * pScript@[???] */
                    /* try { // try from 08109c9b to 08109d57 has its CatchHandler @ 08109d5a */
  this_00 = g_GetScript(ulScriptId);
  if (this_00 == (KLuaScript *)0x0) {
    iVar1 = 0;
  }
  else {
    nTopIndex = 0;
    lua_pushnumber(this_00->m_LuaState,(double)this->m_nIndex);
    KLuaScript::SetGlobalName(this_00,"SubWorld");
    KLuaScript::SafeCallBegin(this_00,&nTopIndex);
    if ((szParams == (LPCSTR)0x0) || (*szParams == '\0')) {
      iVar1 = (*(this_00->super_KScript)._vptr_KScript[7])(this_00,szFunName,0,"");
    }
    else {
      iVar1 = (*(this_00->super_KScript)._vptr_KScript[7])
                        (this_00,szFunName,0,&DAT_08258754,szParams,0);
    }
    KLuaScript::SafeCallEnd(this_00,nTopIndex);
  }
  return iVar1;
}

// ============================================================================
// KSubWorld::ExecuteScript
// Address : 0x08109da0  |  Size: 95 bytes
// Symbol  : _ZN9KSubWorld13ExecuteScriptEPKcS1_S1_
// ============================================================================
/* DWARF original prototype: BOOL ExecuteScript(KSubWorld * this, LPCSTR szScript, LPCSTR szFunName,
   LPCSTR szParams) */

BOOL __thiscall
KSubWorld::ExecuteScript(KSubWorld *this,LPCSTR szScript,LPCSTR szFunName,LPCSTR szParams)

{
  DWORD ulScriptId;
  BOOL BVar1;
  
  if (((szScript == (LPCSTR)0x0) || (szFunName == (LPCSTR)0x0)) || (szParams == (LPCSTR)0x0)) {
    return 0;
  }
  ulScriptId = g_FileName2Id(szScript);
  BVar1 = ExecuteScript(this,ulScriptId,szFunName,szParams);
  return BVar1;
}

// ============================================================================
// KSubWorld::GetFirstPlayer
// Address : 0x08109e00  |  Size: 107 bytes
// Symbol  : _ZN9KSubWorld14GetFirstPlayerEv
// ============================================================================
/* DWARF original prototype: int GetFirstPlayer(KSubWorld * this) */

int __thiscall KSubWorld::GetFirstPlayer(KSubWorld *this)

{
  KRegion *pKVar1;
  KIndexNode *pKVar2;
  int iVar3;
  int iVar4;
  
                    /* Unresolved local var: int nRegion@[DW_OP_reg1(ECX)] */
  iVar3 = this->m_nTotalRegion;
  (this->m_PlayerFind).m_CurNode = (KIndexNode *)0x0;
  if (0 < iVar3) {
    pKVar1 = this->m_Region;
    iVar3 = 0;
    iVar4 = 0xcc4;
    pKVar2 = (KIndexNode *)(pKVar1->m_PlayerList).m_pHead;
    (this->m_PlayerFind).m_CurNode = pKVar2;
    if (pKVar2 == (KIndexNode *)0x0) {
      do {
        iVar3 = iVar3 + 1;
        if (this->m_nTotalRegion <= iVar3) break;
        pKVar2 = *(KIndexNode **)((int)pKVar1->m_nConnectRegion + iVar4 + -0xc);
        iVar4 = iVar4 + 0xcc4;
        (this->m_PlayerFind).m_CurNode = pKVar2;
      } while (pKVar2 == (KIndexNode *)0x0);
      goto LAB_08109e4e;
    }
  }
  iVar3 = 0;
LAB_08109e4e:
  pKVar2 = (this->m_PlayerFind).m_CurNode;
  iVar4 = 0;
  (this->m_PlayerFind).m_nCurRegion = iVar3;
  if (pKVar2 != (KIndexNode *)0x0) {
    iVar4 = pKVar2->m_nIndex;
  }
  return iVar4;
}

// ============================================================================
// KSubWorld::CreateOneBoss
// Address : 0x0810a0f0  |  Size: 360 bytes
// Symbol  : _ZN9KSubWorld13CreateOneBossEii
// ============================================================================
/* DWARF original prototype: int CreateOneBoss(KSubWorld * this, int nBossID, int nLevel) */

int __thiscall KSubWorld::CreateOneBoss(KSubWorld *this,int nBossID,int nLevel)

{
  _func_int_varargs **pp_Var1;
  int iVar2;
  KNode *pKVar3;
  int iVar4;
  int nPosX;
  int nPosY;
  
                    /* Unresolved local var: int nTestFindCount@[???]
                       Unresolved local var: int nNpcIdxInfo@[???]
                       Unresolved local var: int nNpcIdx@[???] */
  if (((-1 < nBossID) && (-1 < nLevel)) && (nLevel < 0xc9)) {
    nPosY = 0;
    iVar4 = 0;
    nPosX = 0;
    do {
                    /* Unresolved local var: int nRandRegion@[???]
                       Unresolved local var: KRegion * pCurRegion@[???]
                       Unresolved local var: KIndexNode * pNpcNode@[???] */
      iVar2 = rand();
      iVar4 = iVar4 + 1;
      if ((this->m_Region + iVar2 % this->m_nTotalRegion != (KRegion *)0x0) &&
         (pKVar3 = this->m_Region[iVar2 % this->m_nTotalRegion].m_NpcList.m_pHead,
         pKVar3 != (KNode *)0x0)) {
        do {
          pp_Var1 = pKVar3[1]._vptr_KNode;
          if ((::::Npc[(int)pp_Var1].m_Kind != 1) && (::::Npc[(int)pp_Var1].m_Camp == 5)) {
            if (nLevel == 0) {
              nLevel = (int)ROUND((float)::::Npc[(int)pp_Var1].m_Level * 1.2);
            }
            nPosX = ::::Npc[(int)pp_Var1].m_OriginX;
            nPosY = ::::Npc[(int)pp_Var1].m_OriginY;
            break;
          }
          pKVar3 = pKVar3->m_pNext;
        } while (pKVar3 != (KNode *)0x0);
      }
    } while ((iVar4 != 100) && (nPosX == 0 && nPosY == 0));
    if ((nPosX != 0) && (nPosY != 0)) {
      iVar4 = KNpcSet::Add(&::::NpcSet,-1,nLevel & 0xffffU | nBossID << 0x10,this->m_nIndex,nPosX,
                           nPosY,~kind_normal);
      if (iVar4 < 1) {
        return iVar4;
      }
      KNpc::AppendBossProp(::::Npc + iVar4);
      ::::Npc[iVar4].m_eIsGoldBoss = boss_removewhendeath_callback;
      return iVar4;
    }
  }
  return 0;
}

// ============================================================================
// KSubWorld::GetNextPlayer
// Address : 0x0810a260  |  Size: 146 bytes
// Symbol  : _ZN9KSubWorld13GetNextPlayerEv
// ============================================================================
/* DWARF original prototype: int GetNextPlayer(KSubWorld * this) */

int __thiscall KSubWorld::GetNextPlayer(KSubWorld *this)

{
  KRegion *pKVar1;
  KIndexNode *pKVar2;
  int iVar3;
  int iVar4;
  
                    /* Unresolved local var: int nRegion@[???] */
  pKVar2 = (this->m_PlayerFind).m_CurNode;
  if (pKVar2 == (KIndexNode *)0x0) {
    return 0;
  }
  pKVar2 = (KIndexNode *)(pKVar2->super_KNode).m_pNext;
  (this->m_PlayerFind).m_CurNode = pKVar2;
  if (pKVar2 == (KIndexNode *)0x0) {
    iVar4 = (this->m_PlayerFind).m_nCurRegion;
    iVar3 = iVar4 + 1;
    if (iVar3 < this->m_nTotalRegion) {
      pKVar1 = this->m_Region;
      pKVar2 = (KIndexNode *)pKVar1[iVar3].m_PlayerList.m_pHead;
      (this->m_PlayerFind).m_CurNode = pKVar2;
      if (pKVar2 == (KIndexNode *)0x0) {
        iVar4 = iVar4 * 0xcc4 + 0x1988;
        do {
          iVar3 = iVar3 + 1;
          if (this->m_nTotalRegion <= iVar3) break;
          pKVar2 = *(KIndexNode **)((int)pKVar1->m_nConnectRegion + iVar4 + -0xc);
          iVar4 = iVar4 + 0xcc4;
          (this->m_PlayerFind).m_CurNode = pKVar2;
        } while (pKVar2 == (KIndexNode *)0x0);
      }
    }
    pKVar2 = (this->m_PlayerFind).m_CurNode;
    (this->m_PlayerFind).m_nCurRegion = iVar3;
    if (pKVar2 == (KIndexNode *)0x0) {
      return 0;
    }
  }
  return pKVar2->m_nIndex;
}

// ============================================================================
// KSubWorld::FindNpcFromName
// Address : 0x0810a300  |  Size: 242 bytes
// Symbol  : _ZN9KSubWorld15FindNpcFromNameEPKc
// ============================================================================
/* DWARF original prototype: int FindNpcFromName(KSubWorld * this, char * szName) */

int __thiscall KSubWorld::FindNpcFromName(KSubWorld *this,char *szName)

{
  _func_int_varargs **pp_Var1;
  KNpc *pKVar2;
  int iVar3;
  int iVar4;
  KNode *pKVar5;
  int i;
  KList *local_14;
  
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nResult@[???] */
  pKVar2 = ::::Npc;
  if ((szName != (char *)0x0) && (*szName != '\0')) {
    iVar4 = this->m_nTotalRegion;
    if (0 < iVar4) {
                    /* Unresolved local var: KRegion * pCurRegion@[???]
                       Unresolved local var: int nNpcIdx@[???] */
      i = 0;
      local_14 = &this->m_Region->m_NpcList;
      do {
        for (pKVar5 = local_14->m_pHead; pKVar5 != (KNode *)0x0; pKVar5 = pKVar5->m_pNext) {
          pp_Var1 = pKVar5[1]._vptr_KNode;
          if ((pKVar2[(int)pp_Var1].m_Kind != 1) &&
             (iVar3 = strcmp(pKVar2[(int)pp_Var1].Name,szName), iVar3 == 0)) {
            return (int)pp_Var1;
          }
        }
        i = i + 1;
        local_14 = (KList *)((int)(local_14 + 0x110) + 4);
      } while (i != iVar4);
    }
    pKVar2 = ::::Npc;
    pKVar5 = (this->m_NoneRegionNpcList).m_pHead;
    if (pKVar5 != (KNode *)0x0) {
      while ((pp_Var1 = pKVar5[1]._vptr_KNode, pKVar2[(int)pp_Var1].m_Kind == 1 ||
             (iVar4 = strcmp(pKVar2[(int)pp_Var1].Name,szName), iVar4 != 0))) {
        pKVar5 = pKVar5->m_pNext;
        if (pKVar5 == (KNode *)0x0) {
          return 0;
        }
      }
                    /* Unresolved local var: int nNpcIdx@[???] */
      return (int)pp_Var1;
    }
  }
  return 0;
}

// ============================================================================
// KSubWorld::RevivalAllNpc
// Address : 0x0810a400  |  Size: 178 bytes
// Symbol  : _ZN9KSubWorld13RevivalAllNpcEv
// ============================================================================
/* DWARF original prototype: int RevivalAllNpc(KSubWorld * this) */

int __thiscall KSubWorld::RevivalAllNpc(KSubWorld *this)

{
  _func_int_varargs **pp_Var1;
  KNpc *pKVar2;
  int iVar3;
  KNode *pKVar4;
  int iVar5;
  int iVar6;
  
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: size_t ulCount@[???] */
                    /* Unresolved local var: int i@[???] */
  if (0 < this->m_nTotalRegion) {
    iVar6 = 0;
    iVar5 = 0;
    do {
                    /* Unresolved local var: KRegion * pCurRegion@[???] */
      for (iVar3 = *(int *)((int)this->m_Region->m_nConnectRegion + iVar5 + -0x30); iVar3 != 0;
          iVar3 = *(int *)(iVar3 + 4)) {
        while (::::Npc[*(int *)(iVar3 + 0x10)].m_Kind == 1) {
                    /* Unresolved local var: int nNpcIdx@[???] */
          iVar3 = *(int *)(iVar3 + 4);
          if (iVar3 == 0) goto LAB_0810a452;
        }
        KNpc::DoRevive(::::Npc + *(int *)(iVar3 + 0x10));
      }
LAB_0810a452:
      iVar6 = iVar6 + 1;
      iVar5 = iVar5 + 0xcc4;
    } while (iVar6 < this->m_nTotalRegion);
  }
  pKVar2 = ::::Npc;
  pKVar4 = (this->m_NoneRegionNpcList).m_pHead;
  iVar5 = 0;
  if (pKVar4 != (KNode *)0x0) {
    do {
      pp_Var1 = pKVar4[1]._vptr_KNode;
      if (pKVar2[(int)pp_Var1].m_Kind != 1) {
        pKVar2[(int)pp_Var1].m_Frames.nTotalFrame = 1;
        iVar5 = iVar5 + 1;
        pKVar2[(int)pp_Var1].m_Frames.nCurrentFrame = 0;
      }
      pKVar4 = pKVar4->m_pNext;
    } while (pKVar4 != (KNode *)0x0);
  }
  return iVar5;
}

// ============================================================================
// KSubWorld::ClearAllNpcWithName
// Address : 0x0810a810  |  Size: 198 bytes
// Symbol  : _ZN9KSubWorld19ClearAllNpcWithNameEPKc
// ============================================================================
/* DWARF original prototype: void ClearAllNpcWithName(KSubWorld * this, char * pszName) */

void __thiscall KSubWorld::ClearAllNpcWithName(KSubWorld *this,char *pszName)

{
  int *piVar1;
  KNode *pKVar2;
  _func_int_varargs **nIdx;
  KNpc *pKVar3;
  int iVar4;
  int iVar5;
  
                    /* Unresolved local var: KIndexNode * pCurNode@[???] */
  if (pszName != (char *)0x0) {
                    /* Unresolved local var: int i@[???] */
    if (0 < this->m_nTotalRegion) {
      iVar5 = 0;
      iVar4 = 0;
      do {
        iVar5 = iVar5 + 1;
        KRegion::ClearAllNpcWithName
                  ((KRegion *)((int)this->m_Region->m_nConnectRegion + iVar4 + -0x38),this,pszName);
        iVar4 = iVar4 + 0xcc4;
      } while (iVar5 < this->m_nTotalRegion);
    }
    pKVar2 = (this->m_NoneRegionNpcList).m_pHead;
    while (pKVar3 = ::::Npc, ::::Npc = pKVar3, pKVar2 != (KNode *)0x0) {
                    /* Unresolved local var: int nCurNpcIdx@[???]
                       Unresolved local var: KIndexNode * pNextNode@[???] */
      nIdx = pKVar2[1]._vptr_KNode;
      pKVar2 = pKVar2->m_pNext;
      iVar4 = strcmp(pszName,pKVar3[(int)nIdx].Name);
      if (((iVar4 == 0) && (pKVar3[(int)nIdx].m_Kind != 1)) && (pKVar3[(int)nIdx].m_Kind != 2)) {
        KNode::Remove(&pKVar3[(int)nIdx].m_Node.super_KNode);
        piVar1 = &::::Npc[(int)nIdx].m_Node.m_Ref;
        *piVar1 = *piVar1 + -1;
        KNpcSet::Remove(&::::NpcSet,(int)nIdx);
      }
    }
  }
  return;
}

// ============================================================================
// KSubWorld::ClearAllNpc
// Address : 0x0810a8e0  |  Size: 156 bytes
// Symbol  : _ZN9KSubWorld11ClearAllNpcEv
// ============================================================================
/* DWARF original prototype: void ClearAllNpc(KSubWorld * this) */

void __thiscall KSubWorld::ClearAllNpc(KSubWorld *this)

{
  int *piVar1;
  _func_int_varargs **nIdx;
  int iVar2;
  KNode *pKVar3;
  int iVar4;
  int iVar5;
  
                    /* Unresolved local var: KIndexNode * pCurNode@[???] */
                    /* Unresolved local var: int i@[???] */
  if (0 < this->m_nTotalRegion) {
    iVar5 = 0;
    iVar4 = 0;
    do {
      iVar5 = iVar5 + 1;
      iVar2 = iVar4 + -0x38;
      iVar4 = iVar4 + 0xcc4;
      KRegion::ClearAllNpc((KRegion *)((int)this->m_Region->m_nConnectRegion + iVar2),this);
    } while (iVar5 < this->m_nTotalRegion);
  }
  pKVar3 = (this->m_NoneRegionNpcList).m_pHead;
  do {
    if (pKVar3 == (KNode *)0x0) {
      return;
    }
    while( true ) {
      nIdx = pKVar3[1]._vptr_KNode;
      pKVar3 = pKVar3->m_pNext;
      if ((::::Npc[(int)nIdx].m_Kind == 1) || (::::Npc[(int)nIdx].m_Kind == 2)) break;
      KNode::Remove(&::::Npc[(int)nIdx].m_Node.super_KNode);
      piVar1 = &::::Npc[(int)nIdx].m_Node.m_Ref;
      *piVar1 = *piVar1 + -1;
      KNpcSet::Remove(&::::NpcSet,(int)nIdx);
      if (pKVar3 == (KNode *)0x0) {
        return;
      }
    }
  } while( true );
}

// ============================================================================
// KSubWorld::LoadMap
// Address : 0x0810a980  |  Size: 3426 bytes
// Symbol  : _ZN9KSubWorld7LoadMapEi
// ============================================================================
/* DWARF original prototype: BOOL LoadMap(KSubWorld * this, int nId) */

BOOL __thiscall KSubWorld::LoadMap(KSubWorld *this,int nId)

{
  undefined4 uVar1;
  int iVar2;
  short sVar3;
  KIniFile *this_00;
  int iVar4;
  BOOL BVar5;
  DWORD DVar6;
  int *piVar7;
  KITEM *pKVar8;
  KWeatherMgr *this_01;
  KItemDropRate *pKVar9;
  uint *puVar10;
  uint *puVar11;
  int iVar12;
  short sVar13;
  uint uVar14;
  uint uVar15;
  int iVar16;
  KRegion *pKVar17;
  KRegion *pKVar18;
  char *pcVar19;
  int local_3e4;
  int local_3e0;
  int local_3dc;
  int local_3d4;
  char local_3d0 [259];
  undefined1 local_2cd;
  char local_2cc [200];
  char local_204 [199];
  undefined1 local_13d;
  KIniFile local_13c;
  CHAR local_e4 [80];
  char local_94 [79];
  undefined1 local_45;
  uint local_44 [8];
  RECT local_24;
  int local_14;
  
                    /* Unresolved local var: KIniFile * mapListIni@[???]
                       Unresolved local var: char[80] szFileName@[???]
                       Unresolved local var: char[32] szKeyName@[???]
                       Unresolved local var: char[80] szPathName@[???]
                       Unresolved local var: int nOldMapNpcCount@[???]
                       Unresolved local var: char[200] szKey@[???]
                       Unresolved local var: char[200] szDropRateFile@[???]
                       Unresolved local var: KIniFile worIni@[???]
                       Unresolved local var: int nIsInDoor@[???]
                       Unresolved local var: RECT sRect@[???]
                       Unresolved local var: int nIdx@[???]
                       Unresolved local var: char[260] szPath@[???]
                       Unresolved local var: int nAddNpcCount@[???] */
  this_00 = gGetMapListIniFile();
  iVar2 = ::::NpcSet.m_UseIdx.m_nCount;
  this->m_SubWorldID = nId;
  this->m_MapTemplateID = nId;
  sprintf((char *)local_44,"%d",nId);
  KIniFile::GetString(this_00,"List",(LPCSTR)local_44,"",local_e4,0x50);
  puVar11 = local_44;
  do {
    puVar10 = puVar11;
    puVar11 = puVar10 + 1;
    uVar14 = *puVar10 + 0xfefefeff & ~*puVar10;
    uVar15 = uVar14 & 0x80808080;
  } while (uVar15 == 0);
  if ((uVar14 & 0x8080) == 0) {
    uVar15 = uVar15 >> 0x10;
    puVar11 = (uint *)((int)puVar10 + 6);
  }
  builtin_strncpy((char *)((int)puVar11 + (-3 - (uint)CARRY1((byte)uVar15,(byte)uVar15))),"_Area",6)
  ;
  KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,0,&this->m_nAreaIndex);
  sprintf((char *)local_44,"%d_NpcSeriesAuto",nId);
  KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,0,&this->m_nNpcAutoSeriesFlag);
  if (this->m_nNpcAutoSeriesFlag == 0) {
    this->m_nNpcAutoSeriesValue[0] = 0;
    this->m_nNpcAutoSeriesValue[1] = 0;
    this->m_nNpcAutoSeriesValue[2] = 0;
    this->m_nNpcAutoSeriesValue[3] = 0;
    this->m_nNpcAutoSeriesValue[4] = 0;
  }
  else {
    sprintf((char *)local_44,"%d_NpcSeriesMetal",nId);
    KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,0x14,this->m_nNpcAutoSeriesValue);
    sprintf((char *)local_44,"%d_NpcSeriesWood",nId);
    KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,0x14,this->m_nNpcAutoSeriesValue + 1);
    sprintf((char *)local_44,"%d_NpcSeriesWater",nId);
    KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,0x14,this->m_nNpcAutoSeriesValue + 2);
    sprintf((char *)local_44,"%d_NpcSeriesFire",nId);
    KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,0x14,this->m_nNpcAutoSeriesValue + 3);
    sprintf((char *)local_44,"%d_NpcSeriesEarth",nId);
    KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,0x14,this->m_nNpcAutoSeriesValue + 4);
    iVar4 = this->m_nNpcAutoSeriesValue[1] + this->m_nNpcAutoSeriesValue[0];
    this->m_nNpcAutoSeriesValue[1] = iVar4;
    iVar4 = iVar4 + this->m_nNpcAutoSeriesValue[2];
    this->m_nNpcAutoSeriesValue[2] = iVar4;
    iVar4 = iVar4 + this->m_nNpcAutoSeriesValue[3];
    this->m_nNpcAutoSeriesValue[4] = this->m_nNpcAutoSeriesValue[4] + iVar4;
    this->m_nNpcAutoSeriesValue[3] = iVar4;
  }
  sprintf((char *)local_44,"%d_NpcAutoLevelFlag",nId);
  KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,0,&this->m_nNpcAutoLevelFlag);
  if (this->m_nNpcAutoLevelFlag == 0) {
    this->m_nNpcAutoLevelMax = 1;
    this->m_nNpcAutoLevelMin = 1;
  }
  else {
    sprintf((char *)local_44,"%d_NpcAutoLevelMax",nId);
    KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,1,&this->m_nNpcAutoLevelMax);
    sprintf((char *)local_44,"%d_NpcAutoLevelMin",nId);
    KIniFile::GetInteger(this_00,"List",(LPCSTR)local_44,1,&this->m_nNpcAutoLevelMin);
    if (((this->m_nNpcAutoLevelMax < 1) || (this->m_nNpcAutoLevelMin < 1)) ||
       (this->m_nNpcAutoLevelMax < this->m_nNpcAutoLevelMin)) {
      printf("MapList.ini error:npc level error!");
      this->m_nNpcAutoLevelMax = 1;
      this->m_nNpcAutoLevelMin = 1;
    }
  }
  ::::g_SubWorldSet.m_nNpcDataPos = 0;
  memset(::::g_SubWorldSet.m_sNpcData,0,0x7e90);
  BVar5 = CheckExportNpcData(this);
  if (BVar5 != 0) {
    KSubWorldSet::ExportMapName(&::::g_SubWorldSet,local_e4);
  }
  sprintf(local_204,"%d_AutoGoldenNpc",nId);
  KIniFile::GetInteger(this_00,"List",local_204,0,(int *)&this->m_dwBossRate);
  sprintf(local_204,"%d_GoldenType",nId);
  KIniFile::GetInteger(this_00,"List",local_204,0,&this->m_nDefaultBossType);
  if (this->m_nDefaultBossType < 0) {
    this->m_nDefaultBossType = 0;
  }
  sprintf(local_204,"%d_GoldenDropRate",nId);
  KIniFile::GetString(this_00,"List",local_204,"",local_2cc,200);
  if (local_2cc[0] == '\0') {
    this->m_pBossDropRate = (KItemDropRate *)0x0;
  }
  else {
    pKVar9 = g_GetItemDropRate(local_2cc);
    this->m_pBossDropRate = pKVar9;
  }
  sprintf(local_204,"%d_NormalDropRate",nId);
  KIniFile::GetString(this_00,"List",local_204,"",local_2cc,200);
  strcpy(this->m_szNormalNpcDropRateFile,local_2cc);
  if (local_2cc[0] == '\0') {
    this->m_pNormalNpcDropRate = (KItemDropRate *)0x0;
  }
  else {
    pKVar9 = g_GetItemDropRate(local_2cc);
    this->m_pNormalNpcDropRate = pKVar9;
  }
  sprintf(local_204,"%d_MapInfo",nId);
  KIniFile::GetString(this_00,"List",local_204,"",this->m_szMapInfoFile,0x104);
  sprintf(local_204,"%d_NewWorldScript",nId);
  pcVar19 = this->m_szNewWorldScript;
  KIniFile::GetString(this_00,"List",local_204,"",pcVar19,0x104);
  if ((this->m_szNewWorldScript[0] != '\0') ||
     (KIniFile::GetString(this_00,"List","Default_NewWorldScript","",pcVar19,0x104),
     this->m_szNewWorldScript[0] != '\0')) {
    DVar6 = g_FileName2Id(pcVar19);
    this->m_dwNewScriptID = DVar6;
  }
  snprintf(local_204,199,"%d_NewWorldParam",nId);
  local_13d = 0;
  this->m_dwStatus = 0;
  BVar5 = KIniFile::GetString(this_00,"List",local_204,"",this->m_szNewWorldParam,200);
  if (BVar5 != 0) {
    LoadStatusList(this,this->m_szNewWorldParam);
  }
  pcVar19 = local_94;
  snprintf(local_204,199,"%d_TeamShare",nId);
  local_13d = 0;
  KIniFile::GetInteger(this_00,"List",local_204,0,&this->m_nTeamShareItemMode);
  sprintf(local_204,"%d_TeamShareRate",nId);
  KIniFile::GetInteger(this_00,"List",local_204,0,&this->m_nTeamShareRate);
  KIniFile::KIniFile(&local_13c);
  snprintf(pcVar19,0x4f,"\\maps\\%s.wor",local_e4);
  local_45 = 0;
                    /* try { // try from 0810afff to 0810b017 has its CatchHandler @ 0810b66e */
  BVar5 = KIniFile::Load(&local_13c,pcVar19);
  if (BVar5 == 0) {
    printf("map [%s] load error!!!!!!!!!!!!!\n",pcVar19);
  }
  else {
    local_14 = 0;
                    /* try { // try from 0810b064 to 0810b13f has its CatchHandler @ 0810b66e */
    KIniFile::GetInteger(&local_13c,"MAIN","IsInDoor",0,&local_14);
    if (local_14 == 0) {
      this_01 = operator_new(100);
                    /* try { // try from 0810b4a7 to 0810b4ab has its CatchHandler @ 0810b6d5 */
      KWeatherMgr::KWeatherMgr(this_01);
      this->m_pWeatherMgr = this_01;
                    /* try { // try from 0810b4c2 to 0810b4e3 has its CatchHandler @ 0810b66e */
      KWeatherMgr::InitFromIni(this_01,&local_13c);
    }
    pcVar19 = "MAIN";
    KIniFile::GetRect(&local_13c,"MAIN","rect",&local_24);
    this->m_nCellWidth = 0x20;
    this->m_nRegionBeginX = local_24.left;
    this->m_nCellHeight = 0x20;
    this->m_nRegionBeginY = local_24.top;
    this->m_nWorldRegionWidth = (local_24.right + 1) - local_24.left;
    iVar4 = (local_24.bottom + 1) - local_24.top;
    this->m_nWorldRegionHeight = iVar4;
    iVar4 = iVar4 * this->m_nWorldRegionWidth;
    this->m_nTotalRegion = iVar4;
    if (((0 < iVar4) && (0 < this->m_nWorldRegionWidth)) && (0 < this->m_nWorldRegionHeight)) {
      pKVar18 = this->m_Region;
      if (pKVar18 != (KRegion *)0x0) {
        pKVar17 = pKVar18 + *(int *)(pKVar18[-1].m_pObjRef + 0x1fc);
        while (pKVar18 != pKVar17) {
          pKVar17 = pKVar17 + -1;
          KRegion::~KRegion(pKVar17,(int)pcVar19);
          pKVar18 = this->m_Region;
        }
        operator_delete__(pKVar18[-1].m_pObjRef + 0x1fc);
      }
      iVar4 = this->m_nTotalRegion;
      piVar7 = operator_new__(iVar4 * 0xcc4 + 4);
      *piVar7 = iVar4;
      if (iVar4 != 0) {
        iVar4 = iVar4 + -2;
        pKVar18 = (KRegion *)(piVar7 + 1);
        do {
                    /* try { // try from 0810b16e to 0810b172 has its CatchHandler @ 0810b686 */
          KRegion::KRegion(pKVar18);
          pKVar18 = pKVar18 + 1;
          iVar4 = iVar4 + -1;
        } while (iVar4 != -2);
      }
      this->m_Region = (KRegion *)(piVar7 + 1);
      pKVar8 = (this->m_cRegionSet).m_pItems;
      if (pKVar8 != (KITEM *)0x0) {
        operator_delete__(pKVar8);
        (this->m_cRegionSet).m_pItems = (KITEM *)0x0;
      }
      (this->m_cRegionSet).m_nMaxCount = 0;
      (this->m_cRegionSet).m_nCount = 0;
      (this->m_cRegionSet).m_pHead = (KITEM *)0x0;
      iVar4 = this->m_nTotalRegion;
                    /* try { // try from 0810b1d7 to 0810b4a1 has its CatchHandler @ 0810b66e */
      pKVar8 = operator_new__(iVar4 * 0xc);
                    /* Unresolved local var: int i@[???] */
      (this->m_cRegionSet).m_pItems = pKVar8;
      if (0 < iVar4) {
        iVar12 = 0;
        iVar16 = 0;
        do {
          pKVar8 = (this->m_cRegionSet).m_pItems;
          iVar12 = iVar12 + 1;
          *(undefined4 *)((int)&pKVar8->nIndex + iVar16) = 0xffffffff;
          *(undefined4 *)((int)&pKVar8->pPrev + iVar16) = 0;
          *(undefined4 *)((int)&((this->m_cRegionSet).m_pItems)->pNext + iVar16) = 0;
          iVar16 = iVar16 + 0xc;
        } while (iVar12 != iVar4);
      }
      (this->m_cRegionSet).m_nMaxCount = iVar4;
                    /* Unresolved local var: int nY@[???] */
      (this->m_cRegionSet).m_nCount = 0;
      (this->m_cRegionSet).m_pHead = (KITEM *)0x0;
      local_3e4 = 0;
      local_3e0 = 0;
      if (0 < this->m_nWorldRegionHeight) {
        do {
                    /* Unresolved local var: int nX@[???] */
          if (0 < this->m_nWorldRegionWidth) {
            local_3d4 = local_3e4 * 0xcc4;
            local_3dc = 0;
LAB_0810b270:
            BVar5 = KRegion::Load((KRegion *)
                                  ((int)this->m_Region->m_nConnectRegion + local_3d4 + -0x38),this,
                                  local_3dc + this->m_nRegionBeginX,
                                  local_3e0 + this->m_nRegionBeginY);
            if (BVar5 == 0) {
              pKVar18 = this->m_Region;
            }
            else {
              KRegion::Init((KRegion *)((int)this->m_Region->m_nConnectRegion + local_3d4 + -0x38));
              pKVar18 = this->m_Region;
              *(int *)((int)pKVar18->m_nConnectRegion + local_3d4 + -0x38) = local_3e4;
            }
            iVar4 = 0;
            do {
              pKVar17 = this->m_Region;
              uVar1 = *(undefined4 *)((int)pKVar17->m_nConRegionID + iVar4 * 4 + local_3d4);
              sVar13 = (short)((uint)uVar1 >> 0x10) - (short)this->m_nRegionBeginY;
              sVar3 = (short)uVar1 - (short)this->m_nRegionBeginX;
              if ((sVar3 < 0) || (sVar13 < 0)) {
LAB_0810b32f:
                *(undefined4 *)((int)pKVar17->m_nConnectRegion + iVar4 * 4 + local_3d4) = 0xffffffff
                ;
                *(undefined4 *)((int)pKVar18->m_pConRegion + local_3d4 + iVar4 * 4) = 0;
              }
              else {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: short nTmpX@[???]
                       Unresolved local var: short nTmpY@[???]
                       Unresolved local var: int nConIdx@[???] */
                if ((this->m_nWorldRegionWidth <= (int)sVar3) ||
                   (this->m_nWorldRegionHeight <= (int)sVar13)) goto LAB_0810b32f;
                iVar12 = (int)sVar13 * this->m_nWorldRegionWidth + (int)sVar3;
                *(int *)((int)pKVar17->m_nConnectRegion + iVar4 * 4 + local_3d4) = iVar12;
                *(KRegion **)((int)pKVar18->m_pConRegion + local_3d4 + iVar4 * 4) = pKVar18 + iVar12
                ;
              }
              if (iVar4 == 7) goto LAB_0810b350;
              iVar4 = iVar4 + 1;
              pKVar18 = this->m_Region;
            } while( true );
          }
LAB_0810b37a:
          local_3e0 = local_3e0 + 1;
        } while (local_3e0 < this->m_nWorldRegionHeight);
      }
      snprintf(local_3d0,0x103,"\\maps\\%s",local_e4);
                    /* Unresolved local var: int nY@[???] */
      local_2cd = 0;
      if (0 < this->m_nWorldRegionHeight) {
        iVar12 = 0;
        iVar4 = this->m_nWorldRegionWidth;
        do {
          iVar16 = 0;
                    /* Unresolved local var: int nX@[???] */
          if (0 < iVar4) {
            do {
              KRegion::LoadObject(this->m_Region + iVar4 * iVar12 + iVar16,local_3d0,this->m_nIndex,
                                  iVar16 + this->m_nRegionBeginX,iVar12 + this->m_nRegionBeginY);
              iVar16 = iVar16 + 1;
              iVar4 = this->m_nWorldRegionWidth;
            } while (iVar16 < iVar4);
          }
          iVar12 = iVar12 + 1;
        } while (iVar12 < this->m_nWorldRegionHeight);
      }
      printf("[%d] Map was Loaded, NpcCount = %d \n",nId,::::NpcSet.m_UseIdx.m_nCount - iVar2);
      BVar5 = 1;
      this->m_dwCurrentTime = ::::g_SubWorldSet.m_dwCurrentTime;
      goto LAB_0810b01a;
    }
  }
  nId = (int)pcVar19;
  BVar5 = 0;
LAB_0810b01a:
  KIniFile::~KIniFile(&local_13c,nId);
  return BVar5;
LAB_0810b350:
  local_3dc = local_3dc + 1;
  local_3e4 = local_3e4 + 1;
  local_3d4 = local_3d4 + 0xcc4;
  if (this->m_nWorldRegionWidth <= local_3dc) goto LAB_0810b37a;
  goto LAB_0810b270;
}

// ============================================================================
// KSubWorld::LoadTemplateMap
// Address : 0x0810b6f0  |  Size: 47 bytes
// Symbol  : _ZN9KSubWorld15LoadTemplateMapEii
// ============================================================================
/* DWARF original prototype: BOOL LoadTemplateMap(KSubWorld * this, int nTemplateIdx, int nMapID) */

BOOL __thiscall KSubWorld::LoadTemplateMap(KSubWorld *this,int nTemplateIdx,int nMapID)

{
  BOOL BVar1;
  
  BVar1 = LoadMap(this,nTemplateIdx);
  if (BVar1 != 0) {
    this->m_SubWorldID = nMapID;
  }
  return (uint)(BVar1 != 0);
}

// ============================================================================
// KSubWorld::ObjChangeRegion
// Address : 0x0810b720  |  Size: 266 bytes
// Symbol  : _ZN9KSubWorld15ObjChangeRegionEiii
// ============================================================================
/* DWARF original prototype: void ObjChangeRegion(KSubWorld * this, int nSrcRnidx, int nDesRnIdx,
   int nIdx) */

void __thiscall KSubWorld::ObjChangeRegion(KSubWorld *this,int nSrcRnidx,int nDesRnIdx,int nIdx)

{
  KRegion *pKVar1;
  KNode *this_00;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  if (nDesRnIdx == -1) {
    KRegion::RemoveObj(::::SubWorld[::::Object[nIdx].m_nSubWorldID].m_Region + nSrcRnidx,nIdx);
    return;
  }
  if (nSrcRnidx == -1) {
    KRegion::AddObj(this->m_Region + nDesRnIdx,nIdx);
    return;
  }
  this_00 = KRegion::GetObjNode(this->m_Region + nSrcRnidx,nIdx);
  if (this_00 == (KNode *)0x0) {
    return;
  }
  KNode::Remove(this_00);
  pKVar1 = this->m_Region;
  if (this_00->m_pList != (KList *)0x0) {
    KList::Remove(this_00->m_pList,this_00->m_pPrev,this_00->m_pNext,this_00);
  }
  KList::Insert(&pKVar1[nDesRnIdx].m_ObjList,pKVar1[nDesRnIdx].m_ObjList.m_pTail,(KNode *)0x0,
                this_00);
  return;
}

// ============================================================================
// KSubWorld::ProcessMsg
// Address : 0x0810b830  |  Size: 569 bytes
// Symbol  : _ZN9KSubWorld10ProcessMsgEP13KWorldMsgNode
// ============================================================================
/* DWARF original prototype: void ProcessMsg(KSubWorld * this, KWorldMsgNode * pMsg) */

void __thiscall KSubWorld::ProcessMsg(KSubWorld *this,KWorldMsgNode *pMsg)

{
  uint uVar1;
  int iVar2;
  int iVar3;
  KNpc *pKVar4;
  int iVar5;
  KObj *pKVar6;
  char local_90 [128];
  
  uVar1 = pMsg->m_dwMsgType;
  if (uVar1 == 0x7d2) {
    ObjChangeRegion(this,pMsg->m_nParam[0],pMsg->m_nParam[1],pMsg->m_nParam[2]);
  }
  else if (uVar1 < 0x7d3) {
    if (uVar1 == 0x3e9) {
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: DWORD dwID@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nRegion@[???] */
      iVar5 = pMsg->m_nParam[0];
      pKVar4 = ::::Npc + iVar5;
      iVar2 = pKVar4->m_SubWorldIndex;
      iVar3 = pKVar4->m_RegionIndex;
      if (pKVar4->m_dwID == pMsg->m_nParam[1]) {
        if ((-1 < iVar2) && (-1 < iVar3)) {
          KRegion::RemoveNpc(::::SubWorld[iVar2].m_Region + iVar3,::::SubWorld + iVar2,iVar5);
          KRegion::DecRef(::::SubWorld[iVar2].m_Region + iVar3,::::Npc[iVar5].m_MapX,
                          ::::Npc[iVar5].m_MapY,obj_npc);
        }
        KNpcSet::Remove(&::::NpcSet,iVar5);
      }
      else {
                    /* Unresolved local var: char[128] szStr@[???] */
        sprintf(local_90,"in %d: NpcIndex(%d) remove twice\n",::::g_SubWorldSet.m_nLoopRate,iVar5);
        KSG_LogFile::puts(&::::g_ScriptLogFile,local_90);
      }
    }
    else if (uVar1 == 0x7d1) {
                    /* Unresolved local var: KObj * pObj@[???] */
      iVar5 = pMsg->m_nParam[0];
      pKVar6 = ::::Object + iVar5;
      if (pKVar6->m_nID != -1) {
        if (-1 < pKVar6->m_nSubWorldID) {
          KRegion::RemoveObj(::::SubWorld[pKVar6->m_nSubWorldID].m_Region + pKVar6->m_nRegionIdx,
                             iVar5);
          iVar5 = pMsg->m_nParam[0];
        }
        KObjSet::Remove(&::::ObjSet,iVar5);
      }
    }
  }
  else if (uVar1 == 0xfa1) {
    iVar5 = pMsg->m_nParam[0];
    KRegion::RemoveMissle
              (::::SubWorld[::::Missle[iVar5].super_KMissleDataStruct.m_nSubWorldId].m_Region +
               ::::Missle[iVar5].super_KMissleDataStruct.m_nRegionId,iVar5);
    KMissleSet::Remove(&::::MissleSet,pMsg->m_nParam[0]);
  }
  else if (uVar1 == 0xfa2) {
    MissleChangeRegion(this,pMsg->m_nParam[0],pMsg->m_nParam[1],pMsg->m_nParam[2]);
  }
  return;
}

// ============================================================================
// KSubWorld::ActivateRegions
// Address : 0x0810ba70  |  Size: 193 bytes
// Symbol  : _ZN9KSubWorld15ActivateRegionsEv
// ============================================================================
/* DWARF original prototype: void ActivateRegions(KSubWorld * this) */

void __thiscall KSubWorld::ActivateRegions(KSubWorld *this)

{
  __normal_iterator<int*,std::vector<int,_std::allocator<int>_>_> __position;
  int iVar1;
  KITEM *pKVar2;
  int *piVar3;
  int nRegion;
  
  pKVar2 = (this->m_cRegionSet).m_pHead;
  if (pKVar2 != (KITEM *)0x0) {
    nRegion = pKVar2->nIndex;
                    /* Unresolved local var:
                       __normal_iterator<const_int*,std::vector<int,_std::allocator<int>_>_>
                       it@[???] */
    (this->m_vecActiveRegion).super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish =
         (this->m_vecActiveRegion).super__Vector_base<int,std::allocator<int>_>._M_impl._M_start;
    while( true ) {
      __position._M_current =
           (this->m_vecActiveRegion).super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish;
      if (__position._M_current ==
          (this->m_vecActiveRegion).super__Vector_base<int,std::allocator<int>_>._M_impl.
          _M_end_of_storage) {
        std::vector<int,std::allocator<int>_>::_M_insert_aux
                  (&this->m_vecActiveRegion,__position,&nRegion);
      }
      else {
        if (__position._M_current != (int *)0x0) {
          *__position._M_current = nRegion;
        }
        (this->m_vecActiveRegion).super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish =
             __position._M_current + 1;
                    /* Unresolved local var: KITEM * pItem@[???] */
      }
      if ((((nRegion < 0) || ((this->m_cRegionSet).m_nMaxCount <= nRegion)) ||
          (pKVar2 = (this->m_cRegionSet).m_pItems + nRegion, pKVar2->nIndex < 0)) ||
         (pKVar2 = pKVar2->pNext, pKVar2 == (KITEM *)0x0)) break;
      nRegion = pKVar2->nIndex;
    }
    piVar3 = (this->m_vecActiveRegion).super__Vector_base<int,std::allocator<int>_>._M_impl._M_start
    ;
    if ((this->m_vecActiveRegion).super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish !=
        piVar3) {
      do {
        iVar1 = *piVar3;
        piVar3 = piVar3 + 1;
        KRegion::Activate(this->m_Region + iVar1);
      } while ((this->m_vecActiveRegion).super__Vector_base<int,std::allocator<int>_>._M_impl.
               _M_finish != piVar3);
    }
  }
  return;
}

// ============================================================================
// KSubWorld::Activate
// Address : 0x0810bb40  |  Size: 500 bytes
// Symbol  : _ZN9KSubWorld8ActivateEv
// ============================================================================
/* DWARF original prototype: void Activate(KSubWorld * this) */

void __thiscall KSubWorld::Activate(KSubWorld *this)

{
  size_t sVar1;
  size_t sVar2;
  KLinkNode *pKVar3;
  BOOL (*paBVar4) [10];
  int iVar5;
  int iVar6;
  KNode *pKVar7;
  KMsgInfo *local_24;
  undefined1 local_12;
  undefined1 local_11;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  if (this->m_SubWorldID != -1) {
    local_24 = &this->m_MsgInfo;
    iVar5 = (this->m_MsgInfo).m_bNewListIndex;
    this->m_dwCurrentTime = this->m_dwCurrentTime + 1;
    paBVar4 = (this->m_MsgInfo).m_bRecordMsg + 1;
    if (iVar5 == 0) {
      paBVar4 = (this->m_MsgInfo).m_bRecordMsg;
    }
    (*paBVar4)[0] = 0;
    ActivateRegions(this);
    pKVar7 = (this->m_NoneRegionNpcList).m_pHead;
    if (pKVar7 != (KNode *)0x0) {
      do {
        KNpc::Activate(::::Npc + (int)pKVar7[1]._vptr_KNode);
        pKVar7 = pKVar7->m_pNext;
      } while (pKVar7 != (KNode *)0x0);
    }
                    /* Unresolved local var: int nWeather@[???] */
    if ((this->m_pWeatherMgr != (KWeatherMgr *)0x0) &&
       (iVar5 = KWeatherMgr::Activate(this->m_pWeatherMgr), iVar5 != this->m_nWeather)) {
                    /* Unresolved local var: SYNC_WEATHER weatherMsg@[???] */
      this->m_nWeather = iVar5;
      local_11 = (undefined1)iVar5;
      local_12 = 0x8f;
      BroadCast(this,&local_12,2);
    }
                    /* Unresolved local var: ulong ulActiveCount@[???]
                       Unresolved local var: int nIdx@[???] */
    sVar1 = (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_ulTotalSize;
    sVar2 = (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_ulFreeSize;
                    /* Unresolved local var: ulong i@[???] */
    if (((sVar1 != sVar2) &&
        (0 < (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.m_nSize)) &&
       (pKVar3 = (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.pNode,
       pKVar3 != (KLinkNode *)0x0)) {
      iVar5 = pKVar3->nNext;
      iVar6 = 0;
      if (iVar5 != 0) {
        while( true ) {
          iVar6 = iVar6 + 1;
          KMission::Activate((this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_Data +
                             iVar5);
          if ((iVar6 == sVar1 - sVar2) || (iVar5 < 0)) break;
          if (((this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.m_nSize <=
               iVar5) ||
             ((pKVar3 = (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.pNode
              , pKVar3 == (KLinkNode *)0x0 || (iVar5 = pKVar3[iVar5].nNext, iVar5 == 0)))) break;
        }
      }
    }
    if ((this->m_MsgInfo).m_bNewListIndex == 0) {
      local_24 = (KMsgInfo *)&(this->m_MsgInfo).field_0xa5c4;
    }
                    /* Unresolved local var: int nIdx@[???] */
    if ((0 < *(int *)&local_24->field_0xa5c0) && (*(int *)&local_24->field_0xa5b8 != 0)) {
      for (iVar5 = *(int *)(*(int *)&local_24->field_0xa5b8 + 4); iVar5 != 0;
          iVar5 = *(int *)(iVar5 + 4)) {
        KLinkArray::Remove((KLinkArray *)&local_24->field_0xa5b8,iVar5);
        KLinkArray::Insert((KLinkArray *)&local_24->field_0xa5ac,iVar5);
        if ((*(int *)&local_24->field_0xa5c0 < 1) ||
           (iVar5 = *(int *)&local_24->field_0xa5b8, iVar5 == 0)) break;
      }
    }
    *(undefined4 *)&local_24->field_0x8 = 199;
    if ((this->m_MsgInfo).m_bNewListIndex == 0) {
      paBVar4 = (this->m_MsgInfo).m_bRecordMsg + 1;
    }
    else {
      paBVar4 = (this->m_MsgInfo).m_bRecordMsg;
    }
    for (iVar5 = 10; iVar5 != 0; iVar5 = iVar5 + -1) {
      (*paBVar4)[0] = 0;
      paBVar4 = (BOOL (*) [10])(*paBVar4 + 1);
    }
    (this->m_MsgInfo).m_bNewListIndex = (uint)((this->m_MsgInfo).m_bNewListIndex == 0);
  }
  return;
}

// ============================================================================
// KSubWorld::MessageLoop
// Address : 0x0810bd40  |  Size: 99 bytes
// Symbol  : _ZN9KSubWorld11MessageLoopEv
// ============================================================================
/* DWARF original prototype: void MessageLoop(KSubWorld * this) */

void __thiscall KSubWorld::MessageLoop(KSubWorld *this)

{
  BOOL BVar1;
  KWorldMsgNode local_30;
  
                    /* Unresolved local var: KWorldMsgNode Msg@[???] */
  local_30.super_KNode.m_pNext = (KNode *)0x0;
  local_30.super_KNode.m_pPrev = (KNode *)0x0;
  local_30.super_KNode.m_pList = (KList *)0x0;
  local_30.super_KNode._vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
  while( true ) {
    BVar1 = KWorldMsg::Get(&this->m_WorldMessage,&local_30);
    if (BVar1 == 0) break;
                    /* try { // try from 0810bd77 to 0810bd87 has its CatchHandler @ 0810bd94 */
    ProcessMsg(this,&local_30);
  }
  return;
}

// ============================================================================
// KSubWorld::Copy
// Address : 0x0810bdb0  |  Size: 3782 bytes
// Symbol  : _ZN9KSubWorld4CopyERKS_
// ============================================================================
/* DWARF original prototype: void Copy(KSubWorld * this, KSubWorld * obj) */

void __thiscall KSubWorld::Copy(KSubWorld *this,KSubWorld *obj)

{
  KITEM *pKVar1;
  undefined4 uVar2;
  undefined3 uVar3;
  short sVar4;
  int *piVar5;
  KWeatherMgr *__dest;
  KMission *pKVar6;
  undefined1 *puVar7;
  short sVar8;
  KRegion *pKVar9;
  KRegion *pKVar10;
  _Rb_tree<int,std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>,std::_Select1st<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>,std::less<int>,std::allocator<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>_>
  *this_00;
  int iVar11;
  int iVar12;
  _Rb_tree<int,std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>,std::_Select1st<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>,std::less<int>,std::allocator<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>_>
  *__x;
  KMsgInfo *pKVar13;
  undefined1 *puVar14;
  int in_stack_ffffff98;
  int local_48;
  int local_44;
  int local_40;
  int local_24;
  int local_20;
  int local_1c;
  KMission *local_18;
  KMission *local_14;
  
                    /* Unresolved local var: int nIdx@[???] */
  pKVar9 = this->m_Region;
  if (pKVar9 != (KRegion *)0x0) {
    pKVar10 = pKVar9 + *(int *)(pKVar9[-1].m_pObjRef + 0x1fc);
    if (pKVar9 != pKVar10) {
      do {
        pKVar10 = pKVar10 + -1;
        KRegion::~KRegion(pKVar10,in_stack_ffffff98);
        pKVar9 = this->m_Region;
      } while (pKVar9 != pKVar10);
    }
    operator_delete__(pKVar9[-1].m_pObjRef + 0x1fc);
  }
  if (this->m_pWeatherMgr != (KWeatherMgr *)0x0) {
    operator_delete(this->m_pWeatherMgr);
  }
  __x = (_Rb_tree<int,std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>,std::_Select1st<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>,std::less<int>,std::allocator<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>_>
         *)(obj->_vptr_KSubWorld[-3] + -0x54 +
           (int)&(obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>);
  this_00 = (_Rb_tree<int,std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>,std::_Select1st<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>,std::less<int>,std::allocator<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>_>
             *)(this->_vptr_KSubWorld[-3] + -0x54 +
               (int)&(this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>);
  std::
  _Rb_tree<int,std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>,std::_Select1st<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>,std::less<int>,std::allocator<std::pair<const_int,_std::map<KObserver*,_int,_std::less<KObserver*>,_std::allocator<std::pair<KObserver*_const,_int>_>_>_>_>_>
  ::operator=(this_00,__x);
  uVar3 = *(undefined3 *)&__x[1]._M_impl.field_0x1;
  this_00[1]._M_impl._M_key_compare =
       (less<int>)__x[1]._M_impl._M_key_compare.super_binary_function<int,int,bool>;
  *(undefined3 *)&this_00[1]._M_impl.field_0x1 = uVar3;
  std::string::assign((string *)&this->m_strSubWorldName);
  this->m_nIndex = obj->m_nIndex;
  this->m_SubWorldID = obj->m_SubWorldID;
  this->m_MapTemplateID = obj->m_MapTemplateID;
  this->m_Region = obj->m_Region;
  this->m_nWorldRegionWidth = obj->m_nWorldRegionWidth;
  this->m_nWorldRegionHeight = obj->m_nWorldRegionHeight;
  this->m_nTotalRegion = obj->m_nTotalRegion;
  this->m_nCellWidth = obj->m_nCellWidth;
  this->m_nCellHeight = obj->m_nCellHeight;
  this->m_nRegionBeginX = obj->m_nRegionBeginX;
  this->m_nRegionBeginY = obj->m_nRegionBeginY;
  this->m_nWeather = obj->m_nWeather;
  this->m_dwCurrentTime = obj->m_dwCurrentTime;
  (this->m_WorldMessage).m_LocalMsgQueue.m_pHead = (obj->m_WorldMessage).m_LocalMsgQueue.m_pHead;
  (this->m_WorldMessage).m_LocalMsgQueue.m_pTail = (obj->m_WorldMessage).m_LocalMsgQueue.m_pTail;
  (this->m_WorldMessage).m_LocalMsgQueue.m_nCount = (obj->m_WorldMessage).m_LocalMsgQueue.m_nCount;
  local_1c = 0;
  (this->m_NoneRegionNpcList).m_pHead = (obj->m_NoneRegionNpcList).m_pHead;
  pKVar6 = (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_Data;
  (this->m_NoneRegionNpcList).m_pTail = (obj->m_NoneRegionNpcList).m_pTail;
  (this->m_NoneRegionNpcList).m_nCount = (obj->m_NoneRegionNpcList).m_nCount;
  (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_ulTotalSize =
       (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_ulTotalSize;
  (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_ulFreeSize =
       (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_ulFreeSize;
  local_18 = (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_Data;
  local_14 = pKVar6;
  while( true ) {
    iVar11 = 0;
    memcpy(local_18,local_14,400);
    local_18->m_ulMissionId = local_14->m_ulMissionId;
    local_18->m_pOwner = local_14->m_pOwner;
    (local_18->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_ulTotalSize =
         (local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_ulTotalSize;
    (local_18->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_ulFreeSize =
         (local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_ulFreeSize;
    puVar7 = &(local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.field_0xc;
    puVar14 = &(local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.field_0x20;
    do {
      *(undefined4 *)((local_18->m_cTimerTaskSet).m_szScriptFile + iVar11 + -0x50) =
           *(undefined4 *)(puVar7 + 4);
      *(undefined4 *)((local_18->m_cTimerTaskSet).m_szScriptFile + iVar11 + -0x4c) =
           *(undefined4 *)(puVar7 + 8);
      *(undefined4 *)((local_18->m_cTimerTaskSet).m_szScriptFile + iVar11 + -0x48) =
           *(undefined4 *)(puVar7 + 0xc);
      *(undefined4 *)((local_18->m_cTimerTaskSet).m_szScriptFile + iVar11 + -0x44) =
           *(undefined4 *)(puVar7 + 0x10);
      iVar11 = iVar11 + 0x14;
      puVar7 = puVar14;
      puVar14 = puVar14 + 0x14;
    } while (iVar11 != 0x3c);
    (local_18->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_FreeIdx.pNode =
         (local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_FreeIdx.pNode;
    (local_18->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_FreeIdx.m_nCount =
         (local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_FreeIdx.m_nCount;
    (local_18->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_FreeIdx.m_nSize =
         (local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_FreeIdx.m_nSize;
    (local_18->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_UseIdx.pNode =
         (local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_UseIdx.pNode;
    (local_18->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_UseIdx.m_nCount =
         (local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_UseIdx.m_nCount;
    (local_18->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_UseIdx.m_nSize =
         (local_14->m_cTimerTaskSet).super_KLinkArrayTemplate<KTimerTaskFun,3u>.m_UseIdx.m_nSize;
    memcpy((local_18->m_cTimerTaskSet).m_szScriptFile,(local_14->m_cTimerTaskSet).m_szScriptFile,
           0x104);
    (local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_ulTotalSize =
         (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.
         m_ulTotalSize;
    (local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_ulFreeSize =
         (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_ulFreeSize
    ;
    memcpy((local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_Data,
           (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_Data,
           0x7080);
    (local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_FreeIdx.pNode =
         (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_FreeIdx.
         pNode;
    (local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_FreeIdx.
    m_nCount = (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.
               m_FreeIdx.m_nCount;
    (local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_FreeIdx.m_nSize
         = (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_FreeIdx.
           m_nSize;
    (local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_UseIdx.pNode =
         (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_UseIdx.
         pNode;
    (local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_UseIdx.m_nCount
         = (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_UseIdx.
           m_nCount;
    (local_18->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_UseIdx.m_nSize
         = (local_14->m_MissionPlayer).super_KLinkArrayTemplate<TMissionPlayerInfo,1200u>.m_UseIdx.
           m_nSize;
    if (local_1c + 0x73a0 == 0x48440) break;
    local_14 = (KMission *)((int)pKVar6[1].m_MissionValue + local_1c);
    local_1c = local_1c + 0x73a0;
    local_18 = local_18 + 1;
  }
  (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_FreeIdx.pNode =
       (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_FreeIdx.pNode;
  (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_FreeIdx.m_nCount =
       (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_FreeIdx.m_nCount;
  (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_FreeIdx.m_nSize =
       (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_FreeIdx.m_nSize;
  (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.pNode =
       (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.pNode;
  (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.m_nCount =
       (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.m_nCount;
  (this->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.m_nSize =
       (obj->m_MissionArray).super_KLinkArrayTemplate<KMission,10u>.m_UseIdx.m_nSize;
  memcpy((this->m_MissionArray).m_MissionValue,(obj->m_MissionArray).m_MissionValue,400);
  memcpy((this->m_MissionArray).m_szMissionString,(obj->m_MissionArray).m_szMissionString,20000);
  memcpy(&(this->m_MissionArray).m_Battle,&(obj->m_MissionArray).m_Battle,0x104);
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[1] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[1];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[2] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[2];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[3] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[3];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[4] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[4];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[5] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[5];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[6] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[6];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[7] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[7];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[8] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[8];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[9] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[9];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[10] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[10];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0xb] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0xb];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0xc] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0xc];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0xd] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0xd];
  (this->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0xe] =
       (obj->m_MissionArray).m_Battle.m_BattleGameData.m_BattleValue[0xe];
  memcpy((this->m_MissionArray).m_Battle.m_LadderTab,(obj->m_MissionArray).m_Battle.m_LadderTab,
         0xa78);
  memcpy((this->m_MissionArray).m_Battle.m_TopItemTab,(obj->m_MissionArray).m_Battle.m_TopItemTab,
         0x180);
  *(undefined4 *)(this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard =
       *(undefined4 *)(obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard;
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 4) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 4);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 8) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 8);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0xc) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0xc);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x10) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x10);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x14) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x14);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x18) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x18);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x1c) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x1c);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x20) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x20);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x24) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x24);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x28) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x28);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x2c) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x2c);
  *(undefined2 *)((this->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x30) =
       *(undefined2 *)((obj->m_MissionArray).m_Battle.m_bNeedViewInTheBoard + 0x30);
  memcpy((this->m_MissionArray).m_Battle.m_nBonus,(obj->m_MissionArray).m_Battle.m_nBonus,400);
  (this->m_MissionArray).m_Battle.m_nNeedViewCount = (obj->m_MissionArray).m_Battle.m_nNeedViewCount
  ;
  memcpy((this->m_MissionArray).m_Battle.m_TopPlayerInfo,
         (obj->m_MissionArray).m_Battle.m_TopPlayerInfo,0x960);
  *(undefined4 *)(this->m_MissionArray).m_Battle.m_szBattleName =
       *(undefined4 *)(obj->m_MissionArray).m_Battle.m_szBattleName;
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleName + 4) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleName + 4);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleName + 8) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleName + 8);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleName + 0xc) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleName + 0xc);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleName + 0x10) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleName + 0x10);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleName + 0x14) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleName + 0x14);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleName + 0x18) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleName + 0x18);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleName + 0x1c) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleName + 0x1c);
  *(undefined4 *)(this->m_MissionArray).m_Battle.m_szBattleLevel =
       *(undefined4 *)(obj->m_MissionArray).m_Battle.m_szBattleLevel;
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleLevel + 4) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleLevel + 4);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleLevel + 8) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleLevel + 8);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleLevel + 0xc) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleLevel + 0xc);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleLevel + 0x10) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleLevel + 0x10);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleLevel + 0x14) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleLevel + 0x14);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleLevel + 0x18) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleLevel + 0x18);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szBattleLevel + 0x1c) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szBattleLevel + 0x1c);
  *(undefined4 *)(this->m_MissionArray).m_Battle.m_szMissionName =
       *(undefined4 *)(obj->m_MissionArray).m_Battle.m_szMissionName;
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMissionName + 4) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMissionName + 4);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMissionName + 8) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMissionName + 8);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMissionName + 0xc) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMissionName + 0xc);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMissionName + 0x10) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMissionName + 0x10);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMissionName + 0x14) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMissionName + 0x14);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMissionName + 0x18) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMissionName + 0x18);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMissionName + 0x1c) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMissionName + 0x1c);
  memcpy((this->m_MissionArray).m_Battle.m_szMissionDesc,
         (obj->m_MissionArray).m_Battle.m_szMissionDesc,500);
  *(undefined4 *)(this->m_MissionArray).m_Battle.m_szMapName =
       *(undefined4 *)(obj->m_MissionArray).m_Battle.m_szMapName;
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 4) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 4);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 8) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 8);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0xc) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0xc);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x10) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x10);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x14) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x14);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x18) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x18);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x1c) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x1c);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x20) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x20);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x24) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x24);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x28) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x28);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x2c) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x2c);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x30) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x30);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x34) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x34);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x38) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x38);
  *(undefined4 *)((this->m_MissionArray).m_Battle.m_szMapName + 0x3c) =
       *(undefined4 *)((obj->m_MissionArray).m_Battle.m_szMapName + 0x3c);
  std::
  vector<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::allocator<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
  ::operator=(&(this->m_MissionArray).m_Battle.m_vstrRuleData,
              &(obj->m_MissionArray).m_Battle.m_vstrRuleData);
  this->m_nIndexInUniverse = obj->m_nIndexInUniverse;
  memcpy(&this->m_cMapBossInfo,&obj->m_cMapBossInfo,0x50);
  this->m_pWeatherMgr = obj->m_pWeatherMgr;
  this->m_nAreaIndex = obj->m_nAreaIndex;
  memcpy(this->m_szMapInfoFile,obj->m_szMapInfoFile,0x104);
  memcpy(this->m_szNewWorldScript,obj->m_szNewWorldScript,0x104);
  memcpy(this->m_szNewWorldParam,obj->m_szNewWorldParam,200);
  local_20 = 0;
  this->m_dwNewScriptID = obj->m_dwNewScriptID;
  this->m_nTeamShareItemMode = obj->m_nTeamShareItemMode;
  this->m_nTeamShareRate = obj->m_nTeamShareRate;
  pKVar13 = &obj->m_MsgInfo;
  do {
    *(undefined4 *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x84a) + 8 + local_20) =
         *(undefined4 *)&pKVar13->field_0x4;
    *(undefined4 *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x84a) + 0xc + local_20) =
         *(undefined4 *)&pKVar13->field_0x8;
    memcpy((void *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x84a) + 0x10 + local_20),
           &pKVar13->field_0xc,0xa5a0);
    iVar11 = local_20 + 0xa5c4;
    *(undefined4 *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x426) + local_20 + 0x10) =
         *(undefined4 *)&pKVar13->field_0xa5ac;
    *(undefined4 *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x426) + local_20 + 0x14) =
         *(undefined4 *)&pKVar13->field_0xa5b0;
    *(undefined4 *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x426) + local_20 + 0x18) =
         *(undefined4 *)&pKVar13->field_0xa5b4;
    *(undefined4 *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x426) + local_20 + 0x1c) =
         *(undefined4 *)&pKVar13->field_0xa5b8;
    *(undefined4 *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x426) + local_20 + 0x20) =
         *(undefined4 *)&pKVar13->field_0xa5bc;
    *(undefined4 *)((int)((this->m_MsgInfo).m_bRecordMsg + -0x426) + local_20 + 0x24) =
         *(undefined4 *)&pKVar13->field_0xa5c0;
    pKVar13 = (KMsgInfo *)&pKVar13->field_0xa5c4;
    local_20 = iVar11;
  } while (iVar11 != 0x14b88);
  (this->m_MsgInfo).m_bNewListIndex = (obj->m_MsgInfo).m_bNewListIndex;
  memcpy((this->m_MsgInfo).m_bRecordMsg,(obj->m_MsgInfo).m_bRecordMsg,0x50);
  this->m_dwBossRate = obj->m_dwBossRate;
  this->m_pBossDropRate = obj->m_pBossDropRate;
  this->m_nDefaultBossType = obj->m_nDefaultBossType;
  this->m_pNormalNpcDropRate = obj->m_pNormalNpcDropRate;
  memcpy(this->m_szNormalNpcDropRateFile,obj->m_szNormalNpcDropRateFile,200);
  this->m_nNpcAutoSeriesFlag = obj->m_nNpcAutoSeriesFlag;
  this->m_nNpcAutoSeriesValue[0] = obj->m_nNpcAutoSeriesValue[0];
  this->m_nNpcAutoSeriesValue[1] = obj->m_nNpcAutoSeriesValue[1];
  this->m_nNpcAutoSeriesValue[2] = obj->m_nNpcAutoSeriesValue[2];
  this->m_nNpcAutoSeriesValue[3] = obj->m_nNpcAutoSeriesValue[3];
  this->m_nNpcAutoSeriesValue[4] = obj->m_nNpcAutoSeriesValue[4];
  this->m_nNpcAutoLevelFlag = obj->m_nNpcAutoLevelFlag;
  this->m_nNpcAutoLevelMax = obj->m_nNpcAutoLevelMax;
  this->m_nNpcAutoLevelMin = obj->m_nNpcAutoLevelMin;
  iVar11 = (obj->m_PlayerFind).m_nCurRegion;
  (this->m_PlayerFind).m_CurNode = (obj->m_PlayerFind).m_CurNode;
  iVar12 = (obj->m_TypeParam).m_MapType;
  (this->m_PlayerFind).m_nCurRegion = iVar11;
  (this->m_TypeParam).m_MapType = iVar12;
  (this->m_TypeParam).m_MapParam[0] = (obj->m_TypeParam).m_MapParam[0];
  (this->m_TypeParam).m_MapParam[1] = (obj->m_TypeParam).m_MapParam[1];
  this->m_dwStatus = obj->m_dwStatus;
  (this->m_cRegionSet).m_pItems = (obj->m_cRegionSet).m_pItems;
  (this->m_cRegionSet).m_pHead = (obj->m_cRegionSet).m_pHead;
  (this->m_cRegionSet).m_nMaxCount = (obj->m_cRegionSet).m_nMaxCount;
  (this->m_cRegionSet).m_nCount = (obj->m_cRegionSet).m_nCount;
  std::vector<int,std::allocator<int>_>::operator=(&this->m_vecActiveRegion,&obj->m_vecActiveRegion)
  ;
  iVar11 = this->m_nTotalRegion;
  piVar5 = operator_new__(iVar11 * 0xcc4 + 4);
  pKVar9 = (KRegion *)(piVar5 + 1);
  *piVar5 = iVar11;
  if (iVar11 != 0) {
    iVar11 = iVar11 + -2;
    pKVar10 = pKVar9;
    do {
                    /* try { // try from 0810c8b4 to 0810c8b8 has its CatchHandler @ 0810cc33 */
      KRegion::KRegion(pKVar10);
      pKVar10 = pKVar10 + 1;
      iVar11 = iVar11 + -1;
    } while (iVar11 != -2);
  }
  this->m_Region = pKVar9;
  pKVar10 = obj->m_Region;
  pKVar9->m_nIndex = pKVar10->m_nIndex;
  piVar5[2] = pKVar10->m_RegionID;
  piVar5[3] = (int)(pKVar10->m_NpcList).m_pHead;
  piVar5[4] = (int)(pKVar10->m_NpcList).m_pTail;
  piVar5[5] = (pKVar10->m_NpcList).m_nCount;
  piVar5[6] = (int)(pKVar10->m_ObjList).m_pHead;
  piVar5[7] = (int)(pKVar10->m_ObjList).m_pTail;
  piVar5[8] = (pKVar10->m_ObjList).m_nCount;
  piVar5[9] = (int)(pKVar10->m_MissleList).m_pHead;
  piVar5[10] = (int)(pKVar10->m_MissleList).m_pTail;
  piVar5[0xb] = (pKVar10->m_MissleList).m_nCount;
  piVar5[0xc] = (int)(pKVar10->m_PlayerList).m_pHead;
  piVar5[0xd] = (int)(pKVar10->m_PlayerList).m_pTail;
  piVar5[0xe] = (pKVar10->m_PlayerList).m_nCount;
  piVar5[0xf] = pKVar10->m_nConnectRegion[0];
  piVar5[0x10] = pKVar10->m_nConnectRegion[1];
  piVar5[0x11] = pKVar10->m_nConnectRegion[2];
  piVar5[0x12] = pKVar10->m_nConnectRegion[3];
  piVar5[0x13] = pKVar10->m_nConnectRegion[4];
  piVar5[0x14] = pKVar10->m_nConnectRegion[5];
  piVar5[0x15] = pKVar10->m_nConnectRegion[6];
  piVar5[0x16] = pKVar10->m_nConnectRegion[7];
  piVar5[0x17] = pKVar10->m_nConRegionID[0];
  piVar5[0x18] = pKVar10->m_nConRegionID[1];
  piVar5[0x19] = pKVar10->m_nConRegionID[2];
  piVar5[0x1a] = pKVar10->m_nConRegionID[3];
  piVar5[0x1b] = pKVar10->m_nConRegionID[4];
  piVar5[0x1c] = pKVar10->m_nConRegionID[5];
  piVar5[0x1d] = pKVar10->m_nConRegionID[6];
  piVar5[0x1e] = pKVar10->m_nConRegionID[7];
  piVar5[0x1f] = (int)pKVar10->m_pConRegion[0];
  piVar5[0x20] = (int)pKVar10->m_pConRegion[1];
  piVar5[0x21] = (int)pKVar10->m_pConRegion[2];
  piVar5[0x22] = (int)pKVar10->m_pConRegion[3];
  piVar5[0x23] = (int)pKVar10->m_pConRegion[4];
  piVar5[0x24] = (int)pKVar10->m_pConRegion[5];
  piVar5[0x25] = (int)pKVar10->m_pConRegion[6];
  piVar5[0x26] = (int)pKVar10->m_pConRegion[7];
  piVar5[0x27] = pKVar10->m_nRegionX;
  piVar5[0x28] = pKVar10->m_nRegionY;
  memcpy(piVar5 + 0x29,pKVar10->m_Obstacle,0x800);
  std::
  _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
  ::operator=((_Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
               *)(piVar5 + 0x229),&(pKVar10->m_mapTraps)._M_t);
  piVar5[0x22f] = pKVar10->m_nNpcSyncCounter;
  piVar5[0x230] = pKVar10->m_nObjSyncCounter;
  piVar5[0x231] = pKVar10->m_nActiveCount;
  memcpy(piVar5 + 0x232,pKVar10->m_pNpcRef,0x200);
  memcpy(piVar5 + 0x2b2,pKVar10->m_pObjRef,0x200);
                    /* Unresolved local var: int i@[???] */
  if (0 < (this->m_cRegionSet).m_nMaxCount) {
    iVar12 = 0;
    iVar11 = 0;
    do {
      pKVar1 = (this->m_cRegionSet).m_pItems;
      iVar12 = iVar12 + 1;
      *(undefined4 *)((int)&pKVar1->nIndex + iVar11) = 0xffffffff;
      *(undefined4 *)((int)&pKVar1->pPrev + iVar11) = 0;
      *(undefined4 *)((int)&((this->m_cRegionSet).m_pItems)->pNext + iVar11) = 0;
      iVar11 = iVar11 + 0xc;
    } while (iVar12 < (this->m_cRegionSet).m_nMaxCount);
  }
                    /* Unresolved local var: int nY@[???] */
  (this->m_cRegionSet).m_nCount = 0;
  (this->m_cRegionSet).m_pHead = (KITEM *)0x0;
  local_48 = 0;
  local_44 = 0;
  if (0 < this->m_nWorldRegionHeight) {
    do {
                    /* Unresolved local var: int nX@[???] */
      if (0 < this->m_nWorldRegionWidth) {
        local_24 = local_48 * 0xcc4;
        local_40 = 0;
LAB_0810cb22:
        iVar11 = 0;
        pKVar9 = this->m_Region;
        *(int *)((int)pKVar9->m_nConnectRegion + local_24 + -0x38) = local_48;
        do {
          pKVar10 = this->m_Region;
          uVar2 = *(undefined4 *)((int)pKVar10->m_nConRegionID + iVar11 * 4 + local_24);
          sVar8 = (short)((uint)uVar2 >> 0x10) - (short)this->m_nRegionBeginY;
          sVar4 = (short)uVar2 - (short)this->m_nRegionBeginX;
          if ((sVar4 < 0) || (sVar8 < 0)) {
LAB_0810cb9b:
            *(undefined4 *)((int)pKVar10->m_nConnectRegion + iVar11 * 4 + local_24) = 0xffffffff;
            *(undefined4 *)((int)pKVar9->m_pConRegion + local_24 + iVar11 * 4) = 0;
          }
          else {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: short nTmpX@[???]
                       Unresolved local var: short nTmpY@[???]
                       Unresolved local var: int nConIdx@[???] */
            if ((this->m_nWorldRegionWidth <= (int)sVar4) ||
               (this->m_nWorldRegionHeight <= (int)sVar8)) goto LAB_0810cb9b;
            iVar12 = (int)sVar8 * this->m_nWorldRegionWidth + (int)sVar4;
            *(int *)((int)pKVar10->m_nConnectRegion + iVar11 * 4 + local_24) = iVar12;
            *(KRegion **)((int)pKVar9->m_pConRegion + local_24 + iVar11 * 4) = pKVar9 + iVar12;
          }
          if (iVar11 == 7) goto LAB_0810cbb9;
          iVar11 = iVar11 + 1;
          pKVar9 = this->m_Region;
        } while( true );
      }
LAB_0810cbd7:
      local_44 = local_44 + 1;
    } while (local_44 < this->m_nWorldRegionHeight);
  }
  if (obj->m_pWeatherMgr != (KWeatherMgr *)0x0) {
    __dest = operator_new(100);
    memcpy(__dest,obj->m_pWeatherMgr,100);
    this->m_pWeatherMgr = __dest;
  }
  return;
LAB_0810cbb9:
  local_40 = local_40 + 1;
  local_48 = local_48 + 1;
  local_24 = local_24 + 0xcc4;
  if (this->m_nWorldRegionWidth <= local_40) goto LAB_0810cbd7;
  goto LAB_0810cb22;
}
