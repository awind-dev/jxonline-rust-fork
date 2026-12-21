/*
 * KNpcAI
 * AI quai va NPC (toan bo 45 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_ea4314d0c4bc6fd267e5d03eb856f5363c72c30039215d8a55f2020751aebf84)
 * Functions: 45/45 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080a35f0  (  21 bytes)  KNpcAI::KNpcAI  [ok]
// 0x080a3610  (  21 bytes)  KNpcAI::KNpcAI  [ok]
// 0x080a3630  (   5 bytes)  KNpcAI::Init  [ok]
// 0x080a3640  ( 206 bytes)  KNpcAI::CheckAttackTarget  [ok]
// 0x080a3780  (1193 bytes)  KNpcAI::GetNearestNpcEx  [ok]
// 0x080a3c30  ( 587 bytes)  KNpcAI::GetNpcNumber  [ok]
// 0x080a3e80  (1110 bytes)  KNpcAI::GetNearestNpc  [ok]
// 0x080a42e0  (1067 bytes)  KNpcAI::GetNextNearestNpc  [ok]
// 0x080a4710  (1003 bytes)  KNpcAI::GetNearestNpc  [ok]
// 0x080a4b00  ( 117 bytes)  KNpcAI::GetRandomNpc  [ok]
// 0x080a4b80  (1231 bytes)  KNpcAI::GetPoorestNpc  [ok]
// 0x080a5050  (1595 bytes)  KNpcAI::GetPoorestNpc  [ok]
// 0x080a5690  (1137 bytes)  KNpcAI::GetRandNpcByList  [ok]
// 0x080a5b10  (1050 bytes)  KNpcAI::GetNearestNpcByList  [ok]
// 0x080a5f30  ( 410 bytes)  KNpcAI::ProcessAIType08  [ok]
// 0x080a60d0  ( 309 bytes)  KNpcAI::ProcessPlayer  [ok]
// 0x080a6210  ( 274 bytes)  KNpcAI::CommonAction  [ok]
// 0x080a6330  ( 356 bytes)  KNpcAI::Flee  [ok]
// 0x080a64a0  ( 282 bytes)  KNpcAI::KeepActiveRange  [ok]
// 0x080a65c0  (2650 bytes)  KNpcAI::PartnerBraveFindAim2  [ok]
// 0x080a7020  ( 672 bytes)  KNpcAI::KeepAttackRange  [ok]
// 0x080a72c0  (1024 bytes)  KNpcAI::FollowAttack  [ok]
// 0x080a76c0  (1342 bytes)  KNpcAI::ProcessAIType09  [ok]
// 0x080a7c00  ( 269 bytes)  KNpcAI::ProcessAIType07  [ok]
// 0x080a7d10  ( 494 bytes)  KNpcAI::ProcessAIType06  [ok]
// 0x080a7f00  ( 620 bytes)  KNpcAI::ProcessAIType05  [ok]
// 0x080a8170  ( 338 bytes)  KNpcAI::ProcessAIType04  [ok]
// 0x080a82d0  (1477 bytes)  KNpcAI::PartnerFindNearestEnemyNpc  [ok]
// 0x080a88a0  ( 659 bytes)  KNpcAI::ProcessAIType03  [ok]
// 0x080a8b40  ( 802 bytes)  KNpcAI::ProcessAIType02  [ok]
// 0x080a8e70  ( 508 bytes)  KNpcAI::ProcessAIType01  [ok]
// 0x080a9070  ( 336 bytes)  KNpcAI::StandAttack  [ok]
// 0x080a91c0  ( 349 bytes)  KNpcAI::ProcessAIType10  [ok]
// 0x080a9320  (1282 bytes)  KNpcAI::ProcessPartnerAIBase  [ok]
// 0x080a9830  ( 170 bytes)  KNpcAI::ProcessPartnerBrave  [ok]
// 0x080a98e0  (1670 bytes)  KNpcAI::PartnerGuardFindAim  [ok]
// 0x080a9f70  ( 215 bytes)  KNpcAI::ProcessPartnerGuard  [ok]
// 0x080aa050  (1800 bytes)  KNpcAI::PartnerBraveFindAim  [ok]
// 0x080aa760  (1624 bytes)  KNpcAI::PartnerRecreanceFindAim  [ok]
// 0x080aadc0  (1825 bytes)  KNpcAI::PartnerRecreanceFindAim2  [ok]
// 0x080ab4f0  ( 539 bytes)  KNpcAI::ProcessPartnerRecreance  [ok]
// 0x080ab710  (1682 bytes)  KNpcAI::PartnerRascalFindAim  [ok]
// 0x080abdb0  (2371 bytes)  KNpcAI::PartnerRascalFindAim2  [ok]
// 0x080ac700  ( 468 bytes)  KNpcAI::ProcessPartnerRascal  [ok]
// 0x080ac8e0  ( 304 bytes)  KNpcAI::Activate  [ok]

// ============================================================================
// KNpcAI::KNpcAI
// Address : 0x080a35f0  |  Size: 21 bytes
// Symbol  : _ZN6KNpcAIC2Ev
// ============================================================================
/* DWARF original prototype: void KNpcAI(KNpcAI * this) */

void __thiscall KNpcAI::KNpcAI(KNpcAI *this)

{
  this->m_nIndex = 0;
  this->m_bActivate = 1;
  return;
}

// ============================================================================
// KNpcAI::KNpcAI
// Address : 0x080a3610  |  Size: 21 bytes
// Symbol  : _ZN6KNpcAIC1Ev
// ============================================================================
/* DWARF original prototype: void KNpcAI(KNpcAI * this) */

void __thiscall KNpcAI::KNpcAI(KNpcAI *this)

{
  this->m_nIndex = 0;
  this->m_bActivate = 1;
  return;
}

// ============================================================================
// KNpcAI::Init
// Address : 0x080a3630  |  Size: 5 bytes
// Symbol  : _ZN6KNpcAI4InitEv
// ============================================================================
/* DWARF original prototype: void Init(KNpcAI * this) */

void __thiscall KNpcAI::Init(KNpcAI *this)

{
  return;
}

// ============================================================================
// KNpcAI::CheckAttackTarget
// Address : 0x080a3640  |  Size: 206 bytes
// Symbol  : _ZN6KNpcAI17CheckAttackTargetEv
// ============================================================================
/* DWARF original prototype: void CheckAttackTarget(KNpcAI * this) */

void __thiscall KNpcAI::CheckAttackTarget(KNpcAI *this)

{
  DWORD DVar1;
  int iVar2;
  KNpc *pKVar3;
  int iVar4;
  
                    /* Unresolved local var: int nCurTime@[???]
                       Unresolved local var: KNpc * pNpc@[???] */
  iVar4 = this->m_nIndex;
  DVar1 = ::::SubWorld[::::Npc[iVar4].m_SubWorldIndex].m_dwCurrentTime;
  if (((::::Npc[iVar4].m_Kind == 0) && (iVar2 = ::::Npc[iVar4].m_nLastDamageIdx, iVar2 != 0)) &&
     (iVar2 != ::::Npc[iVar4].m_nPeopleIdx)) {
    ::::Npc[iVar4].m_nPeopleIdx = iVar2;
    iVar4 = this->m_nIndex;
  }
  pKVar3 = ::::Npc;
  iVar2 = ::::Npc[iVar4].m_nPeopleIdx;
  ::::Npc[iVar4].m_NextAITime = ::::Npc[iVar4].m_AIMAXTime + DVar1;
  if (((pKVar3[iVar2].m_eDoing == do_death) || (pKVar3[iVar2].m_eDoing == do_revive)) ||
     ((pKVar3[iVar2].m_Kind == 1 && (pKVar3[iVar2].m_FightMode == 0)))) {
    pKVar3[this->m_nIndex].m_nPeopleIdx = 0;
  }
  return;
}

// ============================================================================
// KNpcAI::GetNearestNpcEx
// Address : 0x080a3780  |  Size: 1193 bytes
// Symbol  : _ZN6KNpcAI15GetNearestNpcExEiPii
// ============================================================================
/* DWARF original prototype: int GetNearestNpcEx(KNpcAI * this, int nRelation, int * List, int
   nCount) */

int __thiscall KNpcAI::GetNearestNpcEx(KNpcAI *this,int nRelation,int *List,int nCount)

{
  int iVar1;
  int iVar2;
  int iVar3;
  bool bVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int nMapY;
  int iVar8;
  int iVar9;
  int local_60;
  int nRegion;
  int i;
  int j;
  int nRangeSquare;
  int ii;
  int local_38;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nRangeX@[???]
                       Unresolved local var: int nRangeY@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nMapX@[???]
                       Unresolved local var: int nMapY@[???]
                       Unresolved local var: int nRet@[???]
                       Unresolved local var: int nRMx@[???]
                       Unresolved local var: int nRMy@[???]
                       Unresolved local var: int nSearchRegion@[???] */
  iVar1 = this->m_nIndex;
  iVar6 = ::::Npc[iVar1].m_VisionRadius;
  if (((-1 < iVar6) && (local_2c = ::::Npc[iVar1].m_MapX, -1 < local_2c)) &&
     (iVar2 = ::::Npc[iVar1].m_MapY, -1 < iVar2)) {
    iVar3 = ::::Npc[iVar1].m_RegionIndex;
    iVar1 = ::::Npc[iVar1].m_SubWorldIndex;
    iVar5 = iVar6 / ::::SubWorld[iVar1].m_nCellWidth;
    iVar6 = iVar6 / ::::SubWorld[iVar1].m_nCellHeight;
    if (0 < iVar5) {
      local_30 = local_2c + -0x10;
      local_28 = local_2c + 0x10;
      i = 0;
      local_14 = local_2c;
      do {
        if (0 < iVar6) {
          local_38 = iVar2 + 0x20;
          j = 0;
          local_34 = iVar2 + -0x20;
          iVar9 = iVar2;
          local_20 = iVar2;
          do {
            if (j * j + i * i <= iVar5 * iVar5) {
              iVar7 = iVar3;
              iVar8 = local_14;
              if ((int)0xf < local_14) {
                iVar7 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                iVar8 = local_30;
              }
              if (iVar7 != -1) {
                if (iVar9 < 0x20) {
                  nMapY = iVar9;
                }
                else {
                  iVar7 = ::::SubWorld[iVar1].m_Region[iVar7].m_nConnectRegion[0];
                  if (iVar7 == -1) goto LAB_080a3b23;
                  nMapY = local_34;
                }
                iVar7 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar7,iVar8,nMapY,
                                         this->m_nIndex,nRelation);
                if (0 < iVar7) {
                    /* Unresolved local var: BOOL bCon@[???]
                       Unresolved local var: int i@[???] */
                  if (nCount < 1) {
                    return iVar7;
                  }
                  bVar4 = false;
                  iVar8 = 0;
                  do {
                    while (iVar7 != List[iVar8]) {
                      iVar8 = iVar8 + 1;
                      if (iVar8 == nCount) goto LAB_080a392f;
                    }
                    iVar8 = iVar8 + 1;
                    bVar4 = true;
                  } while (iVar8 != nCount);
LAB_080a392f:
                  if (!bVar4) {
                    return iVar7;
                  }
                }
                iVar7 = iVar3;
                iVar8 = local_2c;
                if (local_2c < 0) {
                  iVar7 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                  iVar8 = local_28;
                }
                if (iVar7 != -1) {
                  if (iVar9 < 0x20) {
                    local_1c = iVar9;
                  }
                  else {
                    iVar7 = ::::SubWorld[iVar1].m_Region[iVar7].m_nConnectRegion[0];
                    local_1c = local_34;
                    if (iVar7 == -1) goto LAB_080a3b23;
                  }
                  iVar7 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar7,iVar8,local_1c,
                                           this->m_nIndex,nRelation);
                  if (0 < iVar7) {
                    /* Unresolved local var: BOOL bCon@[???]
                       Unresolved local var: int i@[???] */
                    if (nCount < 1) {
                      return iVar7;
                    }
                    bVar4 = false;
                    iVar8 = 0;
                    do {
                      while (iVar7 != List[iVar8]) {
                        iVar8 = iVar8 + 1;
                        if (iVar8 == nCount) goto LAB_080a39e2;
                      }
                      iVar8 = iVar8 + 1;
                      bVar4 = true;
                    } while (iVar8 != nCount);
LAB_080a39e2:
                    if (!bVar4) {
                      return iVar7;
                    }
                  }
                  iVar7 = iVar3;
                  iVar8 = local_2c;
                  if (local_2c < 0) {
                    iVar7 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                    iVar8 = local_28;
                  }
                  if (iVar7 != -1) {
                    local_18 = local_20;
                    if (local_20 < 0) {
                      iVar7 = ::::SubWorld[iVar1].m_Region[iVar7].m_nConnectRegion[4];
                      if (iVar7 == -1) goto LAB_080a3b23;
                      local_60 = local_38;
                    }
                    else {
                      local_60 = local_20;
                    }
                    iVar7 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar7,iVar8,local_60,
                                             this->m_nIndex,nRelation);
                    if (0 < iVar7) {
                    /* Unresolved local var: BOOL bCon@[???]
                       Unresolved local var: int i@[???] */
                      if (nCount < 1) {
                        return iVar7;
                      }
                      bVar4 = false;
                      iVar8 = 0;
                      do {
                        while (iVar7 != List[iVar8]) {
                          iVar8 = iVar8 + 1;
                          if (iVar8 == nCount) goto LAB_080a3a7d;
                        }
                        iVar8 = iVar8 + 1;
                        bVar4 = true;
                      } while (iVar8 != nCount);
LAB_080a3a7d:
                      if (!bVar4) {
                        return iVar7;
                      }
                    }
                    iVar7 = iVar3;
                    iVar8 = local_14;
                    if ((int)0xf < local_14) {
                      iVar7 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                      iVar8 = local_30;
                    }
                    if (iVar7 != -1) {
                      if (local_20 < 0) {
                        iVar7 = ::::SubWorld[iVar1].m_Region[iVar7].m_nConnectRegion[4];
                        local_18 = local_38;
                        if (iVar7 == -1) goto LAB_080a3b23;
                      }
                      iVar7 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar7,iVar8,local_18,
                                               this->m_nIndex,nRelation);
                      if (0 < iVar7) {
                    /* Unresolved local var: BOOL bCon@[???]
                       Unresolved local var: int i@[???] */
                        if (nCount < 1) {
                          return iVar7;
                        }
                        bVar4 = false;
                        iVar8 = 0;
                        do {
                          while (iVar7 != List[iVar8]) {
                            iVar8 = iVar8 + 1;
                            if (iVar8 == nCount) goto LAB_080a3b1f;
                          }
                          iVar8 = iVar8 + 1;
                          bVar4 = true;
                        } while (iVar8 != nCount);
LAB_080a3b1f:
                        if (!bVar4) {
                          return iVar7;
                        }
                      }
                    }
                  }
                }
              }
            }
LAB_080a3b23:
            j = j + 1;
            iVar9 = iVar9 + 1;
            local_38 = local_38 + -1;
            local_20 = local_20 + -1;
            local_34 = local_34 + 1;
          } while (j != iVar6);
        }
        i = i + 1;
        local_14 = local_14 + 1;
        local_30 = local_30 + 1;
        local_2c = local_2c + -1;
        local_28 = local_28 + -1;
      } while (i != iVar5);
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::GetNpcNumber
// Address : 0x080a3c30  |  Size: 587 bytes
// Symbol  : _ZN6KNpcAI12GetNpcNumberEi
// ============================================================================
/* DWARF original prototype: int GetNpcNumber(KNpcAI * this, int nRelation) */

int __thiscall KNpcAI::GetNpcNumber(KNpcAI *this,int nRelation)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int nMapY_00;
  int iVar8;
  int iVar9;
  int nRegion;
  int nMapY;
  int nRet;
  int nRMx;
  int local_3c;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  
                    /* Unresolved local var: int nRangeX@[???]
                       Unresolved local var: int nRangeY@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nMapX@[???]
                       Unresolved local var: int nRMy@[???]
                       Unresolved local var: int nSearchRegion@[???] */
                    /* Unresolved local var: int i@[???] */
  nRet = 0;
  iVar5 = this->m_nIndex;
  iVar1 = ::::Npc[iVar5].m_RegionIndex;
  iVar8 = ::::Npc[iVar5].m_MapX;
  iVar2 = ::::Npc[iVar5].m_MapY;
  iVar3 = ::::Npc[iVar5].m_SubWorldIndex;
  iVar4 = ::::Npc[iVar5].m_VisionRadius / ::::SubWorld[iVar3].m_nCellWidth;
  local_3c = -iVar4;
  if (local_3c < iVar4) {
    iVar5 = ::::Npc[iVar5].m_VisionRadius / ::::SubWorld[iVar3].m_nCellHeight;
                    /* Unresolved local var: int j@[???]
                       Unresolved local var: int nNpcIdx@[???] */
    iVar6 = -iVar5;
    local_28 = iVar8 + 0x10U + local_3c;
    local_24 = local_3c + iVar8;
    local_20 = iVar8 + -0x10 + local_3c;
    do {
      if (iVar6 < iVar5) {
        local_30 = iVar2 + 0x20 + iVar6;
        local_2c = iVar2 + -0x20 + iVar6;
        iVar9 = iVar6 + iVar2;
        iVar8 = iVar6;
        do {
          if (iVar8 * iVar8 + local_3c * local_3c <= iVar4 * iVar4) {
            if (local_24 < 0) {
              iVar7 = ::::SubWorld[iVar3].m_Region[iVar1].m_nConnectRegion[2];
              nRMx = local_28;
            }
            else {
              nRMx = local_24;
              iVar7 = iVar1;
              if (0xf < local_24) {
                iVar7 = ::::SubWorld[iVar3].m_Region[iVar1].m_nConnectRegion[6];
                nRMx = local_20;
              }
            }
            if (iVar7 != -1) {
              if (iVar9 < 0) {
                iVar7 = ::::SubWorld[iVar3].m_Region[iVar7].m_nConnectRegion[4];
                nMapY_00 = local_30;
LAB_080a3d51:
                if (iVar7 == -1) goto LAB_080a3d91;
              }
              else {
                nMapY_00 = iVar9;
                if (0x1f < iVar9) {
                  iVar7 = ::::SubWorld[iVar3].m_Region[iVar7].m_nConnectRegion[0];
                  nMapY_00 = local_2c;
                  goto LAB_080a3d51;
                }
              }
              iVar7 = KRegion::FindNpc(::::SubWorld[iVar3].m_Region + iVar7,nRMx,nMapY_00,
                                       this->m_nIndex,nRelation);
              nRet = nRet + (uint)(0 < iVar7);
            }
          }
LAB_080a3d91:
          iVar8 = iVar8 + 1;
          iVar9 = iVar9 + 1;
          local_30 = local_30 + 1;
          local_2c = local_2c + 1;
        } while (iVar8 != iVar5);
      }
      local_3c = local_3c + 1;
      local_28 = local_28 + 1;
      local_24 = local_24 + 1;
      local_20 = local_20 + 1;
    } while (local_3c != iVar4);
  }
  return nRet;
}

// ============================================================================
// KNpcAI::GetNearestNpc
// Address : 0x080a3e80  |  Size: 1110 bytes
// Symbol  : _ZN6KNpcAI13GetNearestNpcEiPii
// ============================================================================
/* DWARF original prototype: int GetNearestNpc(KNpcAI * this, int nRelation, int * pBuf, int
   nMaxCount) */

int __thiscall KNpcAI::GetNearestNpc(KNpcAI *this,int nRelation,int *pBuf,int nMaxCount)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int nMapY;
  int iVar7;
  int iVar8;
  int local_64;
  int local_50;
  int nRegion;
  int local_48;
  int local_44;
  int nRangeSquare;
  int local_38;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int index@[???]
                       Unresolved local var: int nRangeX@[???]
                       Unresolved local var: int nRangeY@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nMapX@[???]
                       Unresolved local var: int nMapY@[???]
                       Unresolved local var: int nRet@[???]
                       Unresolved local var: int nRMx@[???]
                       Unresolved local var: int nRMy@[???]
                       Unresolved local var: int nSearchRegion@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int ii@[???] */
  if (0 < nMaxCount) {
    iVar1 = this->m_nIndex;
    iVar5 = ::::Npc[iVar1].m_VisionRadius;
    if (((-1 < iVar5) && (local_28 = ::::Npc[iVar1].m_MapX, -1 < local_28)) &&
       (iVar2 = ::::Npc[iVar1].m_MapY, -1 < iVar2)) {
      iVar3 = ::::Npc[iVar1].m_RegionIndex;
      iVar1 = ::::Npc[iVar1].m_SubWorldIndex;
      iVar4 = iVar5 / ::::SubWorld[iVar1].m_nCellWidth;
      iVar5 = iVar5 / ::::SubWorld[iVar1].m_nCellHeight;
      if (0 < iVar4) {
        local_2c = local_28 + -0x10;
        local_24 = local_28 + 0x10;
        local_50 = 0;
        local_48 = 0;
        local_14 = local_28;
        do {
          if (0 < iVar5) {
            local_38 = iVar2 + 0x20;
            local_44 = 0;
            local_34 = iVar2 + -0x20;
            iVar7 = iVar2;
            local_30 = iVar2;
            do {
              if (local_44 * local_44 + local_48 * local_48 <= iVar4 * iVar4) {
                iVar6 = iVar3;
                iVar8 = local_14;
                if ((int)0xf < local_14) {
                  iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                  iVar8 = local_2c;
                }
                if (iVar6 != -1) {
                  local_1c = local_30;
                  if (local_30 < 0x20) {
                    nMapY = local_30;
                  }
                  else {
                    iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[0];
                    if (iVar6 == -1) goto LAB_080a4174;
                    nMapY = local_34;
                  }
                  iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,nMapY,
                                           this->m_nIndex,nRelation);
                  if (0 < iVar6) {
                    pBuf[local_50] = iVar6;
                    local_50 = local_50 + 1;
                    if (nMaxCount <= local_50) {
                      return iVar6;
                    }
                  }
                  iVar6 = iVar3;
                  iVar8 = local_28;
                  if (local_28 < 0) {
                    iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                    iVar8 = local_24;
                  }
                  if (iVar6 != -1) {
                    if (0x1f < local_30) {
                      iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[0];
                      local_1c = local_34;
                      if (iVar6 == -1) goto LAB_080a4174;
                    }
                    iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_1c,
                                             this->m_nIndex,nRelation);
                    if (0 < iVar6) {
                      pBuf[local_50] = iVar6;
                      local_50 = local_50 + 1;
                      if (nMaxCount <= local_50) {
                        return iVar6;
                      }
                    }
                    iVar6 = iVar3;
                    iVar8 = local_28;
                    if (local_28 < 0) {
                      iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                      iVar8 = local_24;
                    }
                    if (iVar6 != -1) {
                      if (iVar7 < 0) {
                        iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[4];
                        if (iVar6 == -1) goto LAB_080a4174;
                        local_64 = local_38;
                      }
                      else {
                        local_64 = iVar7;
                      }
                      iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_64,
                                               this->m_nIndex,nRelation);
                      if (0 < iVar6) {
                        pBuf[local_50] = iVar6;
                        local_50 = local_50 + 1;
                        if (nMaxCount <= local_50) {
                          return iVar6;
                        }
                      }
                      iVar6 = iVar3;
                      iVar8 = local_14;
                      if ((int)0xf < local_14) {
                        iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                        iVar8 = local_2c;
                      }
                      if (iVar6 != -1) {
                        if (iVar7 < 0) {
                          iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[4];
                          local_18 = local_38;
                          if (iVar6 == -1) goto LAB_080a4174;
                        }
                        else {
                          local_18 = iVar7;
                        }
                        iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_18
                                                 ,this->m_nIndex,nRelation);
                        if (0 < iVar6) {
                          pBuf[local_50] = iVar6;
                          local_50 = local_50 + 1;
                          if (nMaxCount <= local_50) {
                            return iVar6;
                          }
                        }
                      }
                    }
                  }
                }
              }
LAB_080a4174:
              local_44 = local_44 + 1;
              iVar7 = iVar7 + -1;
              local_38 = local_38 + -1;
              local_34 = local_34 + 1;
              local_30 = local_30 + 1;
            } while (local_44 != iVar5);
          }
          local_48 = local_48 + 1;
          local_14 = local_14 + 1;
          local_2c = local_2c + 1;
          local_28 = local_28 + -1;
          local_24 = local_24 + -1;
          if (local_48 == iVar4) {
            return local_50;
          }
        } while( true );
      }
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::GetNextNearestNpc
// Address : 0x080a42e0  |  Size: 1067 bytes
// Symbol  : _ZN6KNpcAI17GetNextNearestNpcEii
// ============================================================================
/* DWARF original prototype: int GetNextNearestNpc(KNpcAI * this, int nRelation, int nId) */

int __thiscall KNpcAI::GetNextNearestNpc(KNpcAI *this,int nRelation,int nId)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int nMapY;
  int iVar7;
  int iVar8;
  int local_64;
  int nCurNum;
  int nRegion;
  int local_48;
  int i;
  int j;
  int nRangeSquare;
  int ii;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nRangeX@[???]
                       Unresolved local var: int nRangeY@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nMapX@[???]
                       Unresolved local var: int nMapY@[???]
                       Unresolved local var: int nRet@[???]
                       Unresolved local var: int nRMx@[???]
                       Unresolved local var: int nRMy@[???]
                       Unresolved local var: int nSearchRegion@[???] */
  if (0 < nId) {
    iVar1 = this->m_nIndex;
    iVar5 = ::::Npc[iVar1].m_VisionRadius;
    if (((-1 < iVar5) && (local_28 = ::::Npc[iVar1].m_MapX, -1 < local_28)) &&
       (iVar2 = ::::Npc[iVar1].m_MapY, -1 < iVar2)) {
      iVar3 = ::::Npc[iVar1].m_RegionIndex;
      iVar1 = ::::Npc[iVar1].m_SubWorldIndex;
      iVar4 = iVar5 / ::::SubWorld[iVar1].m_nCellWidth;
      iVar5 = iVar5 / ::::SubWorld[iVar1].m_nCellHeight;
      if (0 < iVar4) {
        local_2c = local_28 + -0x10;
        nCurNum = 0;
        i = 0;
        local_24 = local_28 + 0x10;
        local_1c = local_28;
        do {
          if (0 < iVar5) {
            local_34 = iVar2 + 0x20;
            j = 0;
            local_30 = iVar2 + -0x20;
            iVar7 = iVar2;
            local_14 = iVar2;
            do {
              if (j * j + i * i <= iVar4 * iVar4) {
                iVar6 = iVar3;
                iVar8 = local_1c;
                if ((int)0xf < local_1c) {
                  iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                  iVar8 = local_2c;
                }
                if (iVar6 != -1) {
                  local_18 = local_14;
                  if (local_14 < 0x20) {
                    nMapY = local_14;
                  }
                  else {
                    iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[0];
                    if (iVar6 == -1) goto LAB_080a45b5;
                    nMapY = local_30;
                  }
                  iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,nMapY,
                                           this->m_nIndex,nRelation);
                  if ((0 < iVar6) && (nCurNum = nCurNum + 1, nId <= nCurNum)) {
                    return iVar6;
                  }
                  iVar6 = iVar3;
                  iVar8 = local_28;
                  if (local_28 < 0) {
                    iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                    iVar8 = local_24;
                  }
                  if (iVar6 != -1) {
                    if (0x1f < local_14) {
                      iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[0];
                      local_18 = local_30;
                      if (iVar6 == -1) goto LAB_080a45b5;
                    }
                    iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_18,
                                             this->m_nIndex,nRelation);
                    if ((0 < iVar6) && (nCurNum = nCurNum + 1, nId <= nCurNum)) {
                      return iVar6;
                    }
                    iVar6 = iVar3;
                    iVar8 = local_28;
                    if (local_28 < 0) {
                      iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                      iVar8 = local_24;
                    }
                    if (iVar6 != -1) {
                      if (iVar7 < 0) {
                        iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[4];
                        if (iVar6 == -1) goto LAB_080a45b5;
                        local_64 = local_34;
                      }
                      else {
                        local_64 = iVar7;
                      }
                      iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_64,
                                               this->m_nIndex,nRelation);
                      if ((0 < iVar6) && (nCurNum = nCurNum + 1, nId <= nCurNum)) {
                        return iVar6;
                      }
                      iVar6 = iVar3;
                      iVar8 = local_1c;
                      if ((int)0xf < local_1c) {
                        iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                        iVar8 = local_2c;
                      }
                      if (iVar6 != -1) {
                        if (iVar7 < 0) {
                          iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[4];
                          local_48 = local_34;
                          if (iVar6 == -1) goto LAB_080a45b5;
                        }
                        else {
                          local_48 = iVar7;
                        }
                        iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_48
                                                 ,this->m_nIndex,nRelation);
                        if ((0 < iVar6) && (nCurNum = nCurNum + 1, nId <= nCurNum)) {
                          return iVar6;
                        }
                      }
                    }
                  }
                }
              }
LAB_080a45b5:
              j = j + 1;
              iVar7 = iVar7 + -1;
              local_34 = local_34 + -1;
              local_30 = local_30 + 1;
              local_14 = local_14 + 1;
            } while (j != iVar5);
          }
          i = i + 1;
          local_1c = local_1c + 1;
          local_2c = local_2c + 1;
          local_28 = local_28 + -1;
          local_24 = local_24 + -1;
        } while (i != iVar4);
      }
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::GetNearestNpc
// Address : 0x080a4710  |  Size: 1003 bytes
// Symbol  : _ZN6KNpcAI13GetNearestNpcEi
// ============================================================================
/* DWARF original prototype: int GetNearestNpc(KNpcAI * this, int nRelation) */

int __thiscall KNpcAI::GetNearestNpc(KNpcAI *this,int nRelation)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int nMapY;
  int iVar7;
  int iVar8;
  int local_60;
  int nRegion;
  int local_48;
  int i;
  int j;
  int nRangeSquare;
  int ii;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nRangeX@[???]
                       Unresolved local var: int nRangeY@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nMapX@[???]
                       Unresolved local var: int nMapY@[???]
                       Unresolved local var: int nRet@[???]
                       Unresolved local var: int nRMx@[???]
                       Unresolved local var: int nRMy@[???]
                       Unresolved local var: int nSearchRegion@[???] */
  iVar1 = this->m_nIndex;
  iVar5 = ::::Npc[iVar1].m_VisionRadius;
  if (((-1 < iVar5) && (local_24 = ::::Npc[iVar1].m_MapX, -1 < local_24)) &&
     (iVar2 = ::::Npc[iVar1].m_MapY, -1 < iVar2)) {
    iVar3 = ::::Npc[iVar1].m_RegionIndex;
    iVar1 = ::::Npc[iVar1].m_SubWorldIndex;
    iVar4 = iVar5 / ::::SubWorld[iVar1].m_nCellWidth;
    iVar5 = iVar5 / ::::SubWorld[iVar1].m_nCellHeight;
    if (0 < iVar4) {
      local_28 = local_24 + -0x10;
      i = 0;
      local_20 = local_24 + 0x10;
      local_18 = local_24;
      do {
        if (0 < iVar5) {
          local_34 = iVar2 + 0x20;
          j = 0;
          local_30 = iVar2 + -0x20;
          iVar7 = iVar2;
          local_2c = iVar2;
          do {
            if (j * j + i * i <= iVar4 * iVar4) {
              iVar6 = iVar3;
              iVar8 = local_18;
              if ((int)0xf < local_18) {
                iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                iVar8 = local_28;
              }
              if (iVar6 != -1) {
                local_14 = local_2c;
                if (local_2c < 0x20) {
                  nMapY = local_2c;
                }
                else {
                  iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[0];
                  if (iVar6 == -1) goto LAB_080a49a5;
                  nMapY = local_30;
                }
                iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,nMapY,
                                         this->m_nIndex,nRelation);
                if (0 < iVar6) {
                  return iVar6;
                }
                iVar6 = iVar3;
                iVar8 = local_24;
                if (local_24 < 0) {
                  iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                  iVar8 = local_20;
                }
                if (iVar6 != -1) {
                  if (0x1f < local_2c) {
                    iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[0];
                    local_14 = local_30;
                    if (iVar6 == -1) goto LAB_080a49a5;
                  }
                  iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_14,
                                           this->m_nIndex,nRelation);
                  if (0 < iVar6) {
                    return iVar6;
                  }
                  iVar6 = iVar3;
                  iVar8 = local_24;
                  if (local_24 < 0) {
                    iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                    iVar8 = local_20;
                  }
                  if (iVar6 != -1) {
                    if (iVar7 < 0) {
                      iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[4];
                      if (iVar6 == -1) goto LAB_080a49a5;
                      local_60 = local_34;
                    }
                    else {
                      local_60 = iVar7;
                    }
                    iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_60,
                                             this->m_nIndex,nRelation);
                    if (0 < iVar6) {
                      return iVar6;
                    }
                    iVar6 = iVar3;
                    iVar8 = local_18;
                    if ((int)0xf < local_18) {
                      iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                      iVar8 = local_28;
                    }
                    if (iVar6 != -1) {
                      if (iVar7 < 0) {
                        iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[4];
                        local_48 = local_34;
                        if (iVar6 == -1) goto LAB_080a49a5;
                      }
                      else {
                        local_48 = iVar7;
                      }
                      iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar8,local_48,
                                               this->m_nIndex,nRelation);
                      if (0 < iVar6) {
                        return iVar6;
                      }
                    }
                  }
                }
              }
            }
LAB_080a49a5:
            j = j + 1;
            iVar7 = iVar7 + -1;
            local_34 = local_34 + -1;
            local_30 = local_30 + 1;
            local_2c = local_2c + 1;
          } while (j != iVar5);
        }
        i = i + 1;
        local_18 = local_18 + 1;
        local_28 = local_28 + 1;
        local_24 = local_24 + -1;
        local_20 = local_20 + -1;
      } while (i != iVar4);
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::GetRandomNpc
// Address : 0x080a4b00  |  Size: 117 bytes
// Symbol  : _ZN6KNpcAI12GetRandomNpcEi
// ============================================================================
/* DWARF original prototype: int GetRandomNpc(KNpcAI * this, int nRelation) */

int __thiscall KNpcAI::GetRandomNpc(KNpcAI *this,int nRelation)

{
  int iVar1;
  UINT UVar2;
  int aiStack_3c [11];
  
                    /* Unresolved local var: int MAX_COUNT@[???]
                       Unresolved local var: int[10] nIndexArray@[???]
                       Unresolved local var: int nIndexCount@[???]
                       Unresolved local var: int nIndexTmp@[???] */
  aiStack_3c[1] = GetNearestNpc(this,8);
  iVar1 = 0;
  if (aiStack_3c[1] != 0) {
    UVar2 = 1;
    do {
                    /* Unresolved local var: int nFind@[???] */
      iVar1 = GetNextNearestNpc(this,8,aiStack_3c[UVar2]);
      if ((iVar1 < 1) || (::::g_GlobalSetting.m_nMaxNpcCount <= iVar1)) break;
      aiStack_3c[UVar2 + 1] = iVar1;
      UVar2 = UVar2 + 1;
    } while (UVar2 != 10);
    UVar2 = g_Random(UVar2);
    iVar1 = aiStack_3c[UVar2 + 1];
  }
  return iVar1;
}

// ============================================================================
// KNpcAI::GetPoorestNpc
// Address : 0x080a4b80  |  Size: 1231 bytes
// Symbol  : _ZN6KNpcAI13GetPoorestNpcEi
// ============================================================================
/* DWARF original prototype: int GetPoorestNpc(KNpcAI * this, int nRelation) */

int __thiscall KNpcAI::GetPoorestNpc(KNpcAI *this,int nRelation)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int local_50;
  int nRegion;
  int local_48;
  int local_44;
  int local_40;
  int nRangeSquare;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_14;
  
                    /* Unresolved local var: int nReturnValue@[???]
                       Unresolved local var: int nRangeX@[???]
                       Unresolved local var: int nRangeY@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nMapX@[???]
                       Unresolved local var: int nMapY@[???]
                       Unresolved local var: int nRet@[???]
                       Unresolved local var: int nRMx@[???]
                       Unresolved local var: int nRMy@[???]
                       Unresolved local var: int nSearchRegion@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int ii@[???] */
  iVar1 = this->m_nIndex;
  iVar5 = ::::Npc[iVar1].m_VisionRadius;
  if (((-1 < iVar5) && (local_24 = ::::Npc[iVar1].m_MapX, -1 < local_24)) &&
     (iVar2 = ::::Npc[iVar1].m_MapY, -1 < iVar2)) {
    iVar3 = ::::Npc[iVar1].m_RegionIndex;
    iVar1 = ::::Npc[iVar1].m_SubWorldIndex;
    iVar4 = iVar5 / ::::SubWorld[iVar1].m_nCellWidth;
    iVar5 = iVar5 / ::::SubWorld[iVar1].m_nCellHeight;
    if (0 < iVar4) {
      local_28 = local_24 + -0x10;
      local_50 = 0;
      local_44 = 0;
      local_20 = local_24 + 0x10;
      local_1c = local_24;
      do {
        if (0 < iVar5) {
          local_34 = iVar2 + 0x20;
          local_40 = 0;
          local_30 = iVar2 + -0x20;
          iVar8 = iVar2;
          local_2c = iVar2;
          do {
            if (local_40 * local_40 + local_44 * local_44 <= iVar4 * iVar4) {
              iVar6 = iVar3;
              iVar9 = local_24;
              if ((int)0xf < local_24) {
                iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                iVar9 = local_28;
              }
              if (iVar6 != -1) {
                if (iVar8 < 0x20) {
                  iVar7 = iVar8;
                }
                else {
                  iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[0];
                  if (iVar6 == -1) goto LAB_080a4f34;
                  iVar7 = local_30;
                }
                iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar9,iVar7,
                                         this->m_nIndex,nRelation);
                if (((0 < iVar6) && (iVar6 < ::::g_GlobalSetting.m_nMaxNpcCount)) &&
                   ((local_50 == 0 ||
                    (::::Npc[iVar6].m_CurrentLife < ::::Npc[local_50].m_CurrentLife)))) {
                  local_50 = iVar6;
                }
                iVar6 = iVar3;
                iVar9 = local_1c;
                if (local_1c < 0) {
                  iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                  iVar9 = local_20;
                }
                if (iVar6 != -1) {
                  if (iVar8 < 0x20) {
                    local_48 = iVar8;
                  }
                  else {
                    iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[0];
                    local_48 = local_30;
                    if (iVar6 == -1) goto LAB_080a4f34;
                  }
                  iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar9,local_48,
                                           this->m_nIndex,nRelation);
                  if (((0 < iVar6) && (iVar6 < ::::g_GlobalSetting.m_nMaxNpcCount)) &&
                     ((local_50 == 0 ||
                      (::::Npc[iVar6].m_CurrentLife < ::::Npc[local_50].m_CurrentLife)))) {
                    local_50 = iVar6;
                  }
                  iVar6 = iVar3;
                  iVar9 = local_1c;
                  if (local_1c < 0) {
                    iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                    iVar9 = local_20;
                  }
                  if (iVar6 != -1) {
                    local_14 = local_2c;
                    if (local_2c < 0) {
                      iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[4];
                      if (iVar6 == -1) goto LAB_080a4f34;
                      iVar7 = local_34;
                    }
                    else {
                      iVar7 = local_2c;
                    }
                    iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar9,iVar7,
                                             this->m_nIndex,nRelation);
                    if (((0 < iVar6) && (iVar6 < ::::g_GlobalSetting.m_nMaxNpcCount)) &&
                       ((local_50 == 0 ||
                        (::::Npc[iVar6].m_CurrentLife < ::::Npc[local_50].m_CurrentLife)))) {
                      local_50 = iVar6;
                    }
                    iVar6 = iVar3;
                    iVar9 = local_24;
                    if ((int)0xf < local_24) {
                      iVar6 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                      iVar9 = local_28;
                    }
                    if (iVar6 != -1) {
                      if (local_2c < 0) {
                        iVar6 = ::::SubWorld[iVar1].m_Region[iVar6].m_nConnectRegion[4];
                        local_14 = local_34;
                        if (iVar6 == -1) goto LAB_080a4f34;
                      }
                      iVar6 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar6,iVar9,local_14,
                                               this->m_nIndex,nRelation);
                      if (((0 < iVar6) && (iVar6 < ::::g_GlobalSetting.m_nMaxNpcCount)) &&
                         ((local_50 == 0 ||
                          (::::Npc[iVar6].m_CurrentLife < ::::Npc[local_50].m_CurrentLife)))) {
                        local_50 = iVar6;
                      }
                    }
                  }
                }
              }
            }
LAB_080a4f34:
            local_40 = local_40 + 1;
            iVar8 = iVar8 + 1;
            local_34 = local_34 + -1;
            local_2c = local_2c + -1;
            local_30 = local_30 + 1;
          } while (local_40 != iVar5);
        }
        local_44 = local_44 + 1;
        local_24 = local_24 + 1;
        local_28 = local_28 + 1;
        local_1c = local_1c + -1;
        local_20 = local_20 + -1;
        if (local_44 == iVar4) {
          return local_50;
        }
      } while( true );
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::GetPoorestNpc
// Address : 0x080a5050  |  Size: 1595 bytes
// Symbol  : _ZN6KNpcAI13GetPoorestNpcEiPii
// ============================================================================
/* DWARF original prototype: int GetPoorestNpc(KNpcAI * this, int nRelation, int * pList, int
   nCount) */

int __thiscall KNpcAI::GetPoorestNpc(KNpcAI *this,int nRelation,int *pList,int nCount)

{
  int iVar1;
  int iVar2;
  int iVar3;
  bool bVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  int local_50;
  int nRegion;
  int local_48;
  int local_44;
  int nRangeSquare;
  int local_38;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nReturnValue@[???]
                       Unresolved local var: int nRangeX@[???]
                       Unresolved local var: int nRangeY@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nMapX@[???]
                       Unresolved local var: int nMapY@[???]
                       Unresolved local var: int nRet@[???]
                       Unresolved local var: int nRMx@[???]
                       Unresolved local var: int nRMy@[???]
                       Unresolved local var: int nSearchRegion@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int ii@[???] */
  iVar1 = this->m_nIndex;
  iVar6 = ::::Npc[iVar1].m_VisionRadius;
  if (((-1 < iVar6) && (local_28 = ::::Npc[iVar1].m_MapX, -1 < local_28)) &&
     (iVar2 = ::::Npc[iVar1].m_MapY, -1 < iVar2)) {
    iVar3 = ::::Npc[iVar1].m_RegionIndex;
    iVar1 = ::::Npc[iVar1].m_SubWorldIndex;
    iVar5 = iVar6 / ::::SubWorld[iVar1].m_nCellWidth;
    iVar6 = iVar6 / ::::SubWorld[iVar1].m_nCellHeight;
    if (0 < iVar5) {
      local_2c = local_28 + -0x10;
      local_24 = local_28 + 0x10;
      local_50 = 0;
      local_48 = 0;
      local_14 = local_28;
      do {
        if (0 < iVar6) {
          local_38 = iVar2 + 0x20;
          local_44 = 0;
          local_34 = iVar2 + -0x20;
          iVar10 = iVar2;
          local_30 = iVar2;
          do {
            if (local_44 * local_44 + local_48 * local_48 <= iVar5 * iVar5) {
              iVar7 = iVar3;
              iVar8 = local_14;
              if ((int)0xf < local_14) {
                iVar7 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                iVar8 = local_2c;
              }
              if (iVar7 != -1) {
                if (iVar10 < 0x20) {
                  iVar9 = iVar10;
                }
                else {
                  iVar7 = ::::SubWorld[iVar1].m_Region[iVar7].m_nConnectRegion[0];
                  if (iVar7 == -1) goto LAB_080a54a0;
                  iVar9 = local_34;
                }
                iVar7 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar7,iVar8,iVar9,
                                         this->m_nIndex,nRelation);
                if ((0 < iVar7) && (iVar7 < ::::g_GlobalSetting.m_nMaxNpcCount)) {
                  if (local_50 != 0) {
                    if (::::Npc[local_50].m_CurrentLife <= ::::Npc[iVar7].m_CurrentLife)
                    goto joined_r0x080a552a;
                    /* Unresolved local var: BOOL bCon@[???]
                       Unresolved local var: int i@[???] */
                    if (0 < nCount) {
                      bVar4 = false;
                      iVar8 = 0;
                      do {
                        while (iVar7 != pList[iVar8]) {
                          iVar8 = iVar8 + 1;
                          if (iVar8 == nCount) goto LAB_080a523f;
                        }
                        iVar8 = iVar8 + 1;
                        bVar4 = true;
                      } while (iVar8 != nCount);
LAB_080a523f:
                      if (bVar4) goto joined_r0x080a552a;
                    }
                  }
                  local_50 = iVar7;
                }
joined_r0x080a552a:
                iVar7 = iVar3;
                iVar8 = local_28;
                if (local_28 < 0) {
                  iVar7 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                  iVar8 = local_24;
                }
                if (iVar7 != -1) {
                  if (iVar10 < 0x20) {
                    local_18 = iVar10;
                  }
                  else {
                    iVar7 = ::::SubWorld[iVar1].m_Region[iVar7].m_nConnectRegion[0];
                    local_18 = local_34;
                    if (iVar7 == -1) goto LAB_080a54a0;
                  }
                  iVar7 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar7,iVar8,local_18,
                                           this->m_nIndex,nRelation);
                  if ((0 < iVar7) && (iVar7 < ::::g_GlobalSetting.m_nMaxNpcCount)) {
                    if (local_50 != 0) {
                      if (::::Npc[local_50].m_CurrentLife <= ::::Npc[iVar7].m_CurrentLife)
                      goto joined_r0x080a533d;
                    /* Unresolved local var: BOOL bCon@[???]
                       Unresolved local var: int i@[???] */
                      if (0 < nCount) {
                        bVar4 = false;
                        iVar8 = 0;
                        do {
                          while (iVar7 != pList[iVar8]) {
                            iVar8 = iVar8 + 1;
                            if (iVar8 == nCount) goto LAB_080a532d;
                          }
                          iVar8 = iVar8 + 1;
                          bVar4 = true;
                        } while (iVar8 != nCount);
LAB_080a532d:
                        if (bVar4) goto joined_r0x080a533d;
                      }
                    }
                    local_50 = iVar7;
                  }
joined_r0x080a533d:
                  iVar7 = iVar3;
                  iVar8 = local_28;
                  if (local_28 < 0) {
                    iVar7 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[2];
                    iVar8 = local_24;
                  }
                  if (iVar7 != -1) {
                    local_1c = local_30;
                    if (local_30 < 0) {
                      iVar7 = ::::SubWorld[iVar1].m_Region[iVar7].m_nConnectRegion[4];
                      if (iVar7 == -1) goto LAB_080a54a0;
                      iVar9 = local_38;
                    }
                    else {
                      iVar9 = local_30;
                    }
                    iVar7 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar7,iVar8,iVar9,
                                             this->m_nIndex,nRelation);
                    if ((0 < iVar7) && (iVar7 < ::::g_GlobalSetting.m_nMaxNpcCount)) {
                      if (local_50 == 0) {
                    /* Unresolved local var: BOOL bCon@[???]
                       Unresolved local var: int i@[???] */
                        if (0 < nCount) {
                          bVar4 = false;
                          iVar8 = 0;
                          do {
                            while (iVar7 != pList[iVar8]) {
                              iVar8 = iVar8 + 1;
                              if (iVar8 == nCount) goto LAB_080a53d2;
                            }
                            iVar8 = iVar8 + 1;
                            bVar4 = true;
                          } while (iVar8 != nCount);
LAB_080a53d2:
                    /* Unresolved local var: BOOL bCon@[???] */
                          if (bVar4) goto LAB_080a53e0;
                        }
                      }
                      else {
                        if (::::Npc[local_50].m_CurrentLife <= ::::Npc[iVar7].m_CurrentLife)
                        goto LAB_080a53e0;
                    /* Unresolved local var: int i@[???] */
                        if (0 < nCount) {
                          bVar4 = false;
                          iVar8 = 0;
                          do {
                            if (iVar7 == pList[iVar8]) {
                              bVar4 = true;
                            }
                            iVar8 = iVar8 + 1;
                          } while (iVar8 != nCount);
                          goto LAB_080a53d2;
                        }
                      }
                      local_50 = iVar7;
                    }
LAB_080a53e0:
                    iVar7 = iVar3;
                    iVar8 = local_14;
                    if ((int)0xf < local_14) {
                      iVar7 = ::::SubWorld[iVar1].m_Region[iVar3].m_nConnectRegion[6];
                      iVar8 = local_2c;
                    }
                    if (iVar7 != -1) {
                      if (local_30 < 0) {
                        iVar7 = ::::SubWorld[iVar1].m_Region[iVar7].m_nConnectRegion[4];
                        local_1c = local_38;
                        if (iVar7 == -1) goto LAB_080a54a0;
                      }
                      iVar7 = KRegion::FindNpc(::::SubWorld[iVar1].m_Region + iVar7,iVar8,local_1c,
                                               this->m_nIndex,nRelation);
                      if ((0 < iVar7) && (iVar7 < ::::g_GlobalSetting.m_nMaxNpcCount)) {
                        if (local_50 == 0) {
                    /* Unresolved local var: BOOL bCon@[???]
                       Unresolved local var: int i@[???] */
                          if (0 < nCount) {
                            bVar4 = false;
                            iVar8 = 0;
                            do {
                              while (iVar7 != pList[iVar8]) {
                                iVar8 = iVar8 + 1;
                                if (iVar8 == nCount) goto LAB_080a5493;
                              }
                              iVar8 = iVar8 + 1;
                              bVar4 = true;
                            } while (iVar8 != nCount);
LAB_080a5493:
                    /* Unresolved local var: BOOL bCon@[???] */
                            if (bVar4) goto LAB_080a54a0;
                          }
                        }
                        else {
                          if (::::Npc[local_50].m_CurrentLife <= ::::Npc[iVar7].m_CurrentLife)
                          goto LAB_080a54a0;
                    /* Unresolved local var: int i@[???] */
                          if (0 < nCount) {
                            bVar4 = false;
                            iVar8 = 0;
                            do {
                              if (iVar7 == pList[iVar8]) {
                                bVar4 = true;
                              }
                              iVar8 = iVar8 + 1;
                            } while (iVar8 != nCount);
                            goto LAB_080a5493;
                          }
                        }
                        local_50 = iVar7;
                      }
                    }
                  }
                }
              }
            }
LAB_080a54a0:
            local_44 = local_44 + 1;
            iVar10 = iVar10 + 1;
            local_38 = local_38 + -1;
            local_30 = local_30 + -1;
            local_34 = local_34 + 1;
          } while (local_44 != iVar6);
        }
        local_48 = local_48 + 1;
        local_14 = local_14 + 1;
        local_2c = local_2c + 1;
        local_28 = local_28 + -1;
        local_24 = local_24 + -1;
        if (local_48 == iVar5) {
          return local_50;
        }
      } while( true );
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::GetRandNpcByList
// Address : 0x080a5690  |  Size: 1137 bytes
// Symbol  : _ZN6KNpcAI16GetRandNpcByListEi
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int GetRandNpcByList(KNpcAI * this, int nRelation) */

int __thiscall KNpcAI::GetRandNpcByList(KNpcAI *this,int nRelation)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  KNode *pKVar6;
  _func_int_varargs **pp_Var7;
  int iVar8;
  int iVar9;
  int iVar10;
  NPC_RELATION NVar11;
  BOOL BVar12;
  uint uVar13;
  int iVar14;
  uint uVar15;
  uint uVar16;
  uint uVar17;
  uint uVar18;
  uint uVar19;
  int iVar20;
  int nNpcX;
  int nNpcY;
  int nNpcRegion;
  int nRangeDis;
  int nStep;
  DWORD local_24;
  int local_20;
  int nStartRegion;
  DWORD local_18;
  
                    /* Unresolved local var: int nxRange@[???]
                       Unresolved local var: int nyRange@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nXOffset@[???]
                       Unresolved local var: int nYOffset@[???] */
  iVar2 = this->m_nIndex;
  iVar9 = ::::Npc[iVar2].m_VisionRadius;
  if (0 < iVar9) {
    iVar3 = ::::Npc[iVar2].m_SubWorldIndex;
    iVar4 = ::::Npc[iVar2].m_MapY;
    iVar5 = ::::Npc[iVar2].m_MapX;
    iVar2 = ::::Npc[iVar2].m_RegionIndex;
    if (iVar2 != -1) {
      iVar8 = iVar9 / ::::SubWorld[iVar3].m_nCellWidth;
      iVar9 = iVar9 / ::::SubWorld[iVar3].m_nCellHeight;
      uVar15 = iVar8 - iVar9 >> 0x1f;
      iVar1 = ((iVar8 - iVar9 ^ uVar15) - uVar15) + (iVar9 + iVar8) * 4;
      nStartRegion = g_Random(9);
      nStep = 0;
      uVar16 = iVar5 - iVar4;
      local_18 = 0xfffffff0;
      iVar20 = iVar4 + iVar5;
      uVar15 = (int)(uVar16 + 0x10) >> 0x1f;
      uVar17 = (int)(iVar20 - 0x10U) >> 0x1f;
      uVar18 = (int)(iVar20 - 0x20U) >> 0x1f;
      do {
        iVar10 = nStep + nStartRegion;
        if (8 < iVar10) {
          nStartRegion = -nStep;
          iVar10 = 0;
        }
        switch(iVar10) {
        case 0:
          if (iVar5 - iVar8 < 0) {
            local_20 = 0;
            iVar10 = ::::SubWorld[iVar3].m_Region[iVar2].m_nConnectRegion[2];
            local_24 = 0x10;
joined_r0x080a5a64:
            if (-1 < iVar10) goto LAB_080a585a;
          }
          break;
        case 1:
          if ((int)0x10 < iVar8 + iVar5) {
            local_20 = 0;
            iVar10 = ::::SubWorld[iVar3].m_Region[iVar2].m_nConnectRegion[6];
            local_24 = 0xfffffff0;
            goto joined_r0x080a5a64;
          }
          break;
        case 2:
          if (iVar4 - iVar9 < 0) {
            local_24 = 0;
            iVar10 = ::::SubWorld[iVar3].m_Region[iVar2].m_nConnectRegion[4];
            local_20 = 0x20;
            goto joined_r0x080a5a64;
          }
          break;
        case 3:
          if (0x20 < iVar9 + iVar4) {
            local_24 = 0;
            iVar10 = ::::SubWorld[iVar3].m_Region[iVar2].m_nConnectRegion[0];
            local_20 = -0x20;
            goto joined_r0x080a5a64;
          }
          break;
        case 4:
          if ((int)(((uVar16 ^ (int)uVar16 >> 0x1f) - ((int)uVar16 >> 0x1f)) + 8 + iVar20 * 4) <
              iVar1) {
            iVar10 = ::::SubWorld[iVar3].m_Region[iVar2].m_nConnectRegion[3];
            local_24 = 0x10;
            local_20 = 0x20;
            goto joined_r0x080a5a64;
          }
          break;
        case 5:
          if ((int)(((iVar20 - 0x20U ^ uVar18) - uVar18) + ((iVar5 + 0x22) - iVar4) * 4) < iVar1) {
            local_24 = 0x10;
            iVar10 = ::::SubWorld[iVar3].m_Region[iVar2].m_nConnectRegion[1];
LAB_080a5aba:
            local_20 = -0x20;
            goto joined_r0x080a5a64;
          }
          break;
        case 6:
          if ((int)(((iVar20 - 0x10U ^ uVar17) - uVar17) + ((iVar4 + 0x12) - iVar5) * 4) < iVar1) {
            iVar10 = ::::SubWorld[iVar3].m_Region[iVar2].m_nConnectRegion[5];
            local_24 = 0xfffffff0;
            local_20 = 0x20;
            goto joined_r0x080a5a64;
          }
          break;
        case 7:
          if ((int)(((uVar16 + 0x10 ^ uVar15) - uVar15) + ((0x32 - iVar4) - iVar5) * 4) < iVar1) {
            iVar10 = ::::SubWorld[iVar3].m_Region[iVar2].m_nConnectRegion[7];
            local_24 = local_18;
            goto LAB_080a5aba;
          }
          break;
        case 8:
          if (iVar2 < 0) {
            return 0;
          }
          local_24 = 0;
          local_20 = 0;
          iVar10 = iVar2;
LAB_080a585a:
          for (pKVar6 = ::::SubWorld[iVar3].m_Region[iVar10].m_NpcList.m_pHead;
              pKVar6 != (KNode *)0x0; pKVar6 = pKVar6->m_pNext) {
                    /* Unresolved local var: int xDis@[???]
                       Unresolved local var: int yDis@[???]
                       Unresolved local var: int nDis@[???] */
            NVar11 = KNpcSet::GetRelation(&::::NpcSet,this->m_nIndex,(int)pKVar6[1]._vptr_KNode);
            if (((nRelation & NVar11) != 0) &&
               (BVar12 = KNpc::IsHide4Npc(::::Npc + (int)pKVar6[1]._vptr_KNode,this->m_nIndex),
               BVar12 == 0)) {
              pp_Var7 = pKVar6[1]._vptr_KNode;
              uVar13 = (::::Npc[(int)pp_Var7].m_MapX - iVar5) - local_24;
              uVar19 = (int)uVar13 >> 0x1f;
              iVar10 = (uVar19 ^ uVar13) - uVar19;
              if ((iVar10 <= iVar8) &&
                 ((uVar13 = (::::Npc[(int)pp_Var7].m_MapY - iVar4) - local_20,
                  uVar19 = (int)uVar13 >> 0x1f, iVar14 = (uVar19 ^ uVar13) - uVar19, iVar14 <= iVar9
                  && (uVar13 = iVar10 - iVar14 >> 0x1f,
                     (int)(((iVar10 - iVar14 ^ uVar13) - uVar13) + (iVar14 + iVar10) * 4) < iVar1)))
                 ) {
                return (int)pp_Var7;
              }
            }
          }
          break;
        default:
          goto switchD_080a5806_default;
        }
        nStep = nStep + 1;
      } while (nStep != 9);
    }
  }
switchD_080a5806_default:
  return 0;
}

// ============================================================================
// KNpcAI::GetNearestNpcByList
// Address : 0x080a5b10  |  Size: 1050 bytes
// Symbol  : _ZN6KNpcAI19GetNearestNpcByListEi
// ============================================================================
/* DWARF original prototype: int GetNearestNpcByList(KNpcAI * this, int nRelation) */

int __thiscall KNpcAI::GetNearestNpcByList(KNpcAI *this,int nRelation)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  KNode *pKVar5;
  NPC_RELATION NVar6;
  BOOL BVar7;
  uint uVar8;
  int iVar9;
  uint uVar10;
  uint uVar11;
  uint uVar12;
  uint uVar13;
  uint uVar14;
  int *piVar15;
  int iVar16;
  int local_48;
  int local_44;
  int nNpcY;
  _func_int_varargs **local_3c;
  int local_38;
  int local_34;
  DWORD local_30;
  int local_2c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nxRange@[???]
                       Unresolved local var: int nyRange@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nNpcX@[???]
                       Unresolved local var: int nNpcRegion@[???]
                       Unresolved local var: int nNpcFound@[???]
                       Unresolved local var: int nRangeDis@[???]
                       Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nStep@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nXOffset@[???]
                       Unresolved local var: int nYOffset@[???] */
  iVar1 = this->m_nIndex;
  local_44 = ::::Npc[iVar1].m_VisionRadius;
  if (0 < local_44) {
    iVar2 = ::::Npc[iVar1].m_SubWorldIndex;
    iVar3 = ::::Npc[iVar1].m_MapY;
    iVar4 = ::::Npc[iVar1].m_MapX;
    iVar1 = ::::Npc[iVar1].m_RegionIndex;
    if (-1 < iVar1) {
      local_48 = local_44 / ::::SubWorld[iVar2].m_nCellWidth;
      local_3c = (_func_int_varargs **)0x0;
      local_30 = 0;
      local_44 = local_44 / ::::SubWorld[iVar2].m_nCellHeight;
      uVar10 = local_48 - local_44 >> 0x1f;
      local_38 = ((local_48 - local_44 ^ uVar10) - uVar10) + (local_44 + local_48) * 4;
      uVar11 = iVar4 - iVar3;
      iVar16 = iVar3 + iVar4;
      uVar10 = (int)(uVar11 + 0x10) >> 0x1f;
      uVar12 = (int)(iVar16 - 0x10U) >> 0x1f;
      uVar13 = (int)(iVar16 - 0x20U) >> 0x1f;
      local_2c = 0;
      local_34 = 0;
      iVar9 = iVar1;
LAB_080a5c63:
      pKVar5 = ::::SubWorld[iVar2].m_Region[iVar9].m_NpcList.m_pHead;
joined_r0x080a5c7b:
      if (pKVar5 != (KNode *)0x0) {
        do {
                    /* Unresolved local var: int xDis@[???]
                       Unresolved local var: int yDis@[???]
                       Unresolved local var: int nDis@[???] */
          NVar6 = KNpcSet::GetRelation(&::::NpcSet,this->m_nIndex,(int)pKVar5[1]._vptr_KNode);
          if (((nRelation & NVar6) != 0) &&
             (BVar7 = KNpc::IsHide4Npc(::::Npc + (int)pKVar5[1]._vptr_KNode,this->m_nIndex),
             BVar7 == 0)) {
            uVar8 = (::::Npc[(int)pKVar5[1]._vptr_KNode].m_MapX - iVar4) - local_30;
            uVar14 = (int)uVar8 >> 0x1f;
            local_14 = (uVar14 ^ uVar8) - uVar14;
            if (local_14 <= local_48) {
              uVar8 = (::::Npc[(int)pKVar5[1]._vptr_KNode].m_MapY - iVar3) - local_2c;
              uVar14 = (int)uVar8 >> 0x1f;
              local_18 = (uVar14 ^ uVar8) - uVar14;
              if ((local_18 <= local_44) &&
                 (uVar8 = local_14 - local_18 >> 0x1f,
                 iVar9 = ((local_14 - local_18 ^ uVar8) - uVar8) + (local_18 + local_14) * 4,
                 iVar9 < local_38)) goto code_r0x080a5d42;
            }
          }
          pKVar5 = pKVar5->m_pNext;
          if (pKVar5 == (KNode *)0x0) break;
        } while( true );
      }
      goto LAB_080a5d79;
    }
  }
  local_3c = (_func_int_varargs **)0x0;
switchD_080a5d88_default:
  return (int)local_3c;
code_r0x080a5d42:
  piVar15 = &local_18;
  if (local_18 <= local_14) {
    piVar15 = &local_14;
  }
  local_48 = *piVar15;
  local_3c = pKVar5[1]._vptr_KNode;
  pKVar5 = pKVar5->m_pNext;
  local_44 = local_48;
  local_38 = iVar9;
  goto joined_r0x080a5c7b;
LAB_080a5d79:
  switch(local_34) {
  case 0:
    if ((iVar4 - local_48 < 0) &&
       (iVar9 = ::::SubWorld[iVar2].m_Region[iVar1].m_nConnectRegion[2], -1 < iVar9)) {
      local_30 = 0x10;
      goto LAB_080a5ebf;
    }
    break;
  case 1:
    if (((int)0x10 < local_48 + iVar4) &&
       (iVar9 = ::::SubWorld[iVar2].m_Region[iVar1].m_nConnectRegion[6], -1 < iVar9))
    goto code_r0x080a5eb9;
    break;
  case 2:
    if (iVar3 - local_44 < 0) {
      iVar9 = ::::SubWorld[iVar2].m_Region[iVar1].m_nConnectRegion[4];
      if (-1 < iVar9) {
        local_30 = 0;
        local_2c = 0x20;
        goto LAB_080a5ebf;
      }
LAB_080a5e5b:
      local_2c = 0x20;
    }
    break;
  case 3:
    if (0x20 < local_44 + iVar3) {
      iVar9 = ::::SubWorld[iVar2].m_Region[iVar1].m_nConnectRegion[0];
      if (-1 < iVar9) {
        local_30 = 0;
        local_2c = -0x20;
        goto LAB_080a5ebf;
      }
LAB_080a5e86:
      local_2c = -0x20;
    }
    break;
  case 4:
    if ((int)(((uVar11 ^ (int)uVar11 >> 0x1f) - ((int)uVar11 >> 0x1f)) + 8 + iVar16 * 4) < local_38)
    {
      iVar9 = ::::SubWorld[iVar2].m_Region[iVar1].m_nConnectRegion[3];
      if (iVar9 < 0) goto LAB_080a5e5b;
      local_30 = 0x10;
      local_2c = 0x20;
      goto LAB_080a5ebf;
    }
    break;
  case 5:
    if ((int)(((iVar16 - 0x20U ^ uVar13) - uVar13) + ((iVar4 + 0x22) - iVar3) * 4) < local_38) {
      iVar9 = ::::SubWorld[iVar2].m_Region[iVar1].m_nConnectRegion[1];
      if (iVar9 < 0) goto LAB_080a5e86;
      local_30 = 0x10;
      local_2c = -0x20;
      goto LAB_080a5ebf;
    }
    break;
  case 6:
    if ((int)(((iVar16 - 0x10U ^ uVar12) - uVar12) + ((iVar3 + 0x12) - iVar4) * 4) < local_38) {
      iVar9 = ::::SubWorld[iVar2].m_Region[iVar1].m_nConnectRegion[5];
      if (iVar9 < 0) goto LAB_080a5e5b;
      local_30 = 0xfffffff0;
      local_2c = 0x20;
      goto LAB_080a5ebf;
    }
    break;
  case 7:
    if ((int)(((uVar11 + 0x10 ^ uVar10) - uVar10) + ((0x32 - iVar4) - iVar3) * 4) < local_38) {
      iVar9 = ::::SubWorld[iVar2].m_Region[iVar1].m_nConnectRegion[7];
      if (iVar9 < 0) goto LAB_080a5e86;
      local_30 = 0xfffffff0;
      local_2c = -0x20;
      goto LAB_080a5ebf;
    }
    break;
  default:
    goto switchD_080a5d88_default;
  }
  local_34 = local_34 + 1;
  goto LAB_080a5d79;
code_r0x080a5eb9:
  local_30 = 0xfffffff0;
LAB_080a5ebf:
  local_34 = local_34 + 1;
  goto LAB_080a5c63;
}

// ============================================================================
// KNpcAI::ProcessAIType08
// Address : 0x080a5f30  |  Size: 410 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType08Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType08(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType08(KNpcAI *this)

{
  int iVar1;
  int iVar2;
  UINT nMax;
  int iVar3;
  int iVar4;
  KNpc *pKVar5;
  UINT UVar6;
  UINT UVar7;
  UINT UVar8;
  int iVar9;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nX@[???]
                       Unresolved local var: int nY@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  pKVar5 = ::::Npc;
  iVar1 = this->m_nIndex;
  iVar2 = ::::Npc[iVar1].m_AiParam[0];
  if ((iVar2 != 0) && (::::Npc[iVar1].m_AiParam[1] != 0)) {
    UVar6 = g_Random(::::Npc[iVar1].m_AiParam[2]);
    nMax = pKVar5[iVar1].m_AiParam[2];
    iVar3 = pKVar5[iVar1].m_AiParam[1];
    UVar7 = g_Random(nMax);
    iVar4 = pKVar5[iVar1].m_AiParam[2];
    UVar8 = g_Random(100);
    if ((int)UVar8 < pKVar5[iVar1].m_AiParam[3]) {
      KNpc::SetActiveSkill(::::Npc + this->m_nIndex,1);
    }
    else {
      iVar9 = pKVar5[iVar1].m_AiParam[3] + pKVar5[iVar1].m_AiParam[4];
      if ((int)UVar8 < iVar9) {
        KNpc::SetActiveSkill(::::Npc + this->m_nIndex,2);
      }
      else {
        iVar9 = iVar9 + pKVar5[iVar1].m_AiParam[5];
        if ((int)UVar8 < iVar9) {
          KNpc::SetActiveSkill(::::Npc + this->m_nIndex,3);
        }
        else if ((int)UVar8 < iVar9 + pKVar5[iVar1].m_AiParam[6]) {
          KNpc::SetActiveSkill(::::Npc + this->m_nIndex,4);
        }
      }
    }
    KNpc::SendCommand(::::Npc + this->m_nIndex,do_skill,::::Npc[this->m_nIndex].m_ActiveSkillID,
                      (iVar2 - (int)nMax / 2) + UVar6,(iVar3 - iVar4 / 2) + UVar7);
  }
  return;
}

// ============================================================================
// KNpcAI::ProcessPlayer
// Address : 0x080a60d0  |  Size: 309 bytes
// Symbol  : _ZN6KNpcAI13ProcessPlayerEv
// ============================================================================
/* DWARF original prototype: void ProcessPlayer(KNpcAI * this) */

void __thiscall KNpcAI::ProcessPlayer(KNpcAI *this)

{
  int iVar1;
  int iVar2;
  int local_14;
  int local_10;
  
                    /* Unresolved local var: int nCurTime@[???]
                       Unresolved local var: int nPlayerIdx@[???] */
  iVar2 = this->m_nIndex;
  if (::::Npc[iVar2].m_NextAITime <=
      (int)::::SubWorld[::::Npc[iVar2].m_SubWorldIndex].m_dwCurrentTime) {
    ::::Npc[iVar2].m_NextAITime =
         ::::SubWorld[::::Npc[iVar2].m_SubWorldIndex].m_dwCurrentTime + 0x14;
    iVar2 = KNpc::GetPlayerIdx(::::Npc + this->m_nIndex);
    if ((iVar2 != 0) && (::::Player[iVar2].m_BuyInfo.m_nBuyIdx != -1)) {
                    /* Unresolved local var: int nx@[???]
                       Unresolved local var: int ny@[???] */
      iVar1 = this->m_nIndex;
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar1].m_SubWorldIndex,::::Npc[iVar1].m_RegionIndex,
                         ::::Npc[iVar1].m_MapX,::::Npc[iVar1].m_MapY,::::Npc[iVar1].m_OffX,
                         ::::Npc[iVar1].m_OffY,&local_10,&local_14);
      if ((::::Player[iVar2].m_BuyInfo.m_SubWorldID != ::::Npc[this->m_nIndex].m_SubWorldIndex) ||
         (local_10 = local_10 - ::::Player[iVar2].m_BuyInfo.m_nMpsX,
         local_14 = local_14 - ::::Player[iVar2].m_BuyInfo.m_nMpsY,
         500000 < local_14 * local_14 + local_10 * local_10)) {
        ::::Player[iVar2].m_BuyInfo.m_nBuyIdx = -1;
        return;
      }
    }
  }
  return;
}

// ============================================================================
// KNpcAI::CommonAction
// Address : 0x080a6210  |  Size: 274 bytes
// Symbol  : _ZN6KNpcAI12CommonActionEv
// ============================================================================
/* DWARF original prototype: void CommonAction(KNpcAI * this) */

void __thiscall KNpcAI::CommonAction(KNpcAI *this)

{
  UINT UVar1;
  KNpc *this_00;
  UINT UVar2;
  UINT UVar3;
  
                    /* Unresolved local var: int nOffX@[???]
                       Unresolved local var: int nOffY@[???] */
  if (::::Npc[this->m_nIndex].m_Kind == 3) {
    KNpc::SendCommand(::::Npc + this->m_nIndex,do_stand,0,0,0);
    return;
  }
  UVar3 = 0;
  UVar1 = g_Random(100);
  UVar2 = 0;
  if (0x4f < (int)UVar1) {
    UVar3 = g_Random(::::Npc[this->m_nIndex].m_CurrentActiveRadius / 2);
    UVar2 = g_Random(::::Npc[this->m_nIndex].m_CurrentActiveRadius / 2);
    if ((UVar3 & 1) != 0) {
      UVar3 = -UVar3;
    }
    if ((UVar2 & 1) != 0) {
      UVar2 = -UVar2;
    }
  }
  this_00 = ::::Npc + this->m_nIndex;
  KNpc::SendCommand(this_00,do_walk,UVar3 + this_00->m_OriginX,UVar2 + this_00->m_OriginY,0);
  return;
}

// ============================================================================
// KNpcAI::Flee
// Address : 0x080a6330  |  Size: 356 bytes
// Symbol  : _ZN6KNpcAI4FleeEi
// ============================================================================
/* DWARF original prototype: void Flee(KNpcAI * this, int nIdx) */

void __thiscall KNpcAI::Flee(KNpcAI *this,int nIdx)

{
  int iVar1;
  int iVar2;
  int local_20;
  int x2;
  int y1;
  int x1;
  
                    /* Unresolved local var: int y2@[???]
                       Unresolved local var: int xHeft@[???]
                       Unresolved local var: int yHeft@[???] */
  iVar1 = this->m_nIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar1].m_SubWorldIndex,::::Npc[iVar1].m_RegionIndex,
                     ::::Npc[iVar1].m_MapX,::::Npc[iVar1].m_MapY,::::Npc[iVar1].m_OffX,
                     ::::Npc[iVar1].m_OffY,&x1,&y1);
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nIdx].m_SubWorldIndex,::::Npc[nIdx].m_RegionIndex,
                     ::::Npc[nIdx].m_MapX,::::Npc[nIdx].m_MapY,::::Npc[nIdx].m_OffX,
                     ::::Npc[nIdx].m_OffY,&x2,&local_20);
  iVar1 = (x1 << 10) / (x1 + 1 + y1);
  if (x2 < x1) {
    iVar2 = iVar1 * 100 >> 10;
  }
  else {
    iVar2 = -(iVar1 * 100 >> 10);
  }
  x1 = iVar2 + x1;
  if (local_20 < y1) {
    iVar1 = (0x400 - iVar1) * 100 >> 10;
  }
  else {
    iVar1 = -((0x400 - iVar1) * 100 >> 10);
  }
  y1 = iVar1 + y1;
  KNpc::SendCommand(::::Npc + this->m_nIndex,do_walk,x1,y1,0);
  return;
}

// ============================================================================
// KNpcAI::KeepActiveRange
// Address : 0x080a64a0  |  Size: 282 bytes
// Symbol  : _ZN6KNpcAI15KeepActiveRangeEv
// ============================================================================
/* DWARF original prototype: BOOL KeepActiveRange(KNpcAI * this) */

BOOL __thiscall KNpcAI::KeepActiveRange(KNpcAI *this)

{
  int iVar1;
  int iVar2;
  KNpc *this_00;
  int iVar3;
  int y;
  int x;
  
                    /* Unresolved local var: int nRangeSquare@[???] */
  iVar1 = this->m_nIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar1].m_SubWorldIndex,::::Npc[iVar1].m_RegionIndex,
                     ::::Npc[iVar1].m_MapX,::::Npc[iVar1].m_MapY,::::Npc[iVar1].m_OffX,
                     ::::Npc[iVar1].m_OffY,&x,&y);
  iVar3 = this->m_nIndex;
  iVar2 = ::::Npc[iVar3].m_OriginX - x;
  iVar1 = ::::Npc[iVar3].m_OriginY - y;
  iVar1 = iVar1 * iVar1 + iVar2 * iVar2;
  iVar2 = ::::Npc[iVar3].m_ActiveRadius;
  if (iVar2 * iVar2 < iVar1) {
    ::::Npc[iVar3].m_CurrentActiveRadius = iVar2 >> 1;
    iVar3 = this->m_nIndex;
  }
  this_00 = ::::Npc + iVar3;
  if (this_00->m_CurrentActiveRadius * this_00->m_CurrentActiveRadius < iVar1) {
    KNpc::SendCommand(this_00,do_walk,this_00->m_OriginX,this_00->m_OriginY,0);
    return 1;
  }
  this_00->m_CurrentActiveRadius = this_00->m_ActiveRadius;
  return 0;
}

// ============================================================================
// KNpcAI::PartnerBraveFindAim2
// Address : 0x080a65c0  |  Size: 2650 bytes
// Symbol  : _ZN6KNpcAI20PartnerBraveFindAim2Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int PartnerBraveFindAim2(KNpcAI * this) */

int __thiscall KNpcAI::PartnerBraveFindAim2(KNpcAI *this)

{
  _Rb_tree_node_base *p_Var1;
  KPartner *pKVar2;
  KPlayer *pKVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  KRegion *pKVar7;
  KNode *pKVar8;
  _func_int_varargs **pp_Var9;
  int iVar10;
  int iVar11;
  int iVar12;
  BOOL BVar13;
  uint uVar14;
  _Rb_tree_node_base *p_Var15;
  NPC_RELATION NVar16;
  _Rb_tree_node_base *p_Var17;
  int iVar18;
  uint uVar19;
  uint uVar20;
  uint uVar21;
  uint uVar22;
  int iVar23;
  int iVar24;
  int iVar25;
  uint uVar26;
  int iVar27;
  _Rb_tree_node_base *p_Var28;
  KPlayer *pPlayer;
  int local_a8;
  int local_98;
  DWORD local_94;
  int local_90;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_74;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_6c;
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_64;
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_4c;
  pair<const_int,int> local_34;
  pair<const_int,int> local_2c;
  int local_24;
  int local_20;
  int local_1c;
  int local_18 [2];
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???]
                       Unresolved local var: int nxRange@[???]
                       Unresolved local var: int nyRange@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nPlayerX@[???]
                       Unresolved local var: int nPlayerY@[???]
                       Unresolved local var: int nPlayerRegion@[???]
                       Unresolved local var: int nPartnerX@[???]
                       Unresolved local var: int nPartnerY@[???]
                       Unresolved local var: int nPartnerRegion@[???]
                       Unresolved local var: int nPartner2PlayerX@[???]
                       Unresolved local var: int nPartner2PlayerY@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpPlayerfound@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpNpcFound@[???]
                       Unresolved local var: int nRangeDis@[???]
                       Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nStep@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nXOffset@[???]
                       Unresolved local var: int nYOffset@[???]
                       Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                        */
  if (::::Npc[this->m_nIndex].m_ActiveRadius < 1) {
    return 0;
  }
  pKVar2 = ::::Npc[this->m_nIndex].m_pPartner;
  if (pKVar2 == (KPartner *)0x0) {
    return 0;
  }
  pKVar3 = pKVar2->m_pPlayer;
  if (pKVar3 == (KPlayer *)0x0) {
    return 0;
  }
  iVar10 = KPlayerPK::GetEnmityPKState(&pKVar3->m_cPK);
  if (iVar10 == 2) {
                    /* Unresolved local var: int nEnmityAim@[???] */
    iVar10 = KPlayerPK::GetEnmityPKAim(&pKVar3->m_cPK);
    iVar10 = ::::Player[iVar10].m_nIndex;
    if (iVar10 < 1) {
      iVar25 = this->m_nIndex;
    }
    else {
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
      iVar25 = this->m_nIndex;
      if (((0 < iVar25) && (-1 < ::::Npc[iVar10].m_RegionIndex)) &&
         (-1 < ::::Npc[iVar25].m_RegionIndex)) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar25].m_SubWorldIndex,
                           ::::Npc[iVar25].m_RegionIndex,::::Npc[iVar25].m_MapX,
                           ::::Npc[iVar25].m_MapY,::::Npc[iVar25].m_OffX,::::Npc[iVar25].m_OffY,
                           local_18,&local_1c);
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar10].m_SubWorldIndex,
                           ::::Npc[iVar10].m_RegionIndex,::::Npc[iVar10].m_MapX,
                           ::::Npc[iVar10].m_MapY,::::Npc[iVar10].m_OffX,::::Npc[iVar10].m_OffY,
                           &local_20,&local_24);
        iVar25 = this->m_nIndex;
        if ((local_1c - local_24) * (local_1c - local_24) +
            (local_18[0] - local_20) * (local_18[0] - local_20) <=
            ::::Npc[iVar25].m_ActiveRadius * ::::Npc[iVar25].m_ActiveRadius) {
          BVar13 = KNpc::IsHide4Npc(::::Npc + iVar10,iVar25);
          if (BVar13 == 0) {
            BVar13 = KFightPartner::TargetCircle::IsDoIt
                               ((TargetCircle *)&pKVar2[0x1d].m_eType,iVar10);
            if (BVar13 != 0) {
              return iVar10;
            }
            iVar25 = this->m_nIndex;
          }
          else {
            iVar25 = this->m_nIndex;
          }
        }
      }
    }
  }
  else {
    iVar25 = this->m_nIndex;
  }
  iVar10 = ::::Npc[iVar25].m_SubWorldIndex;
  iVar4 = pKVar3->m_nIndex;
  iVar24 = ::::SubWorld[iVar10].m_nCellWidth;
  iVar12 = ::::SubWorld[iVar10].m_nCellHeight;
  iVar5 = ::::Npc[iVar4].m_MapX;
  iVar6 = ::::Npc[iVar4].m_MapY;
  iVar4 = ::::Npc[iVar4].m_RegionIndex;
  iVar23 = ::::Npc[iVar25].m_MapY;
  local_a8 = ::::Npc[iVar25].m_MapX;
  iVar11 = ::::Npc[iVar25].m_RegionIndex;
  if ((iVar4 < 0) || (iVar11 < 0)) {
    return 0;
  }
  if (iVar4 == iVar11) goto LAB_080a6740;
  pKVar7 = ::::SubWorld[iVar10].m_Region;
  if (pKVar7[iVar4].m_nConnectRegion[0] == iVar11) {
LAB_080a673e:
    iVar23 = iVar23 + iVar12;
  }
  else {
    if (pKVar7[iVar4].m_nConnectRegion[1] == iVar11) {
      iVar23 = iVar23 + iVar12;
      local_a8 = local_a8 - iVar24;
      goto LAB_080a6740;
    }
    if (pKVar7[iVar4].m_nConnectRegion[2] == iVar11) {
      local_a8 = local_a8 - iVar24;
      goto LAB_080a6740;
    }
    if (pKVar7[iVar4].m_nConnectRegion[3] == iVar11) {
      iVar23 = iVar23 - iVar12;
      local_a8 = local_a8 - iVar24;
      goto LAB_080a6740;
    }
    if (pKVar7[iVar4].m_nConnectRegion[4] != iVar11) {
      if (pKVar7[iVar4].m_nConnectRegion[5] != iVar11) {
        if (pKVar7[iVar4].m_nConnectRegion[6] == iVar11) {
          local_a8 = local_a8 + iVar24;
          goto LAB_080a6740;
        }
        if (pKVar7[iVar4].m_nConnectRegion[7] != iVar11) goto LAB_080a6740;
        local_a8 = local_a8 + iVar24;
        goto LAB_080a673e;
      }
      local_a8 = local_a8 + iVar24;
    }
    iVar23 = iVar23 - iVar12;
  }
LAB_080a6740:
  uVar26 = iVar5 - iVar6;
  p_Var28 = &local_4c._M_impl._M_header;
  local_4c._M_impl._M_node_count = 0;
  local_4c._M_impl._M_header._M_color = _S_red;
  local_4c._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_64._M_impl._M_node_count = 0;
  local_64._M_impl._M_header._M_color = _S_red;
  local_64._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  iVar11 = ::::Npc[iVar25].m_ActiveRadius / iVar24 + 1;
  p_Var1 = &local_64._M_impl._M_header;
  iVar12 = ::::Npc[iVar25].m_ActiveRadius / iVar12 + 1;
  uVar19 = iVar11 - iVar12 >> 0x1f;
  iVar25 = ((iVar11 - iVar12 ^ uVar19) - uVar19) + (iVar12 + iVar11) * 4;
  uVar19 = (int)(uVar26 + 0x10) >> 0x1f;
  iVar27 = iVar6 + iVar5;
  uVar20 = (int)(iVar27 - 0x10U) >> 0x1f;
  local_90 = 0;
  uVar21 = (int)(iVar27 - 0x20U) >> 0x1f;
  local_98 = 0;
  local_94 = 0;
  iVar24 = iVar4;
  local_64._M_impl._M_header._M_left = p_Var1;
  local_64._M_impl._M_header._M_right = p_Var1;
  local_4c._M_impl._M_header._M_left = p_Var28;
  local_4c._M_impl._M_header._M_right = p_Var28;
LAB_080a68e1:
  p_Var15 = local_4c._M_impl._M_header._M_left;
  for (pKVar8 = ::::SubWorld[iVar10].m_Region[iVar24].m_NpcList.m_pHead;
      local_4c._M_impl._M_header._M_left = p_Var15, pKVar8 != (KNode *)0x0; pKVar8 = pKVar8->m_pNext
      ) {
                    /* Unresolved local var: int xDis@[???]
                       Unresolved local var: int yDis@[???]
                       Unresolved local var: int nDis@[???] */
    pp_Var9 = pKVar8[1]._vptr_KNode;
                    /* try { // try from 080a6939 to 080a6a9b has its CatchHandler @ 080a6fec */
    if (((pp_Var9 != (_func_int_varargs **)pKVar3->m_nIndex) &&
        (pp_Var9 != (_func_int_varargs **)this->m_nIndex)) &&
       (BVar13 = KNpc::IsHide4Npc(::::Npc + (int)pp_Var9,this->m_nIndex), BVar13 == 0)) {
      pp_Var9 = pKVar8[1]._vptr_KNode;
      uVar14 = (::::Npc[(int)pp_Var9].m_MapX - iVar5) - local_94;
      uVar22 = (int)uVar14 >> 0x1f;
      iVar24 = (uVar22 ^ uVar14) - uVar22;
      if (((iVar24 <= iVar11) &&
          (uVar14 = (::::Npc[(int)pp_Var9].m_MapY - iVar6) - local_90, uVar22 = (int)uVar14 >> 0x1f,
          iVar18 = (uVar22 ^ uVar14) - uVar22, iVar18 <= iVar12)) &&
         (uVar14 = iVar24 - iVar18 >> 0x1f,
         iVar24 = ((iVar24 - iVar18 ^ uVar14) - uVar14) + (iVar18 + iVar24) * 4, iVar24 < iVar25)) {
        uVar14 = (local_a8 - iVar5) - (iVar23 - iVar6);
        uVar22 = (int)uVar14 >> 0x1f;
        iVar24 = ((uVar14 ^ uVar22) - uVar22) + ((iVar23 - iVar6) + (local_a8 - iVar5)) * 4 + iVar24
        ;
        if (::::Npc[(int)pp_Var9].m_Kind == 0) {
          local_34.first = iVar24;
          local_34.second = (int)pp_Var9;
          std::
          _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
          ::insert_unique(&local_6c,&local_64,&local_34);
        }
        else {
                    /* try { // try from 080a6ae8 to 080a6b70 has its CatchHandler @ 080a6fec */
          NVar16 = KNpcSet::GetRelation(&::::NpcSet,this->m_nIndex,(int)pp_Var9);
          if ((NVar16 & relation_enemy) != 0) {
            local_2c.second = (int)pKVar8[1]._vptr_KNode;
            local_2c.first = iVar24;
            std::
            _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
            ::insert_unique(&local_74,&local_4c,&local_2c);
          }
        }
      }
    }
    p_Var15 = local_4c._M_impl._M_header._M_left;
  }
  do {
    switch(local_98) {
    case 0:
      if ((iVar5 - iVar11 < 0) &&
         (iVar24 = ::::SubWorld[iVar10].m_Region[iVar4].m_nConnectRegion[2], -1 < iVar24))
      goto code_r0x080a6f8c;
      break;
    case 1:
      if (((int)0x10 < iVar11 + iVar5) &&
         (iVar24 = ::::SubWorld[iVar10].m_Region[iVar4].m_nConnectRegion[6], -1 < iVar24)) {
        local_94 = 0xfffffff0;
        goto LAB_080a6d76;
      }
      break;
    case 2:
      if (iVar6 - iVar12 < 0) {
        iVar24 = ::::SubWorld[iVar10].m_Region[iVar4].m_nConnectRegion[4];
        if (-1 < iVar24) {
          local_94 = 0;
          local_90 = 0x20;
          goto LAB_080a6d76;
        }
LAB_080a6da4:
        local_90 = 0x20;
      }
      break;
    case 3:
      if (0x20 < iVar12 + iVar6) {
        iVar24 = ::::SubWorld[iVar10].m_Region[iVar4].m_nConnectRegion[0];
        if (-1 < iVar24) {
          local_94 = 0;
          local_90 = -0x20;
          goto LAB_080a6d76;
        }
LAB_080a6dde:
        local_90 = -0x20;
      }
      break;
    case 4:
      if ((int)(((uVar26 ^ (int)uVar26 >> 0x1f) - ((int)uVar26 >> 0x1f)) + 8 + iVar27 * 4) < iVar25)
      {
        iVar24 = ::::SubWorld[iVar10].m_Region[iVar4].m_nConnectRegion[3];
        if (iVar24 < 0) goto LAB_080a6da4;
        local_90 = 0x20;
        local_94 = 0x10;
        goto LAB_080a6d76;
      }
      break;
    case 5:
      if ((int)(((iVar27 - 0x20U ^ uVar21) - uVar21) + ((iVar5 + 0x22) - iVar6) * 4) < iVar25) {
        iVar24 = ::::SubWorld[iVar10].m_Region[iVar4].m_nConnectRegion[1];
        if (iVar24 < 0) goto LAB_080a6dde;
        local_90 = -0x20;
        local_94 = 0x10;
        goto LAB_080a6d76;
      }
      break;
    case 6:
      if ((int)(((iVar27 - 0x10U ^ uVar20) - uVar20) + ((iVar6 + 0x12) - iVar5) * 4) < iVar25) {
        iVar24 = ::::SubWorld[iVar10].m_Region[iVar4].m_nConnectRegion[5];
        if (iVar24 < 0) goto LAB_080a6da4;
        local_90 = 0x20;
        local_94 = 0xfffffff0;
        goto LAB_080a6d76;
      }
      break;
    case 7:
      if ((int)(((uVar26 + 0x10 ^ uVar19) - uVar19) + ((0x32 - iVar6) - iVar5) * 4) < iVar25) {
        iVar24 = ::::SubWorld[iVar10].m_Region[iVar4].m_nConnectRegion[7];
        if (iVar24 < 0) goto LAB_080a6dde;
        local_90 = -0x20;
        local_94 = 0xfffffff0;
        goto LAB_080a6d76;
      }
      break;
    default:
      p_Var17 = local_64._M_impl._M_header._M_left;
      if (p_Var28 == p_Var15) goto joined_r0x080a6b25;
      goto LAB_080a6a8d;
    }
    local_98 = local_98 + 1;
  } while( true );
  while( true ) {
    p_Var15 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var15);
    p_Var17 = local_64._M_impl._M_header._M_left;
    if (p_Var28 == p_Var15) break;
LAB_080a6a8d:
    BVar13 = KFightPartner::TargetCircle::IsDoIt
                       ((TargetCircle *)&pKVar2[0x1d].m_eType,(int)p_Var15[1]._M_parent);
    if (BVar13 != 0) goto LAB_080a6aa0;
  }
joined_r0x080a6b25:
  do {
    p_Var15 = p_Var17;
    if (p_Var1 == p_Var15) break;
    NVar16 = KNpcSet::GetRelation(&::::NpcSet,this->m_nIndex,(int)p_Var15[1]._M_parent);
    if (((NVar16 & relation_enemy) != 0) &&
       (BVar13 = KFightPartner::TargetCircle::IsDoIt
                           ((TargetCircle *)&pKVar2[0x1d].m_eType,(int)p_Var15[1]._M_parent),
       BVar13 != 0)) goto LAB_080a6aa0;
    p_Var17 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var15);
  } while( true );
  p_Var28 = (_Rb_tree_node_base *)0x0;
  goto LAB_080a6aa3;
code_r0x080a6f8c:
  local_94 = 0x10;
LAB_080a6d76:
  local_98 = local_98 + 1;
  goto LAB_080a68e1;
LAB_080a6aa0:
  p_Var28 = p_Var15[1]._M_parent;
LAB_080a6aa3:
                    /* try { // try from 080a6ab0 to 080a6ab4 has its CatchHandler @ 080a6fd6 */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_64,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_64._M_impl._M_header._M_parent);
                    /* try { // try from 080a6ac2 to 080a6ac6 has its CatchHandler @ 080a6fcc */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_4c,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_4c._M_impl._M_header._M_parent);
  return (int)p_Var28;
}

// ============================================================================
// KNpcAI::KeepAttackRange
// Address : 0x080a7020  |  Size: 672 bytes
// Symbol  : _ZN6KNpcAI15KeepAttackRangeEii
// ============================================================================
/* DWARF original prototype: void KeepAttackRange(KNpcAI * this, int nEnemy, int nRange) */

void __thiscall KNpcAI::KeepAttackRange(KNpcAI *this,int nEnemy,int nRange)

{
  double __x;
  UINT UVar1;
  INT IVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  double dVar6;
  INT local_34;
  int local_2c;
  int nY2;
  int nX2;
  int nY1;
  int nX1;
  
                    /* Unresolved local var: int nDir@[???]
                       Unresolved local var: int nWantX@[???]
                       Unresolved local var: int nWantY@[???]
                       Unresolved local var: int nRand@[???]
                       Unresolved local var: int nOffX@[???]
                       Unresolved local var: int nOffY@[???] */
  iVar4 = this->m_nIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                     ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                     ::::Npc[iVar4].m_OffY,&nX1,&nY1);
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nEnemy].m_SubWorldIndex,::::Npc[nEnemy].m_RegionIndex,
                     ::::Npc[nEnemy].m_MapX,::::Npc[nEnemy].m_MapY,::::Npc[nEnemy].m_OffX,
                     ::::Npc[nEnemy].m_OffY,&nX2,&nY2);
  iVar5 = nY2 - nY1;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
  local_34 = -1;
  iVar4 = nX2 - nX1;
  if (iVar4 != 0 || iVar5 != 0) {
    __x = (double)(iVar5 * iVar5 + iVar4 * iVar4);
    dVar6 = SQRT(__x);
    if (NAN(dVar6)) {
      dVar6 = sqrt(__x);
    }
    local_34 = -1;
    if ((int)ROUND(dVar6) != 0) {
                    /* Unresolved local var: int i@[???] */
      iVar3 = (iVar5 * 0x400) / (int)ROUND(dVar6);
      local_2c = -1;
      iVar5 = 0;
      for (local_34 = 0; iVar3 <= ::::g_nSin[local_34]; local_34 = local_34 + 1) {
        if (local_34 + 1 == 0x20) goto LAB_080a7275;
        local_2c = local_34;
        iVar5 = iVar5 + 4;
      }
      iVar5 = local_2c * 4;
      local_34 = local_2c;
LAB_080a7275:
      if (*(int *)(iVar5 + (int)::::g_nSin) != iVar3) {
        local_34 = local_34 +
                   (uint)(iVar3 - *(int *)((int)::::g_nSin + iVar5 + 4) <
                         *(int *)(iVar5 + (int)::::g_nSin) - iVar3);
      }
      if ((-1 < iVar4) && (local_34 != 0)) {
        local_34 = 0x40 - local_34;
      }
    }
  }
  UVar1 = g_Random(4);
  IVar2 = g_InternalDirSinCos(::::g_nCos,local_34,0x40);
  iVar5 = IVar2 * nRange >> 10;
  IVar2 = g_InternalDirSinCos(::::g_nSin,local_34,0x40);
  iVar4 = IVar2 * nRange >> 10;
  if (UVar1 != 2) {
    if (UVar1 != 3) {
      if (UVar1 == 1) {
        iVar5 = -iVar5;
      }
      goto LAB_080a717e;
    }
    iVar5 = -iVar5;
  }
  iVar4 = -iVar4;
LAB_080a717e:
  KNpc::SendCommand(::::Npc + this->m_nIndex,do_walk,iVar5 + nX2,iVar4 + nY2,0);
  return;
}

// ============================================================================
// KNpcAI::FollowAttack
// Address : 0x080a72c0  |  Size: 1024 bytes
// Symbol  : _ZN6KNpcAI12FollowAttackEi
// ============================================================================
/* DWARF original prototype: BOOL FollowAttack(KNpcAI * this, int i) */

BOOL __thiscall KNpcAI::FollowAttack(KNpcAI *this,int i)

{
  double __x;
  int iVar1;
  INT IVar2;
  INT IVar3;
  int iVar4;
  BOOL BVar5;
  double dVar6;
  int local_38;
  INT local_34;
  int local_2c;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nDisSquare@[???]
                       Unresolved local var: int nX1@[???]
                       Unresolved local var: int nY1@[???]
                       Unresolved local var: int nX2@[???]
                       Unresolved local var: int nY2@[???]
                       Unresolved local var: int nDir@[???]
                       Unresolved local var: int nAttackRadius@[???]
                       Unresolved local var: int nWantX@[???]
                       Unresolved local var: int nWantY@[???] */
  if (((::::Npc[i].m_RegionIndex < 0) || (::::Npc[i].m_eDoing == do_death)) ||
     (::::Npc[i].m_eDoing == do_revive)) {
    BVar5 = 0;
  }
  else {
    iVar1 = KNpcSet::GetDistanceSquare(this->m_nIndex,i);
    if (0x400 < iVar1) {
      iVar4 = this->m_nIndex;
      if (iVar1 < ::::Npc[iVar4].m_CurrentAttackRadius * ::::Npc[iVar4].m_CurrentAttackRadius) {
                    /* Unresolved local var: int nDisSquare@[???] */
        iVar1 = KNpcSet::GetDistanceSquare(i,iVar4);
        if (iVar1 < 1) {
          iVar4 = this->m_nIndex;
        }
        else {
          iVar4 = this->m_nIndex;
          if (iVar1 < ::::Npc[iVar4].m_VisionRadius * ::::Npc[iVar4].m_VisionRadius) {
            BVar5 = KNpc::IsHide4Npc(::::Npc + i,iVar4);
            if (BVar5 == 0) {
              KNpc::SendCommand(::::Npc + this->m_nIndex,do_skill,
                                ::::Npc[this->m_nIndex].m_ActiveSkillID,-1,i);
              return 1;
            }
            iVar4 = this->m_nIndex;
          }
        }
      }
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                         ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                         ::::Npc[iVar4].m_OffY,&local_14,&local_18);
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[i].m_SubWorldIndex,::::Npc[i].m_RegionIndex,
                         ::::Npc[i].m_MapX,::::Npc[i].m_MapY,::::Npc[i].m_OffX,::::Npc[i].m_OffY,
                         &local_1c,&local_20);
      local_18 = local_20 - local_18;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
      local_34 = -1;
      local_38 = local_1c;
      local_14 = local_1c - local_14;
      if (local_14 != 0 || local_18 != 0) {
        __x = (double)(local_18 * local_18 + local_14 * local_14);
        dVar6 = SQRT(__x);
        if (NAN(dVar6)) {
          dVar6 = sqrt(__x);
          local_38 = local_1c;
        }
        local_34 = -1;
        if ((int)ROUND(dVar6) != 0) {
                    /* Unresolved local var: int i@[???] */
          iVar4 = (local_18 * 0x400) / (int)ROUND(dVar6);
          local_2c = -1;
          iVar1 = 0;
          for (local_34 = 0; iVar4 <= ::::g_nSin[local_34]; local_34 = local_34 + 1) {
            if (local_34 + 1 == 0x20) goto LAB_080a75e0;
            local_2c = local_34;
            iVar1 = iVar1 + 4;
          }
          iVar1 = local_2c * 4;
          local_34 = local_2c;
LAB_080a75e0:
          if (*(int *)((int)::::g_nSin + iVar1) != iVar4) {
            local_34 = local_34 +
                       (uint)(iVar4 - *(int *)((int)::::g_nSin + iVar1 + 4) <
                             *(int *)((int)::::g_nSin + iVar1) - iVar4);
          }
          if ((-1 < local_14) && (local_34 != 0)) {
            local_34 = 0x40 - local_34;
          }
        }
      }
      iVar1 = ::::Npc[this->m_nIndex].m_CurrentVisionRadius;
      if (::::Npc[this->m_nIndex].m_CurrentAttackRadius <
          ::::Npc[this->m_nIndex].m_CurrentVisionRadius) {
        iVar1 = ::::Npc[this->m_nIndex].m_CurrentAttackRadius;
      }
      IVar2 = g_InternalDirSinCos(::::g_nCos,local_34,0x40);
      IVar3 = g_InternalDirSinCos(::::g_nSin,local_34,0x40);
      KNpc::SendCommand(::::Npc + this->m_nIndex,do_walk,local_38 - (IVar2 * (iVar1 >> 1) >> 10),
                        local_20 - (IVar3 * (iVar1 >> 1) >> 10),0);
      return 1;
    }
    KeepAttackRange(this,i,::::Npc[this->m_nIndex].m_CurrentWalkSpeed + 0x20);
    BVar5 = 1;
  }
  return BVar5;
}

// ============================================================================
// KNpcAI::ProcessAIType09
// Address : 0x080a76c0  |  Size: 1342 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType09Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType09(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType09(KNpcAI *this)

{
  KNpc *pKVar1;
  int *piVar2;
  int iVar3;
  double __x;
  BOOL BVar4;
  UINT UVar5;
  INT IVar6;
  INT IVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  double dVar11;
  INT local_38;
  int local_30;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nRand@[???]
                       Unresolved local var: int nEnemyIdx@[???] */
  CheckAttackTarget(this);
  pKVar1 = ::::Npc;
  iVar10 = this->m_nIndex;
  BVar4 = KeepActiveRange(this);
  if (BVar4 == 0) {
    piVar2 = pKVar1[iVar10].m_AiParam;
    UVar5 = g_Random(100);
    if ((int)UVar5 < piVar2[2]) {
      iVar10 = 1;
    }
    else {
      iVar10 = piVar2[2] + piVar2[3];
      if ((int)UVar5 < iVar10) {
        iVar10 = 2;
      }
      else if ((int)UVar5 < iVar10 + piVar2[4]) {
        iVar10 = 3;
      }
      else {
        iVar10 = 4;
      }
    }
    BVar4 = KNpc::SetActiveSkill(::::Npc + this->m_nIndex,iVar10);
    if (BVar4 != 0) {
      if ((0 < ::::Npc[this->m_nIndex].m_nPeopleIdx) &&
         (::::Npc[this->m_nIndex].m_CurrentVisionRadius != 0)) {
        BVar4 = FollowAttack(this,::::Npc[this->m_nIndex].m_nPeopleIdx);
        if (BVar4 != 0) {
          return;
        }
        goto LAB_080a76ee;
      }
      iVar10 = *piVar2;
      UVar5 = g_Random(100);
      if ((int)UVar5 < iVar10) {
                    /* Unresolved local var: int nTargetIdx@[???] */
        iVar10 = GetRandomNpc(this,8);
        ::::Npc[this->m_nIndex].m_nPeopleIdx = iVar10;
        if (0 < iVar10) {
          iVar3 = this->m_nIndex;
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar3].m_SubWorldIndex,
                             ::::Npc[iVar3].m_RegionIndex,::::Npc[iVar3].m_MapX,
                             ::::Npc[iVar3].m_MapY,::::Npc[iVar3].m_OffX,::::Npc[iVar3].m_OffY,
                             &::::Npc[iVar3].m_OriginX,&::::Npc[iVar3].m_OriginY);
          FollowAttack(this,iVar10);
          return;
        }
      }
      if (piVar2[6] != 1) {
                    /* Unresolved local var: int nX1@[???]
                       Unresolved local var: int nY1@[???]
                       Unresolved local var: int nX2@[???]
                       Unresolved local var: int nY2@[???]
                       Unresolved local var: int nDir@[???]
                       Unresolved local var: int nAttackRadius@[???]
                       Unresolved local var: int nWantX@[???]
                       Unresolved local var: int nWantY@[???] */
        iVar10 = this->m_nIndex;
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar10].m_SubWorldIndex,
                           ::::Npc[iVar10].m_RegionIndex,::::Npc[iVar10].m_MapX,
                           ::::Npc[iVar10].m_MapY,::::Npc[iVar10].m_OffX,::::Npc[iVar10].m_OffY,
                           &local_14,&local_18);
        iVar10 = piVar2[7];
        iVar3 = piVar2[8];
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
        local_38 = -1;
        local_14 = iVar10 - local_14;
        local_18 = iVar3 - local_18;
        if (local_14 != 0 || local_18 != 0) {
          __x = (double)(local_18 * local_18 + local_14 * local_14);
          dVar11 = SQRT(__x);
          if (NAN(dVar11)) {
            dVar11 = sqrt(__x);
          }
          local_38 = -1;
          if ((int)ROUND(dVar11) != 0) {
                    /* Unresolved local var: int i@[???] */
            iVar8 = (local_18 * 0x400) / (int)ROUND(dVar11);
            local_30 = -1;
            iVar9 = 0;
            for (local_38 = 0; iVar8 <= ::::g_nSin[local_38]; local_38 = local_38 + 1) {
              if (local_38 + 1 == 0x20) goto LAB_080a7a75;
              local_30 = local_38;
              iVar9 = iVar9 + 4;
            }
            iVar9 = local_30 * 4;
            local_38 = local_30;
LAB_080a7a75:
            if (*(int *)(iVar9 + (int)::::g_nSin) != iVar8) {
              local_38 = local_38 +
                         (uint)(iVar8 - *(int *)((int)::::g_nSin + iVar9 + 4) <
                               *(int *)(iVar9 + (int)::::g_nSin) - iVar8);
            }
            if ((-1 < local_14) && (local_38 != 0)) {
              local_38 = 0x40 - local_38;
            }
          }
        }
        iVar9 = ::::Npc[this->m_nIndex].m_CurrentVisionRadius;
        if (::::Npc[this->m_nIndex].m_CurrentAttackRadius <
            ::::Npc[this->m_nIndex].m_CurrentVisionRadius) {
          iVar9 = ::::Npc[this->m_nIndex].m_CurrentAttackRadius;
        }
        IVar6 = g_InternalDirSinCos(::::g_nCos,local_38,0x40);
        IVar7 = g_InternalDirSinCos(::::g_nSin,local_38,0x40);
        iVar8 = this->m_nIndex;
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar8].m_SubWorldIndex,
                           ::::Npc[iVar8].m_RegionIndex,::::Npc[iVar8].m_MapX,::::Npc[iVar8].m_MapY,
                           ::::Npc[iVar8].m_OffX,::::Npc[iVar8].m_OffY,&::::Npc[iVar8].m_OriginX,
                           &::::Npc[iVar8].m_OriginY);
        KNpc::SendCommand(::::Npc + this->m_nIndex,do_walk,iVar10 - (IVar6 * (iVar9 >> 1) >> 10),
                          iVar3 - (IVar7 * (iVar9 >> 1) >> 10),0);
        return;
      }
      pKVar1 = ::::Npc + piVar2[7];
      if ((pKVar1->m_dwID == piVar2[8]) && (pKVar1->m_eDoing != do_death)) {
        iVar10 = this->m_nIndex;
        if (pKVar1->m_SubWorldIndex == ::::Npc[iVar10].m_SubWorldIndex) {
          KSubWorld::Map2Mps(::::SubWorld + pKVar1->m_SubWorldIndex,::::Npc[iVar10].m_RegionIndex,
                             ::::Npc[iVar10].m_MapX,::::Npc[iVar10].m_MapY,::::Npc[iVar10].m_OffX,
                             ::::Npc[iVar10].m_OffY,&::::Npc[iVar10].m_OriginX,
                             &::::Npc[iVar10].m_OriginY);
          FollowAttack(this,piVar2[7]);
        }
      }
    }
    CommonAction(this);
  }
  else {
LAB_080a76ee:
    ::::Npc[this->m_nIndex].m_nPeopleIdx = 0;
  }
  return;
}

// ============================================================================
// KNpcAI::ProcessAIType07
// Address : 0x080a7c00  |  Size: 269 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType07Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType07(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType07(KNpcAI *this)

{
  KNpc *this_00;
  int i;
  UINT UVar1;
  int iVar2;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  this_00 = ::::Npc + this->m_nIndex;
  if ((this_00->m_AiParam[0] != 0) &&
     (i = KNpc::SearchAroundID(this_00,this_00->m_AiParam[0]), 0 < i)) {
    UVar1 = g_Random(100);
    if ((int)UVar1 < this_00->m_AiParam[1]) {
      KNpc::SetActiveSkill(::::Npc + this->m_nIndex,1);
    }
    else {
      iVar2 = this_00->m_AiParam[1] + this_00->m_AiParam[2];
      if ((int)UVar1 < iVar2) {
        KNpc::SetActiveSkill(::::Npc + this->m_nIndex,2);
      }
      else {
        iVar2 = iVar2 + this_00->m_AiParam[3];
        if ((int)UVar1 < iVar2) {
          KNpc::SetActiveSkill(::::Npc + this->m_nIndex,3);
        }
        else if ((int)UVar1 < iVar2 + this_00->m_AiParam[4]) {
          KNpc::SetActiveSkill(::::Npc + this->m_nIndex,4);
        }
      }
    }
    FollowAttack(this,i);
  }
  return;
}

// ============================================================================
// KNpcAI::ProcessAIType06
// Address : 0x080a7d10  |  Size: 494 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType06Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType06(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType06(KNpcAI *this)

{
  int i;
  KNpc *pKVar1;
  BOOL BVar2;
  int iVar3;
  UINT UVar4;
  int iVar5;
  int iVar6;
  int nEnemyIdx;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  pKVar1 = ::::Npc;
  iVar6 = this->m_nIndex;
  i = ::::Npc[iVar6].m_nPeopleIdx;
  if (i < 1) {
    iVar6 = ::::Npc[iVar6].m_AiParam[0];
    if ((0 < iVar6) && (UVar4 = g_Random(100), (int)UVar4 < iVar6)) goto LAB_080a7e1a;
  }
  else {
    BVar2 = KeepActiveRange(this);
    if (BVar2 == 0) {
      iVar5 = this->m_nIndex;
      iVar3 = ::::Npc[iVar5].m_CurrentLifeMax_Yin;
      if (::::Npc[iVar5].m_CurrentLifeMax_Yin < ::::Npc[iVar5].m_CurrentLifeMax_Yan) {
        iVar3 = ::::Npc[iVar5].m_CurrentLifeMax_Yan;
      }
      if ((::::Npc[iVar5].m_CurrentLife * 100) / iVar3 < pKVar1[iVar6].m_AiParam[1]) {
        iVar5 = pKVar1[iVar6].m_AiParam[2];
        UVar4 = g_Random(100);
        if ((int)UVar4 < iVar5) {
          iVar6 = pKVar1[iVar6].m_AiParam[3];
          UVar4 = g_Random(100);
          if ((int)UVar4 < iVar6) {
            KNpc::SetActiveSkill(::::Npc + this->m_nIndex,1);
            FollowAttack(this,i);
            return;
          }
          Flee(this,i);
          return;
        }
        iVar5 = this->m_nIndex;
      }
      iVar5 = KNpcSet::GetDistanceSquare(iVar5,i);
      if (pKVar1[iVar6].m_AiParam[10] < iVar5) {
                    /* Unresolved local var: int nRand@[???] */
        UVar4 = g_Random(100);
        if (pKVar1[iVar6].m_AiParam[7] <= (int)UVar4) {
          if ((int)UVar4 < pKVar1[iVar6].m_AiParam[7] + pKVar1[iVar6].m_AiParam[8])
          goto LAB_080a7e1a;
          FollowAttack(this,i);
        }
      }
      else {
        UVar4 = g_Random(100);
        if ((int)UVar4 < pKVar1[iVar6].m_AiParam[4]) {
          iVar6 = 2;
        }
        else {
          iVar5 = pKVar1[iVar6].m_AiParam[4] + pKVar1[iVar6].m_AiParam[5];
          if ((int)UVar4 < iVar5) {
            iVar6 = 3;
          }
          else {
            if (iVar5 + pKVar1[iVar6].m_AiParam[6] <= (int)UVar4) {
              return;
            }
            iVar6 = 4;
          }
        }
        BVar2 = KNpc::SetActiveSkill(::::Npc + this->m_nIndex,iVar6);
        if (BVar2 == 0) {
LAB_080a7e1a:
          CommonAction(this);
          return;
        }
        FollowAttack(this,i);
      }
    }
  }
  return;
}

// ============================================================================
// KNpcAI::ProcessAIType05
// Address : 0x080a7f00  |  Size: 620 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType05Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType05(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType05(KNpcAI *this)

{
  KNpc *pKVar1;
  BOOL BVar2;
  int iVar3;
  UINT UVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nEnemyIdx@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  pKVar1 = ::::Npc;
  iVar7 = this->m_nIndex;
  iVar6 = iVar7;
  if (iVar7 == ::::Npc[iVar7].m_nPeopleIdx) {
    ::::Npc[iVar7].m_nPeopleIdx = 0;
    iVar6 = this->m_nIndex;
  }
  iVar6 = ::::Npc[iVar6].m_nPeopleIdx;
  if (iVar6 < 1) {
    iVar7 = pKVar1[iVar7].m_AiParam[0];
    if ((0 < iVar7) && (UVar4 = g_Random(100), (int)UVar4 < iVar7)) goto LAB_080a801a;
  }
  else {
    BVar2 = KeepActiveRange(this);
    if (BVar2 == 0) {
      iVar5 = this->m_nIndex;
      iVar3 = ::::Npc[iVar5].m_CurrentLifeMax_Yin;
      if (::::Npc[iVar5].m_CurrentLifeMax_Yin < ::::Npc[iVar5].m_CurrentLifeMax_Yan) {
        iVar3 = ::::Npc[iVar5].m_CurrentLifeMax_Yan;
      }
      if ((::::Npc[iVar5].m_CurrentLife * 100) / iVar3 < pKVar1[iVar7].m_AiParam[1]) {
        iVar5 = pKVar1[iVar7].m_AiParam[2];
        UVar4 = g_Random(100);
        if ((int)UVar4 < iVar5) {
          if ((::::Npc[this->m_nIndex].m_AiAddLifeTime < pKVar1[iVar7].m_AiParam[9]) &&
             (iVar7 = pKVar1[iVar7].m_AiParam[3], UVar4 = g_Random(100), (int)UVar4 < iVar7)) {
            ::::Npc[this->m_nIndex].m_AiAddLifeTime = ::::Npc[this->m_nIndex].m_AiAddLifeTime + 1;
            KNpc::SetActiveSkill(::::Npc + this->m_nIndex,1);
            KNpc::SendCommand(::::Npc + this->m_nIndex,do_skill,
                              ::::Npc[this->m_nIndex].m_ActiveSkillID,-1,this->m_nIndex);
            return;
          }
          Flee(this,iVar6);
          return;
        }
        iVar5 = this->m_nIndex;
      }
      iVar5 = KNpcSet::GetDistanceSquare(iVar5,iVar6);
      if (pKVar1[iVar7].m_AiParam[10] < iVar5) {
                    /* Unresolved local var: int nRand@[???] */
        UVar4 = g_Random(100);
        if (pKVar1[iVar7].m_AiParam[7] <= (int)UVar4) {
          if ((int)UVar4 < pKVar1[iVar7].m_AiParam[7] + pKVar1[iVar7].m_AiParam[8])
          goto LAB_080a801a;
          FollowAttack(this,iVar6);
        }
      }
      else {
        UVar4 = g_Random(100);
        if ((int)UVar4 < pKVar1[iVar7].m_AiParam[4]) {
          iVar7 = 2;
        }
        else {
          iVar5 = pKVar1[iVar7].m_AiParam[4] + pKVar1[iVar7].m_AiParam[5];
          if ((int)UVar4 < iVar5) {
            iVar7 = 3;
          }
          else {
            if (iVar5 + pKVar1[iVar7].m_AiParam[6] <= (int)UVar4) {
              return;
            }
            iVar7 = 4;
          }
        }
        BVar2 = KNpc::SetActiveSkill(::::Npc + this->m_nIndex,iVar7);
        if (BVar2 == 0) {
LAB_080a801a:
          CommonAction(this);
          return;
        }
        FollowAttack(this,iVar6);
      }
    }
  }
  return;
}

// ============================================================================
// KNpcAI::ProcessAIType04
// Address : 0x080a8170  |  Size: 338 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType04Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType04(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType04(KNpcAI *this)

{
  int nIdx2;
  KNpc *pKVar1;
  BOOL BVar2;
  int iVar3;
  UINT UVar4;
  int iVar5;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nEnemyIdx@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  pKVar1 = ::::Npc;
  iVar5 = this->m_nIndex;
  nIdx2 = ::::Npc[iVar5].m_nPeopleIdx;
  if (nIdx2 < 1) {
    iVar5 = ::::Npc[iVar5].m_AiParam[0];
    if ((0 < iVar5) && (UVar4 = g_Random(100), (int)UVar4 < iVar5)) goto LAB_080a8262;
  }
  else {
    BVar2 = KeepActiveRange(this);
    if (BVar2 == 0) {
      iVar3 = KNpcSet::GetDistanceSquare(this->m_nIndex,nIdx2);
      if (pKVar1[iVar5].m_AiParam[10] < iVar3) {
                    /* Unresolved local var: int nRand@[???] */
        UVar4 = g_Random(100);
        if ((int)UVar4 < pKVar1[iVar5].m_AiParam[5]) {
          return;
        }
        if ((int)UVar4 < pKVar1[iVar5].m_AiParam[5] + pKVar1[iVar5].m_AiParam[6]) goto LAB_080a8262;
      }
      else {
        UVar4 = g_Random(100);
        if ((int)UVar4 < pKVar1[iVar5].m_AiParam[1]) {
          iVar5 = 1;
        }
        else {
          iVar3 = pKVar1[iVar5].m_AiParam[1] + pKVar1[iVar5].m_AiParam[2];
          if ((int)UVar4 < iVar3) {
            iVar5 = 2;
          }
          else {
            iVar3 = iVar3 + pKVar1[iVar5].m_AiParam[3];
            if ((int)UVar4 < iVar3) {
              iVar5 = 3;
            }
            else {
              if (iVar3 + pKVar1[iVar5].m_AiParam[4] <= (int)UVar4) {
                return;
              }
              iVar5 = 4;
            }
          }
        }
        BVar2 = KNpc::SetActiveSkill(::::Npc + this->m_nIndex,iVar5);
        if (BVar2 == 0) {
LAB_080a8262:
          CommonAction(this);
          return;
        }
      }
      FollowAttack(this,nIdx2);
    }
  }
  return;
}

// ============================================================================
// KNpcAI::PartnerFindNearestEnemyNpc
// Address : 0x080a82d0  |  Size: 1477 bytes
// Symbol  : _ZN6KNpcAI26PartnerFindNearestEnemyNpcEPii
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int PartnerFindNearestEnemyNpc(KNpcAI * this, int * pBuf, int
   nMaxCount) */

int __thiscall KNpcAI::PartnerFindNearestEnemyNpc(KNpcAI *this,int *pBuf,int nMaxCount)

{
  _Rb_tree_node_base *p_Var1;
  int iVar2;
  KPlayer *pKVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  int *piVar9;
  int iVar10;
  _Rb_tree_node_base *p_Var11;
  KSubWorld *pKVar12;
  int iVar13;
  int iVar14;
  int iVar15;
  int nMapY;
  int local_ac;
  int local_a0;
  int local_94;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_8c [2];
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_78;
  pair<const_int,int> local_60;
  int local_58;
  int local_54;
  int local_50;
  int local_4c;
  int local_48;
  int bottom2;
  int top2;
  int local_3c;
  int left2;
  int bottom1;
  int local_30;
  int right1;
  int left1;
  int local_24;
  int local_20;
  int nOwnerY;
  int local_18 [2];
  
                    /* Unresolved local var: int nRetIndex@[???]
                       Unresolved local var: int left@[???]
                       Unresolved local var: int top@[???]
                       Unresolved local var: int right@[???]
                       Unresolved local var: int bottom@[???]
                       Unresolved local var: KFightPartner * pFightPartner@[???]
                       Unresolved local var: int nOwnerX@[???]
                       Unresolved local var: int nPartnerX@[???]
                       Unresolved local var: int nPartnerY@[???]
                       Unresolved local var: KPlayer * pPlayer@[???]
                       Unresolved local var: int nDisSquare@[???]
                       Unresolved local var: int top1@[???]
                       Unresolved local var: int right2@[???]
                       Unresolved local var: int nMx@[???]
                       Unresolved local var: int nMy@[???]
                       Unresolved local var: int SqureSyncDis@[???]
                       Unresolved local var: int SqureVisionDis@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nDSqure@[???]
                       Unresolved local var: int nRegionTop@[???]
                       Unresolved local var: int nCxTop@[???]
                       Unresolved local var: int nCyTop@[???]
                       Unresolved local var: int _nDx@[???]
                       Unresolved local var: int _nDy@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpNpcFound@[???]
                       Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                        */
  iVar15 = this->m_nIndex;
  if (::::Npc[iVar15].m_Kind != 2) {
    return 0;
  }
  if (nMaxCount < 1) {
    return 0;
  }
  if (::::Npc[iVar15].m_VisionRadius < 0) {
    return 0;
  }
  if (::::Npc[iVar15].m_MapX < 0) {
    return 0;
  }
  if (::::Npc[iVar15].m_MapY < 0) {
    return 0;
  }
  pKVar3 = (::::Npc[iVar15].m_pPartner)->m_pPlayer;
  if (pKVar3 == (KPlayer *)0x0) {
    return 0;
  }
  iVar15 = pKVar3->m_nIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar15].m_SubWorldIndex,::::Npc[iVar15].m_RegionIndex,
                     ::::Npc[iVar15].m_MapX,::::Npc[iVar15].m_MapY,::::Npc[iVar15].m_OffX,
                     ::::Npc[iVar15].m_OffY,local_18,&nOwnerY);
  iVar15 = this->m_nIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar15].m_SubWorldIndex,::::Npc[iVar15].m_RegionIndex,
                     ::::Npc[iVar15].m_MapX,::::Npc[iVar15].m_MapY,::::Npc[iVar15].m_OffX,
                     ::::Npc[iVar15].m_OffY,&local_20,&local_24);
  iVar15 = this->m_nIndex;
  iVar8 = ::::Npc[iVar15].m_VisionRadius + ::::Npc[iVar15].m_ActiveRadius;
  if (iVar8 * iVar8 <
      (nOwnerY - local_24) * (nOwnerY - local_24) +
      (local_18[0] - local_20) * (local_18[0] - local_20)) {
    return 0;
  }
  local_a0 = local_18[0] - ::::Npc[iVar15].m_ActiveRadius;
  iVar8 = ::::Npc[iVar15].m_ActiveRadius;
  left1 = local_a0;
  right1 = local_18[0] + iVar8;
  local_ac = nOwnerY - iVar8;
  local_30 = local_ac;
  iVar4 = ::::Npc[iVar15].m_VisionRadius;
  top2 = nOwnerY - iVar4;
  bottom1 = iVar8 + nOwnerY;
  left2 = local_18[0] - iVar4;
  local_3c = local_18[0] + iVar4;
  bottom2 = iVar4 + nOwnerY;
  if (local_a0 < left2) {
    local_a0 = left2;
  }
  if (local_ac < top2) {
    local_ac = top2;
  }
  if (local_18[0] + iVar4 < local_18[0] + iVar8) {
    piVar9 = &local_3c;
  }
  else {
    piVar9 = &right1;
  }
  iVar5 = *piVar9;
  piVar9 = &bottom2;
  if (iVar8 + nOwnerY <= iVar4 + nOwnerY) {
    piVar9 = &bottom1;
  }
  iVar8 = *piVar9;
  if ((local_a0 <= iVar5) && (local_ac <= iVar8)) {
    iVar4 = ::::Npc[iVar15].m_SubWorldIndex;
    iVar6 = ::::Npc[iVar15].m_ActiveRadius;
    pKVar12 = ::::SubWorld + iVar4;
    iVar13 = pKVar12->m_nCellHeight * pKVar12->m_nCellWidth;
    iVar15 = ::::Npc[iVar15].m_VisionRadius;
    local_48 = -1;
    if (local_a0 < 1) {
      local_a0 = ::::SubWorld[iVar4].m_nCellWidth >> 1;
    }
    if (local_ac < 1) {
      local_ac = ::::SubWorld[iVar4].m_nCellHeight >> 1;
    }
    KSubWorld::Mps2Map(pKVar12,local_a0,local_ac,&local_48,&local_4c,&local_50,&local_54,&local_58);
    if (local_48 != -1) {
      p_Var1 = &local_78._M_impl._M_header;
      local_78._M_impl._M_node_count = 0;
      local_78._M_impl._M_header._M_color = _S_red;
      local_78._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
      local_78._M_impl._M_header._M_left = p_Var1;
      local_78._M_impl._M_header._M_right = p_Var1;
      if (local_a0 < iVar5) {
        do {
          iVar7 = local_4c + 1;
          if ((int)0xf < local_4c + 1) {
            local_48 = ::::SubWorld[iVar4].m_Region[local_48].m_nConnectRegion[6];
            iVar7 = local_4c + -0xf;
          }
          local_4c = iVar7;
          iVar7 = local_4c;
          local_94 = local_48;
          if (local_48 == -1) break;
          pKVar12 = ::::SubWorld;
          if (local_ac < iVar8) {
            iVar14 = local_ac;
            iVar10 = local_50;
            do {
              nMapY = iVar10;
              if ((nOwnerY - iVar14) * (nOwnerY - iVar14) +
                  (local_18[0] - local_a0) * (local_18[0] - local_a0) <= iVar6 * iVar6 + iVar13) {
                iVar2 = (local_24 - iVar14) * (local_24 - iVar14) +
                        (local_20 - local_a0) * (local_20 - local_a0);
                if (iVar2 <= iVar15 * iVar15 + iVar13) {
                  nMapY = iVar10 + 1;
                  if (0x1f < nMapY) {
                    nMapY = iVar10 + -0x1f;
                    local_94 = pKVar12[iVar4].m_Region[local_94].m_nConnectRegion[0];
                  }
                  if (local_94 == -1) break;
                  iVar10 = KRegion::FindNpc(pKVar12[iVar4].m_Region + local_94,iVar7,nMapY,
                                            this->m_nIndex,8);
                  if (iVar10 < 1) {
                    pKVar12 = ::::SubWorld;
                  }
                  else {
                    local_60.first = iVar2;
                    local_60.second = iVar10;
                    /* try { // try from 080a869d to 080a884b has its CatchHandler @ 080a8871 */
                    std::
                    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                    ::insert_unique(local_8c,&local_78,&local_60);
                    pKVar12 = ::::SubWorld;
                  }
                }
              }
              iVar14 = iVar14 + pKVar12[iVar4].m_nCellHeight;
              iVar10 = nMapY;
            } while (iVar14 < iVar8);
          }
          local_a0 = local_a0 + pKVar12[iVar4].m_nCellWidth;
        } while (local_a0 < iVar5);
      }
      iVar15 = 0;
      p_Var11 = local_78._M_impl._M_header._M_left;
      if (p_Var1 == local_78._M_impl._M_header._M_left) {
        iVar15 = 0;
      }
      else {
        do {
          pBuf[iVar15] = (int)p_Var11[1]._M_parent;
          p_Var11 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var11);
          iVar15 = iVar15 + 1;
          if (iVar15 == nMaxCount) break;
        } while (p_Var1 != p_Var11);
      }
                    /* try { // try from 080a8863 to 080a8867 has its CatchHandler @ 080a888d */
      std::
      _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
      ::_M_erase(&local_78,
                 (_Rb_tree_node<std::pair<const_int,_int>_> *)local_78._M_impl._M_header._M_parent);
      return iVar15;
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::ProcessAIType03
// Address : 0x080a88a0  |  Size: 659 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType03Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType03(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType03(KNpcAI *this)

{
  int *piVar1;
  KNpc *pKVar2;
  BOOL BVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  UINT UVar7;
  int *pAIParam;
  
                    /* Unresolved local var: int nEnemyIdx@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  pKVar2 = ::::Npc;
  iVar4 = this->m_nIndex;
  BVar3 = KeepActiveRange(this);
  if (BVar3 == 0) {
    piVar1 = pKVar2[iVar4].m_AiParam;
    iVar4 = ::::Npc[this->m_nIndex].m_nPeopleIdx;
                    /* Unresolved local var: int nDisSquare@[???] */
    if ((((iVar4 < 1) || (::::Npc[iVar4].m_dwID == 0)) ||
        (iVar6 = KNpcSet::GetDistanceSquare(iVar4,this->m_nIndex), iVar6 < 1)) ||
       ((::::Npc[this->m_nIndex].m_VisionRadius * ::::Npc[this->m_nIndex].m_VisionRadius <= iVar6 ||
        (BVar3 = KNpc::IsHide4Npc(::::Npc + iVar4,this->m_nIndex), BVar3 != 0)))) {
      iVar4 = GetNearestNpcByList(this,8);
      ::::Npc[this->m_nIndex].m_nPeopleIdx = iVar4;
      if (iVar4 < 1) {
        iVar4 = *piVar1;
        if (iVar4 < 1) {
          return;
        }
        UVar7 = g_Random(100);
        if (iVar4 <= (int)UVar7) {
          return;
        }
        goto LAB_080a89a1;
      }
    }
    iVar6 = this->m_nIndex;
    iVar5 = ::::Npc[iVar6].m_CurrentLifeMax_Yin;
    if (::::Npc[iVar6].m_CurrentLifeMax_Yin < ::::Npc[iVar6].m_CurrentLifeMax_Yan) {
      iVar5 = ::::Npc[iVar6].m_CurrentLifeMax_Yan;
    }
    if ((::::Npc[iVar6].m_CurrentLife * 100) / iVar5 < piVar1[1]) {
      iVar6 = piVar1[2];
      UVar7 = g_Random(100);
      if ((int)UVar7 < iVar6) {
        iVar6 = piVar1[3];
        UVar7 = g_Random(100);
        if ((int)UVar7 < iVar6) {
          KNpc::SetActiveSkill(::::Npc + this->m_nIndex,1);
          FollowAttack(this,iVar4);
          return;
        }
        Flee(this,iVar4);
        return;
      }
      iVar6 = this->m_nIndex;
    }
    iVar6 = KNpcSet::GetDistanceSquare(iVar6,iVar4);
    if (piVar1[10] < iVar6) {
                    /* Unresolved local var: int nRand@[???] */
      UVar7 = g_Random(100);
      if ((int)UVar7 < piVar1[7]) {
        return;
      }
      if ((int)UVar7 < piVar1[7] + piVar1[8]) {
LAB_080a89a1:
        CommonAction(this);
        return;
      }
    }
    else {
      UVar7 = g_Random(100);
      if ((int)UVar7 < piVar1[4]) {
        iVar6 = 2;
      }
      else {
        iVar6 = piVar1[4] + piVar1[5];
        if ((int)UVar7 < iVar6) {
          iVar6 = 3;
        }
        else {
          if (iVar6 + piVar1[6] <= (int)UVar7) {
            return;
          }
          iVar6 = 4;
        }
      }
      BVar3 = KNpc::SetActiveSkill(::::Npc + this->m_nIndex,iVar6);
      if (BVar3 == 0) goto LAB_080a89a1;
    }
    FollowAttack(this,iVar4);
  }
  return;
}

// ============================================================================
// KNpcAI::ProcessAIType02
// Address : 0x080a8b40  |  Size: 802 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType02Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType02(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType02(KNpcAI *this)

{
  int *piVar1;
  KNpc *pKVar2;
  BOOL BVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  UINT UVar7;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nEnemyIdx@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  pKVar2 = ::::Npc;
  iVar4 = this->m_nIndex;
  BVar3 = KeepActiveRange(this);
  if (BVar3 == 0) {
    iVar6 = this->m_nIndex;
    if (iVar6 == ::::Npc[iVar6].m_nPeopleIdx) {
      ::::Npc[iVar6].m_nPeopleIdx = 0;
      iVar6 = this->m_nIndex;
    }
    piVar1 = pKVar2[iVar4].m_AiParam;
    iVar4 = ::::Npc[iVar6].m_nPeopleIdx;
                    /* Unresolved local var: int nDisSquare@[???] */
    if ((((iVar4 < 1) || (::::Npc[iVar4].m_dwID == 0)) ||
        (iVar6 = KNpcSet::GetDistanceSquare(iVar4,iVar6), iVar6 < 1)) ||
       ((::::Npc[this->m_nIndex].m_VisionRadius * ::::Npc[this->m_nIndex].m_VisionRadius <= iVar6 ||
        (BVar3 = KNpc::IsHide4Npc(::::Npc + iVar4,this->m_nIndex), BVar3 != 0)))) {
      iVar4 = GetNearestNpcByList(this,8);
      ::::Npc[this->m_nIndex].m_nPeopleIdx = iVar4;
      if (iVar4 < 1) {
        iVar4 = *piVar1;
        if (iVar4 < 1) {
          return;
        }
        UVar7 = g_Random(100);
        if (iVar4 <= (int)UVar7) {
          return;
        }
        goto LAB_080a8c56;
      }
    }
    iVar6 = this->m_nIndex;
    iVar5 = ::::Npc[iVar6].m_CurrentLifeMax_Yin;
    if (::::Npc[iVar6].m_CurrentLifeMax_Yin < ::::Npc[iVar6].m_CurrentLifeMax_Yan) {
      iVar5 = ::::Npc[iVar6].m_CurrentLifeMax_Yan;
    }
    if ((::::Npc[iVar6].m_CurrentLife * 100) / iVar5 < piVar1[1]) {
      iVar6 = piVar1[2];
      UVar7 = g_Random(100);
      if ((int)UVar7 < iVar6) {
        if ((::::Npc[this->m_nIndex].m_AiAddLifeTime < piVar1[9]) &&
           (iVar6 = piVar1[3], UVar7 = g_Random(100), (int)UVar7 < iVar6)) {
          KNpc::SetActiveSkill(::::Npc + this->m_nIndex,1);
          KNpc::SendCommand(::::Npc + this->m_nIndex,do_skill,
                            ::::Npc[this->m_nIndex].m_ActiveSkillID,-1,this->m_nIndex);
          ::::Npc[this->m_nIndex].m_AiAddLifeTime = ::::Npc[this->m_nIndex].m_AiAddLifeTime + 1;
          return;
        }
        Flee(this,iVar4);
        return;
      }
      iVar6 = this->m_nIndex;
    }
    iVar6 = KNpcSet::GetDistanceSquare(iVar6,iVar4);
    if (piVar1[10] < iVar6) {
                    /* Unresolved local var: int nRand@[???] */
      UVar7 = g_Random(100);
      if ((int)UVar7 < piVar1[7]) {
        return;
      }
      if ((int)UVar7 < piVar1[7] + piVar1[8]) {
LAB_080a8c56:
        CommonAction(this);
        return;
      }
    }
    else {
      UVar7 = g_Random(100);
      if ((int)UVar7 < piVar1[4]) {
        iVar6 = 2;
      }
      else {
        iVar6 = piVar1[4] + piVar1[5];
        if ((int)UVar7 < iVar6) {
          iVar6 = 3;
        }
        else {
          if (iVar6 + piVar1[6] <= (int)UVar7) {
            return;
          }
          iVar6 = 4;
        }
      }
      BVar3 = KNpc::SetActiveSkill(::::Npc + this->m_nIndex,iVar6);
      if (BVar3 == 0) goto LAB_080a8c56;
    }
    FollowAttack(this,iVar4);
  }
  return;
}

// ============================================================================
// KNpcAI::ProcessAIType01
// Address : 0x080a8e70  |  Size: 508 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType01Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType01(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType01(KNpcAI *this)

{
  int *piVar1;
  KNpc *pKVar2;
  BOOL BVar3;
  int iVar4;
  int iVar5;
  UINT UVar6;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nEnemyIdx@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  pKVar2 = ::::Npc;
  iVar4 = this->m_nIndex;
  BVar3 = KeepActiveRange(this);
  if (BVar3 == 0) {
    piVar1 = pKVar2[iVar4].m_AiParam;
    iVar4 = ::::Npc[this->m_nIndex].m_nPeopleIdx;
                    /* Unresolved local var: int nDisSquare@[???] */
    if ((((iVar4 < 1) || (::::Npc[iVar4].m_dwID == 0)) ||
        (iVar5 = KNpcSet::GetDistanceSquare(iVar4,this->m_nIndex), iVar5 < 1)) ||
       ((::::Npc[this->m_nIndex].m_VisionRadius * ::::Npc[this->m_nIndex].m_VisionRadius <= iVar5 ||
        (BVar3 = KNpc::IsHide4Npc(::::Npc + iVar4,this->m_nIndex), BVar3 != 0)))) {
      iVar4 = GetNearestNpcByList(this,8);
      ::::Npc[this->m_nIndex].m_nPeopleIdx = iVar4;
      if (iVar4 < 1) {
        iVar4 = *piVar1;
        if (iVar4 < 1) {
          return;
        }
        UVar6 = g_Random(100);
        if (iVar4 <= (int)UVar6) {
          return;
        }
        goto LAB_080a8f7e;
      }
    }
    iVar5 = KNpcSet::GetDistanceSquare(this->m_nIndex,iVar4);
    if (piVar1[10] < iVar5) {
                    /* Unresolved local var: int nRand@[???] */
      UVar6 = g_Random(100);
      if ((int)UVar6 < piVar1[5]) {
        return;
      }
      if ((int)UVar6 < piVar1[5] + piVar1[6]) goto LAB_080a8f7e;
    }
    else {
      UVar6 = g_Random(100);
      if ((int)UVar6 < piVar1[1]) {
        iVar5 = 1;
      }
      else {
        iVar5 = piVar1[1] + piVar1[2];
        if ((int)UVar6 < iVar5) {
          iVar5 = 2;
        }
        else {
          iVar5 = iVar5 + piVar1[3];
          if ((int)UVar6 < iVar5) {
            iVar5 = 3;
          }
          else {
            if (iVar5 + piVar1[4] <= (int)UVar6) {
              return;
            }
            iVar5 = 4;
          }
        }
      }
      BVar3 = KNpc::SetActiveSkill(::::Npc + this->m_nIndex,iVar5);
      if (BVar3 == 0) {
LAB_080a8f7e:
        CommonAction(this);
        return;
      }
    }
    FollowAttack(this,iVar4);
  }
  return;
}

// ============================================================================
// KNpcAI::StandAttack
// Address : 0x080a9070  |  Size: 336 bytes
// Symbol  : _ZN6KNpcAI11StandAttackEi
// ============================================================================
/* DWARF original prototype: BOOL StandAttack(KNpcAI * this, int i) */

BOOL __thiscall KNpcAI::StandAttack(KNpcAI *this,int i)

{
  int iVar1;
  BOOL BVar2;
  
                    /* Unresolved local var: int nDisSquare@[???] */
  if (((::::Npc[i].m_RegionIndex < 0) || (::::Npc[i].m_eDoing == do_death)) ||
     (::::Npc[i].m_eDoing == do_revive)) {
    BVar2 = 0;
  }
  else {
    iVar1 = KNpcSet::GetDistanceSquare(this->m_nIndex,i);
                    /* Unresolved local var: int nDisSquare@[???] */
    if (((iVar1 < ::::Npc[this->m_nIndex].m_CurrentAttackRadius *
                  ::::Npc[this->m_nIndex].m_CurrentAttackRadius) &&
        (iVar1 = KNpcSet::GetDistanceSquare(i,this->m_nIndex), 0 < iVar1)) &&
       ((iVar1 < ::::Npc[this->m_nIndex].m_VisionRadius * ::::Npc[this->m_nIndex].m_VisionRadius &&
        (BVar2 = KNpc::IsHide4Npc(::::Npc + i,this->m_nIndex), BVar2 == 0)))) {
      iVar1 = this->m_nIndex;
      BVar2 = KSkillList::CanCast(&::::Npc[iVar1].m_SkillList,::::Npc[iVar1].m_ActiveSkillID,
                                  ::::SubWorld[::::Npc[iVar1].m_SubWorldIndex].m_dwCurrentTime,
                                  ::::Npc[iVar1].m_Level);
      if (BVar2 != 0) {
        KNpc::SendCommand(::::Npc + this->m_nIndex,do_skill,::::Npc[this->m_nIndex].m_ActiveSkillID,
                          -1,i);
        return 1;
      }
    }
    BVar2 = 1;
  }
  return BVar2;
}

// ============================================================================
// KNpcAI::ProcessAIType10
// Address : 0x080a91c0  |  Size: 349 bytes
// Symbol  : _ZN6KNpcAI15ProcessAIType10Ev
// ============================================================================
/* DWARF original prototype: void ProcessAIType10(KNpcAI * this) */

void __thiscall KNpcAI::ProcessAIType10(KNpcAI *this)

{
  KNpc *pKVar1;
  int nIdx1;
  UINT UVar2;
  BOOL BVar3;
  int iVar4;
  int iVar5;
  
                    /* Unresolved local var: int * pAIParam@[???]
                       Unresolved local var: int nEnemyIdx@[???]
                       Unresolved local var: int nRand@[???] */
  CheckAttackTarget(this);
  pKVar1 = ::::Npc;
  iVar5 = this->m_nIndex;
  nIdx1 = ::::Npc[iVar5].m_nPeopleIdx;
                    /* Unresolved local var: int nDisSquare@[???] */
  if ((((nIdx1 < 1) || (::::Npc[nIdx1].m_dwID == 0)) ||
      (iVar4 = KNpcSet::GetDistanceSquare(nIdx1,iVar5), iVar4 < 1)) ||
     ((::::Npc[this->m_nIndex].m_VisionRadius * ::::Npc[this->m_nIndex].m_VisionRadius <= iVar4 ||
      (BVar3 = KNpc::IsHide4Npc(::::Npc + nIdx1,this->m_nIndex), BVar3 != 0)))) {
    nIdx1 = GetNearestNpcByList(this,8);
    ::::Npc[this->m_nIndex].m_nPeopleIdx = nIdx1;
  }
  UVar2 = g_Random(100);
  if ((int)UVar2 < pKVar1[iVar5].m_AiParam[1]) {
    iVar5 = 1;
  }
  else {
    iVar4 = pKVar1[iVar5].m_AiParam[1] + pKVar1[iVar5].m_AiParam[2];
    if ((int)UVar2 < iVar4) {
      iVar5 = 2;
    }
    else {
      iVar4 = iVar4 + pKVar1[iVar5].m_AiParam[3];
      if ((int)UVar2 < iVar4) {
        iVar5 = 3;
      }
      else {
        if (iVar4 + pKVar1[iVar5].m_AiParam[4] <= (int)UVar2) {
          return;
        }
        iVar5 = 4;
      }
    }
  }
  BVar3 = KNpc::SetActiveSkill(::::Npc + this->m_nIndex,iVar5);
  if (BVar3 != 0) {
    StandAttack(this,nIdx1);
  }
  return;
}

// ============================================================================
// KNpcAI::ProcessPartnerAIBase
// Address : 0x080a9320  |  Size: 1282 bytes
// Symbol  : _ZN6KNpcAI20ProcessPartnerAIBaseEv
// ============================================================================
/* DWARF original prototype: BOOL ProcessPartnerAIBase(KNpcAI * this) */

BOOL __thiscall KNpcAI::ProcessPartnerAIBase(KNpcAI *this)

{
  KPartner *pKVar1;
  KPlayer *pKVar2;
  DWORD dwSubWorldID;
  int iVar3;
  int iVar4;
  BOOL BVar5;
  NPC_RELATION NVar6;
  KSkill *pKVar7;
  KNpc *pKVar8;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_18;
  KFightPartner *pFightPartner;
  
                    /* Unresolved local var: KPartner * pPartner@[???]
                       Unresolved local var: KPlayer * pOwnerPlayer@[???]
                       Unresolved local var: int nOwnerX@[???]
                       Unresolved local var: int nOwnerY@[???]
                       Unresolved local var: ISkill * pSkill@[???] */
  pFightPartner = (KFightPartner *)0x0;
  pKVar1 = ::::Npc[this->m_nIndex].m_pPartner;
  if (((pKVar1 != (KPartner *)0x0) &&
      (iVar4 = (**pKVar1->_vptr_KPartner)(pKVar1,1,&pFightPartner), iVar4 != 0)) &&
     (pFightPartner != (KFightPartner *)0x0)) {
    pKVar8 = ::::Npc + this->m_nIndex;
    pKVar2 = pKVar8->m_pPartner->m_pPlayer;
    if (pKVar2 != (KPlayer *)0x0) {
      if (pKVar8->m_RegionIndex < 0) {
        KNpc::ClearProcessAI(pKVar8);
        return 1;
      }
      BVar5 = KFightPartner::IsOwnerOutOfRange(pFightPartner);
      if (BVar5 != 0) {
                    /* Unresolved local var: int nOwnerSubWorldID@[???]
                       Unresolved local var: int nOwnerMpsX@[???]
                       Unresolved local var: int nOwnerMpsY@[???] */
        iVar4 = pKVar2->m_nIndex;
        dwSubWorldID = ::::SubWorld[::::Npc[iVar4].m_SubWorldIndex].m_SubWorldID;
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,
                           ::::Npc[iVar4].m_RegionIndex,::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,
                           ::::Npc[iVar4].m_OffX,::::Npc[iVar4].m_OffY,&local_24,&local_20);
        ::::Npc[this->m_nIndex].m_nPeopleIdx = 0;
        KNpc::ChangeWorld(::::Npc + this->m_nIndex,dwSubWorldID,local_24,local_20);
      }
      if ((::::Npc[this->m_nIndex].m_FightMode == 0) ||
         ((pKVar2->m_cPartnerCtrl).m_bCurPartnerFollowOnly != 0)) {
        KFightPartner::RunToOwner(pFightPartner);
        return 1;
      }
      iVar4 = pKVar2->m_nIndex;
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                         ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                         ::::Npc[iVar4].m_OffY,&local_18,&local_1c);
      pKVar8 = ::::Npc;
      ::::Npc[this->m_nIndex].m_OriginX = local_18;
      pKVar8[this->m_nIndex].m_OriginY = local_1c;
      BVar5 = KeepActiveRange(this);
      if (BVar5 != 0) {
        ::::Npc[this->m_nIndex].m_nPeopleIdx = 0;
        (pFightPartner->m_Target).m_nCurTargetId = 0;
        return 1;
      }
      KFightPartner::UpdateActiveSkill(pFightPartner);
      pKVar7 = KNpc::GetActiveSkill(::::Npc + this->m_nIndex);
      if (pKVar7 != (KSkill *)0x0) {
        iVar4 = (*(pKVar7->super_ISkill)._vptr_ISkill[0xc])(pKVar7);
        if (iVar4 != 0) {
          KNpc::SendCommand(::::Npc + this->m_nIndex,do_skill,
                            ::::Npc[this->m_nIndex].m_ActiveSkillID,-1,pKVar2->m_nIndex);
          return 1;
        }
        iVar4 = (*(pKVar7->super_ISkill)._vptr_ISkill[0xf])(pKVar7);
        if (iVar4 != 0) {
          KNpc::SendCommand(::::Npc + this->m_nIndex,do_skill,
                            ::::Npc[this->m_nIndex].m_ActiveSkillID,-1,this->m_nIndex);
          return 1;
        }
      }
      iVar4 = this->m_nIndex;
      iVar3 = ::::Npc[iVar4].m_nPeopleIdx;
      if (0 < iVar3) {
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
        if (((0 < iVar4) && (-1 < ::::Npc[iVar3].m_RegionIndex)) &&
           (-1 < ::::Npc[iVar4].m_RegionIndex)) {
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,
                             ::::Npc[iVar4].m_RegionIndex,::::Npc[iVar4].m_MapX,
                             ::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,::::Npc[iVar4].m_OffY,
                             &local_20,&local_24);
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar3].m_SubWorldIndex,
                             ::::Npc[iVar3].m_RegionIndex,::::Npc[iVar3].m_MapX,
                             ::::Npc[iVar3].m_MapY,::::Npc[iVar3].m_OffX,::::Npc[iVar3].m_OffY,
                             &local_28,&local_2c);
          iVar4 = this->m_nIndex;
          if ((local_24 - local_2c) * (local_24 - local_2c) +
              (local_20 - local_28) * (local_20 - local_28) <=
              ::::Npc[iVar4].m_ActiveRadius * ::::Npc[iVar4].m_ActiveRadius) {
            BVar5 = KNpc::IsHide4Npc(::::Npc + iVar3,iVar4);
            if (((BVar5 == 0) &&
                (BVar5 = KFightPartner::TargetCircle::IsDoIt
                                   (&pFightPartner->m_Target,::::Npc[this->m_nIndex].m_nPeopleIdx),
                BVar5 != 0)) &&
               (NVar6 = KNpcSet::GetRelation
                                  (&::::NpcSet,this->m_nIndex,::::Npc[this->m_nIndex].m_nPeopleIdx),
               NVar6 == relation_enemy)) {
              return 0;
            }
            iVar4 = this->m_nIndex;
          }
        }
        ::::Npc[iVar4].m_nPeopleIdx = 0;
        (pFightPartner->m_Target).m_nCurTargetId = 0;
        return 0;
      }
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::ProcessPartnerBrave
// Address : 0x080a9830  |  Size: 170 bytes
// Symbol  : _ZN6KNpcAI19ProcessPartnerBraveEv
// ============================================================================
/* DWARF original prototype: void ProcessPartnerBrave(KNpcAI * this) */

void __thiscall KNpcAI::ProcessPartnerBrave(KNpcAI *this)

{
  KFightPartner *this_00;
  int iVar1;
  KNpc *pKVar2;
  BOOL BVar3;
  int iVar4;
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???]
                       Unresolved local var: KPlayer * pOwnerPlayer@[???] */
  CheckAttackTarget(this);
  this_00 = (KFightPartner *)::::Npc[this->m_nIndex].m_pPartner;
  if ((this_00 != (KFightPartner *)0x0) && ((this_00->super_KPartner).m_pPlayer != (KPlayer *)0x0))
  {
    BVar3 = ProcessPartnerAIBase(this);
    pKVar2 = ::::Npc;
    if (BVar3 == 0) {
      iVar1 = this->m_nIndex;
      iVar4 = ::::Npc[iVar1].m_nPeopleIdx;
      if (iVar4 < 1) {
        iVar4 = PartnerBraveFindAim2(this);
        pKVar2[iVar1].m_nPeopleIdx = iVar4;
        iVar4 = ::::Npc[this->m_nIndex].m_nPeopleIdx;
        if (iVar4 < 1) {
          KFightPartner::RunToOwner(this_00);
          return;
        }
      }
      FollowAttack(this,iVar4);
    }
  }
  return;
}

// ============================================================================
// KNpcAI::PartnerGuardFindAim
// Address : 0x080a98e0  |  Size: 1670 bytes
// Symbol  : _ZN6KNpcAI19PartnerGuardFindAimEv
// ============================================================================
/* DWARF original prototype: int PartnerGuardFindAim(KNpcAI * this) */

int __thiscall KNpcAI::PartnerGuardFindAim(KNpcAI *this)

{
  KPartner *pKVar1;
  KPlayer *pKVar2;
  int iVar3;
  int iVar4;
  BOOL BVar5;
  NPC_RELATION NVar6;
  int nNpcIdx;
  KPlayer *pPlayer;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???] */
  if (((0 < ::::Npc[this->m_nIndex].m_ActiveRadius) &&
      (pKVar1 = ::::Npc[this->m_nIndex].m_pPartner, pKVar1 != (KPartner *)0x0)) &&
     (pKVar2 = pKVar1->m_pPlayer, pKVar2 != (KPlayer *)0x0)) {
    iVar4 = KPlayerPK::GetEnmityPKState(&pKVar2->m_cPK);
    if (iVar4 == 2) {
                    /* Unresolved local var: int nEnmityAim@[???] */
      iVar4 = KPlayerPK::GetEnmityPKAim(&pKVar2->m_cPK);
      iVar4 = ::::Player[iVar4].m_nIndex;
      if (((0 < iVar4) &&
          (BVar5 = KFightPartner::TargetCircle::IsDoIt((TargetCircle *)&pKVar1[0x1d].m_eType,iVar4),
          BVar5 != 0)) &&
         (NVar6 = KNpcSet::GetRelation(&::::NpcSet,this->m_nIndex,iVar4), NVar6 == relation_enemy))
      {
        return iVar4;
      }
    }
    iVar4 = pKVar2->m_nIndex;
    iVar3 = ::::Npc[iVar4].m_nPeopleIdx;
    if (iVar3 < 1) {
      nNpcIdx = this->m_nIndex;
    }
    else {
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
      nNpcIdx = this->m_nIndex;
      if (((0 < nNpcIdx) && (-1 < ::::Npc[iVar3].m_RegionIndex)) &&
         (-1 < ::::Npc[nNpcIdx].m_RegionIndex)) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nNpcIdx].m_SubWorldIndex,
                           ::::Npc[nNpcIdx].m_RegionIndex,::::Npc[nNpcIdx].m_MapX,
                           ::::Npc[nNpcIdx].m_MapY,::::Npc[nNpcIdx].m_OffX,::::Npc[nNpcIdx].m_OffY,
                           &local_14,&local_18);
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar3].m_SubWorldIndex,
                           ::::Npc[iVar3].m_RegionIndex,::::Npc[iVar3].m_MapX,::::Npc[iVar3].m_MapY,
                           ::::Npc[iVar3].m_OffX,::::Npc[iVar3].m_OffY,&local_1c,&local_20);
        nNpcIdx = this->m_nIndex;
        if ((local_18 - local_20) * (local_18 - local_20) +
            (local_14 - local_1c) * (local_14 - local_1c) <=
            ::::Npc[nNpcIdx].m_ActiveRadius * ::::Npc[nNpcIdx].m_ActiveRadius) {
          BVar5 = KNpc::IsHide4Npc(::::Npc + iVar3,nNpcIdx);
          if (((BVar5 == 0) &&
              (BVar5 = KFightPartner::TargetCircle::IsDoIt
                                 ((TargetCircle *)&pKVar1[0x1d].m_eType,
                                  ::::Npc[pKVar2->m_nIndex].m_nPeopleIdx), BVar5 != 0)) &&
             (NVar6 = KNpcSet::GetRelation
                                (&::::NpcSet,this->m_nIndex,::::Npc[pKVar2->m_nIndex].m_nPeopleIdx),
             NVar6 == relation_enemy)) {
            return ::::Npc[pKVar2->m_nIndex].m_nPeopleIdx;
          }
          nNpcIdx = this->m_nIndex;
        }
        iVar4 = pKVar2->m_nIndex;
      }
    }
    iVar4 = ::::Npc[iVar4].m_nLastDamageIdx;
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
    if (((0 < iVar4) && (0 < nNpcIdx)) &&
       ((-1 < ::::Npc[iVar4].m_RegionIndex && (-1 < ::::Npc[nNpcIdx].m_RegionIndex)))) {
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nNpcIdx].m_SubWorldIndex,
                         ::::Npc[nNpcIdx].m_RegionIndex,::::Npc[nNpcIdx].m_MapX,
                         ::::Npc[nNpcIdx].m_MapY,::::Npc[nNpcIdx].m_OffX,::::Npc[nNpcIdx].m_OffY,
                         &local_20,&local_1c);
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                         ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                         ::::Npc[iVar4].m_OffY,&local_18,&local_14);
      nNpcIdx = this->m_nIndex;
      if ((local_1c - local_14) * (local_1c - local_14) +
          (local_20 - local_18) * (local_20 - local_18) <=
          ::::Npc[nNpcIdx].m_ActiveRadius * ::::Npc[nNpcIdx].m_ActiveRadius) {
        BVar5 = KNpc::IsHide4Npc(::::Npc + iVar4,nNpcIdx);
        if (BVar5 == 0) {
          BVar5 = KFightPartner::TargetCircle::IsDoIt
                            ((TargetCircle *)&pKVar1[0x1d].m_eType,
                             ::::Npc[pKVar2->m_nIndex].m_nLastDamageIdx);
          if ((BVar5 != 0) &&
             (NVar6 = KNpcSet::GetRelation
                                (&::::NpcSet,this->m_nIndex,
                                 ::::Npc[pKVar2->m_nIndex].m_nLastDamageIdx),
             NVar6 == relation_enemy)) {
            return ::::Npc[pKVar2->m_nIndex].m_nLastDamageIdx;
          }
          nNpcIdx = this->m_nIndex;
        }
        else {
          nNpcIdx = this->m_nIndex;
        }
      }
    }
    iVar4 = ::::Npc[nNpcIdx].m_nLastDamageIdx;
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
    if ((((0 < iVar4) && (0 < nNpcIdx)) && (-1 < ::::Npc[iVar4].m_RegionIndex)) &&
       (-1 < ::::Npc[nNpcIdx].m_RegionIndex)) {
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nNpcIdx].m_SubWorldIndex,
                         ::::Npc[nNpcIdx].m_RegionIndex,::::Npc[nNpcIdx].m_MapX,
                         ::::Npc[nNpcIdx].m_MapY,::::Npc[nNpcIdx].m_OffX,::::Npc[nNpcIdx].m_OffY,
                         &local_14,&local_18);
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                         ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                         ::::Npc[iVar4].m_OffY,&local_1c,&local_20);
      if ((((local_18 - local_20) * (local_18 - local_20) +
            (local_14 - local_1c) * (local_14 - local_1c) <=
            ::::Npc[this->m_nIndex].m_ActiveRadius * ::::Npc[this->m_nIndex].m_ActiveRadius) &&
          (BVar5 = KNpc::IsHide4Npc(::::Npc + iVar4,this->m_nIndex), BVar5 == 0)) &&
         ((BVar5 = KFightPartner::TargetCircle::IsDoIt
                             ((TargetCircle *)&pKVar1[0x1d].m_eType,
                              ::::Npc[this->m_nIndex].m_nLastDamageIdx), BVar5 != 0 &&
          (NVar6 = KNpcSet::GetRelation
                             (&::::NpcSet,this->m_nIndex,::::Npc[this->m_nIndex].m_nLastDamageIdx),
          NVar6 == relation_enemy)))) {
        return ::::Npc[this->m_nIndex].m_nLastDamageIdx;
      }
    }
  }
  return 0;
}

// ============================================================================
// KNpcAI::ProcessPartnerGuard
// Address : 0x080a9f70  |  Size: 215 bytes
// Symbol  : _ZN6KNpcAI19ProcessPartnerGuardEv
// ============================================================================
/* DWARF original prototype: void ProcessPartnerGuard(KNpcAI * this) */

void __thiscall KNpcAI::ProcessPartnerGuard(KNpcAI *this)

{
  KFightPartner *this_00;
  KPlayer *pKVar1;
  KNpc *pKVar2;
  BOOL BVar3;
  int iVar4;
  int iVar5;
  KPlayer *pOwnerPlayer;
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???] */
  CheckAttackTarget(this);
  this_00 = (KFightPartner *)::::Npc[this->m_nIndex].m_pPartner;
  if ((this_00 != (KFightPartner *)0x0) &&
     (pKVar1 = (this_00->super_KPartner).m_pPlayer, pKVar1 != (KPlayer *)0x0)) {
    BVar3 = ProcessPartnerAIBase(this);
    pKVar2 = ::::Npc;
    if (BVar3 == 0) {
      iVar5 = this->m_nIndex;
      if ((::::Npc[iVar5].m_nPeopleIdx < 1) ||
         (::::Npc[iVar5].m_nPeopleIdx != ::::Npc[pKVar1->m_nIndex].m_nPeopleIdx)) {
        iVar4 = PartnerGuardFindAim(this);
        pKVar2[iVar5].m_nPeopleIdx = iVar4;
        iVar5 = this->m_nIndex;
      }
      if (::::Npc[iVar5].m_nPeopleIdx < 1) {
        KFightPartner::RunToOwner(this_00);
        return;
      }
      FollowAttack(this,::::Npc[iVar5].m_nPeopleIdx);
    }
  }
  return;
}

// ============================================================================
// KNpcAI::PartnerBraveFindAim
// Address : 0x080aa050  |  Size: 1800 bytes
// Symbol  : _ZN6KNpcAI19PartnerBraveFindAimEv
// ============================================================================
/* DWARF original prototype: int PartnerBraveFindAim(KNpcAI * this) */

int __thiscall KNpcAI::PartnerBraveFindAim(KNpcAI *this)

{
  int iVar1;
  KPartner *pKVar2;
  KPlayer *pKVar3;
  int iVar4;
  int nMapX;
  int iVar5;
  int iVar6;
  int iVar7;
  BOOL BVar8;
  KSubWorld *pKVar9;
  int iVar10;
  int iVar11;
  int iVar12;
  int iVar13;
  int nMapY;
  _Rb_tree_node_base *p_Var14;
  KPlayer *pPlayer;
  int local_c4;
  int local_b0;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_a4;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_9c [2];
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_88;
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_70;
  pair<const_int,int> local_58;
  pair<const_int,int> local_50;
  int local_48;
  int local_44;
  int local_40;
  int local_3c;
  int local_38;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_18 [2];
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???]
                       Unresolved local var: int nOwnerX@[???]
                       Unresolved local var: int nOwnerY@[???]
                       Unresolved local var: int nPartnerX@[???]
                       Unresolved local var: int nPartnerY@[???]
                       Unresolved local var: int nRangeSquare@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nRegionTop@[???]
                       Unresolved local var: int nCxTop@[???]
                       Unresolved local var: int nCyTop@[???]
                       Unresolved local var: int _nDx@[???]
                       Unresolved local var: int _nDy@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpPlayerfound@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpNpcFound@[???]
                       Unresolved local var: int left@[???]
                       Unresolved local var: int top@[???]
                       Unresolved local var: int right@[???]
                       Unresolved local var: int bottom@[???]
                       Unresolved local var: int nCx@[???]
                       Unresolved local var: int nCy@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int ii@[???] */
  if (::::Npc[this->m_nIndex].m_ActiveRadius < 1) {
    return 0;
  }
  pKVar2 = ::::Npc[this->m_nIndex].m_pPartner;
  if (pKVar2 == (KPartner *)0x0) {
    return 0;
  }
  pKVar3 = pKVar2->m_pPlayer;
  if (pKVar3 == (KPlayer *)0x0) {
    return 0;
  }
  iVar5 = KPlayerPK::GetEnmityPKState(&pKVar3->m_cPK);
  if (iVar5 == 2) {
                    /* Unresolved local var: int nEnmityAim@[???] */
    iVar5 = KPlayerPK::GetEnmityPKAim(&pKVar3->m_cPK);
    iVar5 = ::::Player[iVar5].m_nIndex;
    if (iVar5 < 1) {
      iVar11 = this->m_nIndex;
    }
    else {
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
      iVar11 = this->m_nIndex;
      if (((0 < iVar11) && (-1 < ::::Npc[iVar5].m_RegionIndex)) &&
         (-1 < ::::Npc[iVar11].m_RegionIndex)) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar11].m_SubWorldIndex,
                           ::::Npc[iVar11].m_RegionIndex,::::Npc[iVar11].m_MapX,
                           ::::Npc[iVar11].m_MapY,::::Npc[iVar11].m_OffX,::::Npc[iVar11].m_OffY,
                           &local_3c,&local_40);
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,
                           ::::Npc[iVar5].m_RegionIndex,::::Npc[iVar5].m_MapX,::::Npc[iVar5].m_MapY,
                           ::::Npc[iVar5].m_OffX,::::Npc[iVar5].m_OffY,&local_48,&local_44);
        iVar11 = this->m_nIndex;
        if ((local_40 - local_44) * (local_40 - local_44) +
            (local_3c - local_48) * (local_3c - local_48) <=
            ::::Npc[iVar11].m_ActiveRadius * ::::Npc[iVar11].m_ActiveRadius) {
          BVar8 = KNpc::IsHide4Npc(::::Npc + iVar5,iVar11);
          if (BVar8 == 0) {
            BVar8 = KFightPartner::TargetCircle::IsDoIt((TargetCircle *)&pKVar2[0x1d].m_eType,iVar5)
            ;
            if (BVar8 != 0) {
              return iVar5;
            }
            iVar11 = this->m_nIndex;
          }
          else {
            iVar11 = this->m_nIndex;
          }
        }
      }
    }
  }
  else {
    iVar11 = this->m_nIndex;
  }
  iVar5 = pKVar3->m_nIndex;
  iVar11 = ::::Npc[iVar11].m_SubWorldIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,::::Npc[iVar5].m_RegionIndex,
                     ::::Npc[iVar5].m_MapX,::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,
                     ::::Npc[iVar5].m_OffY,local_18,&local_1c);
  iVar5 = this->m_nIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar5].m_SubWorldIndex,::::Npc[iVar5].m_RegionIndex,
                     ::::Npc[iVar5].m_MapX,::::Npc[iVar5].m_MapY,::::Npc[iVar5].m_OffX,
                     ::::Npc[iVar5].m_OffY,&local_20,&local_24);
  local_70._M_impl._M_header._M_left = &local_70._M_impl._M_header;
  local_88._M_impl._M_header._M_left = &local_88._M_impl._M_header;
  local_70._M_impl._M_header._M_color = _S_red;
  iVar4 = ::::Npc[this->m_nIndex].m_ActiveRadius;
  local_70._M_impl._M_node_count = 0;
  local_88._M_impl._M_node_count = 0;
  iVar13 = ::::Npc[this->m_nIndex].m_ActiveRadius;
  local_70._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_b0 = local_18[0] - iVar13;
  iVar5 = iVar13 + local_18[0];
  iVar10 = local_1c + iVar13;
  iVar13 = local_1c - iVar13;
  local_88._M_impl._M_header._M_color = _S_red;
  local_88._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_88._M_impl._M_header._M_right = local_88._M_impl._M_header._M_left;
  local_70._M_impl._M_header._M_right = local_70._M_impl._M_header._M_left;
                    /* try { // try from 080aa26a to 080aa4a2 has its CatchHandler @ 080aa71f */
  KSubWorld::Mps2Map(::::SubWorld + iVar11,local_b0,iVar13,&local_28,&local_2c,&local_30,&local_34,
                     &local_38);
  if (local_b0 < iVar5) {
    do {
      if (local_2c + 1 < (int)0x10) {
        local_2c = local_2c + 1;
      }
      else {
        local_28 = ::::SubWorld[iVar11].m_Region[local_28].m_nConnectRegion[6];
        local_2c = local_2c + -0xf;
      }
      nMapX = local_2c;
      if (local_28 == -1) break;
      iVar6 = local_18[0] - local_b0;
      pKVar9 = ::::SubWorld;
      if (iVar13 < iVar10) {
        iVar12 = iVar13;
        iVar7 = local_30;
        local_c4 = local_28;
        do {
          nMapY = iVar7;
          if ((local_1c - iVar12) * (local_1c - iVar12) + iVar6 * iVar6 <= iVar4 * iVar4) {
            nMapY = iVar7 + 1;
            if (0x1f < nMapY) {
              nMapY = iVar7 + -0x1f;
              local_c4 = pKVar9[iVar11].m_Region[local_c4].m_nConnectRegion[0];
            }
            if (local_c4 == -1) break;
            iVar7 = KRegion::FindNpc(pKVar9[iVar11].m_Region + local_c4,nMapX,nMapY,this->m_nIndex,8
                                    );
            if ((iVar7 < 1) ||
               (BVar8 = KFightPartner::TargetCircle::IsDoIt
                                  ((TargetCircle *)&pKVar2[0x1d].m_eType,iVar7), BVar8 == 0)) {
              pKVar9 = ::::SubWorld;
            }
            else {
                    /* Unresolved local var: int nNpcMpsx@[???]
                       Unresolved local var: int nNpcMpsy@[???]
                       Unresolved local var: int nSquareDis@[???] */
              KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar7].m_SubWorldIndex,
                                 ::::Npc[iVar7].m_RegionIndex,::::Npc[iVar7].m_MapX,
                                 ::::Npc[iVar7].m_MapY,::::Npc[iVar7].m_OffX,::::Npc[iVar7].m_OffY,
                                 &local_44,&local_48);
              iVar1 = (local_24 - local_48) * (local_24 - local_48) +
                      (local_20 - local_44) * (local_20 - local_44);
              if (::::Npc[iVar7].m_Kind - 1 < 2) {
                local_58.first = iVar1;
                local_58.second = iVar7;
                    /* try { // try from 080aa6b5 to 080aa6b9 has its CatchHandler @ 080aa71f */
                std::
                _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                ::insert_unique(local_9c,&local_70,&local_58);
              }
              else {
                local_50.first = iVar1;
                local_50.second = iVar7;
                std::
                _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                ::insert_unique(&local_a4,&local_88,&local_50);
              }
              pKVar9 = ::::SubWorld;
            }
          }
          iVar12 = iVar12 + pKVar9[iVar11].m_nCellHeight;
          iVar7 = nMapY;
        } while (iVar12 < iVar10);
      }
      local_b0 = local_b0 + pKVar9[iVar11].m_nCellWidth;
    } while (local_b0 < iVar5);
  }
  if (local_70._M_impl._M_node_count == 0) {
    p_Var14 = (_Rb_tree_node_base *)0x0;
    if (local_88._M_impl._M_node_count != 0) {
      p_Var14 = local_88._M_impl._M_header._M_left[1]._M_parent;
    }
  }
  else {
    p_Var14 = local_70._M_impl._M_header._M_left[1]._M_parent;
  }
                    /* try { // try from 080aa677 to 080aa67b has its CatchHandler @ 080aa754 */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_88,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_88._M_impl._M_header._M_parent);
                    /* try { // try from 080aa689 to 080aa68d has its CatchHandler @ 080aa750 */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_70,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_70._M_impl._M_header._M_parent);
  return (int)p_Var14;
}

// ============================================================================
// KNpcAI::PartnerRecreanceFindAim
// Address : 0x080aa760  |  Size: 1624 bytes
// Symbol  : _ZN6KNpcAI23PartnerRecreanceFindAimEv
// ============================================================================
/* DWARF original prototype: int PartnerRecreanceFindAim(KNpcAI * this) */

int __thiscall KNpcAI::PartnerRecreanceFindAim(KNpcAI *this)

{
  KPartner *pKVar1;
  KPlayer *pKVar2;
  int iVar3;
  int nMapX;
  int iVar4;
  BOOL BVar5;
  UINT UVar6;
  KSubWorld *pKVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  int iVar11;
  int iVar12;
  int nMapY;
  int Ry;
  int iVar13;
  KPlayer *pPlayer;
  int local_6c;
  vector<int,std::allocator<int>_> local_5c;
  vector<int,std::allocator<int>_> local_50;
  int local_44;
  int local_40;
  int local_3c;
  int local_38;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???]
                       Unresolved local var: int nOwnerX@[???]
                       Unresolved local var: int nOwnerY@[???]
                       Unresolved local var: int nPartnerX@[???]
                       Unresolved local var: int nPartnerY@[???]
                       Unresolved local var: int nRangeSquare@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nRegionTop@[???]
                       Unresolved local var: int nCxTop@[???]
                       Unresolved local var: int nCyTop@[???]
                       Unresolved local var: int _nDx@[???]
                       Unresolved local var: int _nDy@[???]
                       Unresolved local var: vector<int,std::allocator<int>_> mpPlayerfound@[???]
                       Unresolved local var: vector<int,std::allocator<int>_> mpNpcFound@[???]
                       Unresolved local var: int left@[???]
                       Unresolved local var: int top@[???]
                       Unresolved local var: int right@[???]
                       Unresolved local var: int bottom@[???]
                       Unresolved local var: int nCx@[???]
                       Unresolved local var: int nCy@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int ii@[???] */
  if (((::::Npc[this->m_nIndex].m_ActiveRadius < 1) ||
      (pKVar1 = ::::Npc[this->m_nIndex].m_pPartner, pKVar1 == (KPartner *)0x0)) ||
     (pKVar2 = pKVar1->m_pPlayer, pKVar2 == (KPlayer *)0x0)) {
    return 0;
  }
  iVar4 = KPlayerPK::GetEnmityPKState(&pKVar2->m_cPK);
  if (iVar4 == 2) {
                    /* Unresolved local var: int nEnmityAim@[???] */
    iVar4 = KPlayerPK::GetEnmityPKAim(&pKVar2->m_cPK);
    iVar4 = ::::Player[iVar4].m_nIndex;
    if (iVar4 < 1) {
      iVar10 = this->m_nIndex;
    }
    else {
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
      iVar10 = this->m_nIndex;
      if (((0 < iVar10) && (-1 < ::::Npc[iVar4].m_RegionIndex)) &&
         (-1 < ::::Npc[iVar10].m_RegionIndex)) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar10].m_SubWorldIndex,
                           ::::Npc[iVar10].m_RegionIndex,::::Npc[iVar10].m_MapX,
                           ::::Npc[iVar10].m_MapY,::::Npc[iVar10].m_OffX,::::Npc[iVar10].m_OffY,
                           &local_38,&local_3c);
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,
                           ::::Npc[iVar4].m_RegionIndex,::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,
                           ::::Npc[iVar4].m_OffX,::::Npc[iVar4].m_OffY,&local_40,&local_44);
        iVar10 = this->m_nIndex;
        if ((local_3c - local_44) * (local_3c - local_44) +
            (local_38 - local_40) * (local_38 - local_40) <=
            ::::Npc[iVar10].m_ActiveRadius * ::::Npc[iVar10].m_ActiveRadius) {
          BVar5 = KNpc::IsHide4Npc(::::Npc + iVar4,iVar10);
          if ((BVar5 == 0) &&
             (BVar5 = KFightPartner::TargetCircle::IsDoIt
                                ((TargetCircle *)&pKVar1[0x1d].m_eType,iVar4), BVar5 != 0)) {
            return iVar4;
          }
          iVar10 = this->m_nIndex;
        }
      }
    }
  }
  else {
    iVar10 = this->m_nIndex;
  }
  iVar4 = pKVar2->m_nIndex;
  iVar10 = ::::Npc[iVar10].m_SubWorldIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                     ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                     ::::Npc[iVar4].m_OffY,&local_14,&local_18);
  iVar4 = this->m_nIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                     ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                     ::::Npc[iVar4].m_OffY,&local_1c,&local_20);
  local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start = (int *)0x0;
  local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish = (int *)0x0;
  local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_end_of_storage = (int *)0x0;
  iVar3 = ::::Npc[this->m_nIndex].m_ActiveRadius;
  local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start = (int *)0x0;
  local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish = (int *)0x0;
  local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_end_of_storage = (int *)0x0;
  local_6c = local_14 - iVar3;
  iVar4 = iVar3 + local_14;
  iVar8 = local_18 + iVar3;
  Ry = local_18 - iVar3;
                    /* try { // try from 080aa950 to 080aaab0 has its CatchHandler @ 080aad90 */
  KSubWorld::Mps2Map(::::SubWorld + iVar10,local_6c,Ry,&local_24,&local_28,&local_2c,&local_30,
                     &local_34);
  if (local_6c < iVar4) {
    do {
      if (local_28 + 1 < (int)0x10) {
        local_28 = local_28 + 1;
      }
      else {
        local_24 = ::::SubWorld[iVar10].m_Region[local_24].m_nConnectRegion[6];
        local_28 = local_28 + -0xf;
      }
      nMapX = local_28;
      if (local_24 == -1) break;
      iVar9 = local_14 - local_6c;
      pKVar7 = ::::SubWorld;
      if (Ry < iVar8) {
        iVar11 = Ry;
        iVar12 = local_2c;
        iVar13 = local_24;
        do {
          while( true ) {
            nMapY = iVar12;
            if (iVar3 * iVar3 < (local_18 - iVar11) * (local_18 - iVar11) + iVar9 * iVar9)
            goto LAB_080aaa30;
            nMapY = iVar12 + 1;
            if (0x1f < nMapY) {
              nMapY = iVar12 + -0x1f;
              iVar13 = pKVar7[iVar10].m_Region[iVar13].m_nConnectRegion[0];
            }
            if (iVar13 == -1) goto LAB_080aaad5;
            local_44 = KRegion::FindNpc(pKVar7[iVar10].m_Region + iVar13,nMapX,nMapY,this->m_nIndex,
                                        8);
            if ((0 < local_44) &&
               (BVar5 = KFightPartner::TargetCircle::IsDoIt
                                  ((TargetCircle *)&pKVar1[0x1d].m_eType,local_44), BVar5 != 0))
            break;
LAB_080aaac2:
            iVar11 = iVar11 + ::::SubWorld[iVar10].m_nCellHeight;
            pKVar7 = ::::SubWorld;
            iVar12 = nMapY;
            if (iVar8 <= iVar11) goto LAB_080aaad5;
          }
          if (::::Npc[local_44].m_Kind - 1 < 2) {
            if (local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish !=
                local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_end_of_storage) {
              if (local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish !=
                  (int *)0x0) {
                *local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish = local_44;
              }
              local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish =
                   local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish + 1;
              pKVar7 = ::::SubWorld;
              goto LAB_080aaa30;
            }
            std::vector<int,std::allocator<int>_>::_M_insert_aux
                      (&local_50,
                       (__normal_iterator<int*,std::vector<int,_std::allocator<int>_>_>)
                       local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish,
                       &local_44);
            goto LAB_080aaac2;
          }
          if (local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish ==
              local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_end_of_storage) {
                    /* try { // try from 080aaceb to 080aad50 has its CatchHandler @ 080aad90 */
            std::vector<int,std::allocator<int>_>::_M_insert_aux
                      (&local_5c,
                       (__normal_iterator<int*,std::vector<int,_std::allocator<int>_>_>)
                       local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish,
                       &local_44);
            goto LAB_080aaac2;
          }
          if (local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish != (int *)0x0)
          {
            *local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish = local_44;
          }
          local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish =
               local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish + 1;
          pKVar7 = ::::SubWorld;
LAB_080aaa30:
          iVar11 = iVar11 + pKVar7[iVar10].m_nCellHeight;
          iVar12 = nMapY;
        } while (iVar11 < iVar8);
      }
LAB_080aaad5:
      local_6c = local_6c + pKVar7[iVar10].m_nCellWidth;
    } while (local_6c < iVar4);
  }
  UVar6 = (int)local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish -
          (int)local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start >> 2;
  if (UVar6 == 0) {
    iVar4 = 0;
    UVar6 = (int)local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_finish -
            (int)local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start >> 2;
    if (UVar6 != 0) {
                    /* Unresolved local var: int nIndex@[???] */
      UVar6 = g_Random(UVar6);
      iVar4 = local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start[UVar6];
    }
  }
  else {
                    /* Unresolved local var: int nIndex@[???] */
    UVar6 = g_Random(UVar6);
    iVar4 = local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start[UVar6];
  }
  if (local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start != (int *)0x0) {
    operator_delete(local_5c.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start);
  }
  if (local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start != (int *)0x0) {
    operator_delete(local_50.super__Vector_base<int,std::allocator<int>_>._M_impl._M_start);
  }
  return iVar4;
}

// ============================================================================
// KNpcAI::PartnerRecreanceFindAim2
// Address : 0x080aadc0  |  Size: 1825 bytes
// Symbol  : _ZN6KNpcAI24PartnerRecreanceFindAim2Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int PartnerRecreanceFindAim2(KNpcAI * this) */

int __thiscall KNpcAI::PartnerRecreanceFindAim2(KNpcAI *this)

{
  KPartner *pKVar1;
  KPlayer *pKVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  KNode *pKVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  int iVar11;
  BOOL BVar12;
  uint uVar13;
  NPC_RELATION NVar14;
  int iVar15;
  uint uVar16;
  uint uVar17;
  uint uVar18;
  uint uVar19;
  uint uVar20;
  int iVar21;
  _func_int_varargs **pp_Var22;
  KPlayer *pPlayer;
  _func_int_varargs **local_44;
  int local_3c;
  DWORD local_38;
  int local_34;
  UINT local_30;
  DWORD local_28;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???]
                       Unresolved local var: int nxRange@[???]
                       Unresolved local var: int nyRange@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nPlayerX@[???]
                       Unresolved local var: int nPlayerY@[???]
                       Unresolved local var: int nPlayerRegion@[???]
                       Unresolved local var: int nNpcFirstFound@[???]
                       Unresolved local var: int nRangeDis@[???]
                       Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nStep@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nXOffset@[???]
                       Unresolved local var: int nYOffset@[???]
                       Unresolved local var: int nStartRegion@[???] */
  if (::::Npc[this->m_nIndex].m_ActiveRadius < 1) {
    return 0;
  }
  pKVar1 = ::::Npc[this->m_nIndex].m_pPartner;
  if (pKVar1 == (KPartner *)0x0) {
    return 0;
  }
  pKVar2 = pKVar1->m_pPlayer;
  if (pKVar2 == (KPlayer *)0x0) {
    return 0;
  }
  iVar7 = KPlayerPK::GetEnmityPKState(&pKVar2->m_cPK);
  if (iVar7 == 2) {
                    /* Unresolved local var: int nEnmityAim@[???] */
    iVar7 = KPlayerPK::GetEnmityPKAim(&pKVar2->m_cPK);
    iVar7 = ::::Player[iVar7].m_nIndex;
    if (iVar7 < 1) {
      iVar21 = this->m_nIndex;
    }
    else {
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
      iVar21 = this->m_nIndex;
      if (((0 < iVar21) && (-1 < ::::Npc[iVar7].m_RegionIndex)) &&
         (-1 < ::::Npc[iVar21].m_RegionIndex)) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar21].m_SubWorldIndex,
                           ::::Npc[iVar21].m_RegionIndex,::::Npc[iVar21].m_MapX,
                           ::::Npc[iVar21].m_MapY,::::Npc[iVar21].m_OffX,::::Npc[iVar21].m_OffY,
                           &local_14,&local_18);
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar7].m_SubWorldIndex,
                           ::::Npc[iVar7].m_RegionIndex,::::Npc[iVar7].m_MapX,::::Npc[iVar7].m_MapY,
                           ::::Npc[iVar7].m_OffX,::::Npc[iVar7].m_OffY,&local_1c,&local_20);
        iVar21 = this->m_nIndex;
        if ((local_18 - local_20) * (local_18 - local_20) +
            (local_14 - local_1c) * (local_14 - local_1c) <=
            ::::Npc[iVar21].m_ActiveRadius * ::::Npc[iVar21].m_ActiveRadius) {
          BVar12 = KNpc::IsHide4Npc(::::Npc + iVar7,iVar21);
          if (BVar12 == 0) {
            BVar12 = KFightPartner::TargetCircle::IsDoIt
                               ((TargetCircle *)&pKVar1[0x1d].m_eType,iVar7);
            if (BVar12 != 0) {
              return iVar7;
            }
            iVar21 = this->m_nIndex;
          }
          else {
            iVar21 = this->m_nIndex;
          }
        }
      }
    }
  }
  else {
    iVar21 = this->m_nIndex;
  }
  iVar7 = ::::Npc[iVar21].m_SubWorldIndex;
  iVar3 = pKVar2->m_nIndex;
  iVar4 = ::::Npc[iVar3].m_MapX;
  iVar5 = ::::Npc[iVar3].m_MapY;
  iVar3 = ::::Npc[iVar3].m_RegionIndex;
  if ((iVar3 < 0) || (::::Npc[iVar21].m_RegionIndex < 0)) {
    return 0;
  }
  uVar20 = iVar4 - iVar5;
  iVar8 = ::::Npc[iVar21].m_ActiveRadius / ::::SubWorld[iVar7].m_nCellWidth + 1;
  iVar9 = ::::Npc[iVar21].m_ActiveRadius / ::::SubWorld[iVar7].m_nCellHeight + 1;
  uVar16 = iVar8 - iVar9 >> 0x1f;
  iVar21 = ((iVar8 - iVar9 ^ uVar16) - uVar16) + (iVar9 + iVar8) * 4;
  local_30 = g_Random(9);
  local_44 = (_func_int_varargs **)0x0;
  local_3c = 0;
  local_28 = 0xfffffff0;
  uVar16 = (int)(uVar20 + 0x10) >> 0x1f;
  iVar10 = iVar5 + iVar4;
  uVar17 = (int)(iVar10 - 0x10U) >> 0x1f;
  uVar18 = (int)(iVar10 - 0x20U) >> 0x1f;
  do {
    iVar11 = local_30 + local_3c;
    if (8 < iVar11) {
      local_30 = -local_3c;
      iVar11 = 0;
    }
    local_38 = local_28;
    switch(iVar11) {
    case 0:
      if (iVar4 - iVar8 < 0) {
        local_38 = 0x10;
        iVar11 = ::::SubWorld[iVar7].m_Region[iVar3].m_nConnectRegion[2];
joined_r0x080ab3db:
        local_34 = 0;
joined_r0x080aafeb:
        if (-1 < iVar11) goto LAB_080ab19f;
      }
      break;
    case 1:
      if ((int)0x10 < iVar8 + iVar4) {
        local_38 = 0xfffffff0;
        iVar11 = ::::SubWorld[iVar7].m_Region[iVar3].m_nConnectRegion[6];
        goto joined_r0x080ab3db;
      }
      break;
    case 2:
      if (iVar5 - iVar9 < 0) {
        local_34 = 0x20;
        iVar11 = ::::SubWorld[iVar7].m_Region[iVar3].m_nConnectRegion[4];
joined_r0x080ab35e:
        local_38 = 0;
        goto joined_r0x080aafeb;
      }
      break;
    case 3:
      if (0x20 < iVar9 + iVar5) {
        local_34 = -0x20;
        iVar11 = ::::SubWorld[iVar7].m_Region[iVar3].m_nConnectRegion[0];
        goto joined_r0x080ab35e;
      }
      break;
    case 4:
      if ((int)(((uVar20 ^ (int)uVar20 >> 0x1f) - ((int)uVar20 >> 0x1f)) + 8 + iVar10 * 4) < iVar21)
      {
        local_38 = 0x10;
        iVar11 = ::::SubWorld[iVar7].m_Region[iVar3].m_nConnectRegion[3];
LAB_080ab2ac:
        local_34 = 0x20;
        goto joined_r0x080aafeb;
      }
      break;
    case 5:
      if ((int)(((iVar10 - 0x20U ^ uVar18) - uVar18) + ((iVar4 + 0x22) - iVar5) * 4) < iVar21) {
        local_38 = 0x10;
        iVar11 = ::::SubWorld[iVar7].m_Region[iVar3].m_nConnectRegion[1];
LAB_080aafe0:
        local_34 = -0x20;
        goto joined_r0x080aafeb;
      }
      break;
    case 6:
      if ((int)(((iVar10 - 0x10U ^ uVar17) - uVar17) + ((iVar5 + 0x12) - iVar4) * 4) < iVar21) {
        iVar11 = ::::SubWorld[iVar7].m_Region[iVar3].m_nConnectRegion[5];
        goto LAB_080ab2ac;
      }
      break;
    case 7:
      if ((int)(((uVar20 + 0x10 ^ uVar16) - uVar16) + ((0x32 - iVar4) - iVar5) * 4) < iVar21) {
        iVar11 = ::::SubWorld[iVar7].m_Region[iVar3].m_nConnectRegion[7];
        goto LAB_080aafe0;
      }
      break;
    case 8:
      local_38 = 0;
      local_34 = 0;
      iVar11 = iVar3;
LAB_080ab19f:
      for (pKVar6 = ::::SubWorld[iVar7].m_Region[iVar11].m_NpcList.m_pHead; pKVar6 != (KNode *)0x0;
          pKVar6 = pKVar6->m_pNext) {
        pp_Var22 = pKVar6[1]._vptr_KNode;
        if (((pp_Var22 != (_func_int_varargs **)pKVar2->m_nIndex) &&
            (pp_Var22 != (_func_int_varargs **)this->m_nIndex)) &&
           (BVar12 = KNpc::IsHide4Npc(::::Npc + (int)pp_Var22,this->m_nIndex), BVar12 == 0)) {
          if (local_44 == (_func_int_varargs **)0x0) {
            pp_Var22 = pKVar6[1]._vptr_KNode;
          }
          else {
            pp_Var22 = pKVar6[1]._vptr_KNode;
            if (::::Npc[(int)pp_Var22].m_Kind == 0) goto LAB_080ab223;
          }
                    /* Unresolved local var: int xDis@[???]
                       Unresolved local var: int yDis@[???]
                       Unresolved local var: int nDis@[???] */
          uVar13 = (::::Npc[(int)pp_Var22].m_MapX - iVar4) - local_38;
          uVar19 = (int)uVar13 >> 0x1f;
          iVar11 = (uVar19 ^ uVar13) - uVar19;
          if ((((iVar11 <= iVar8) &&
               (uVar13 = (::::Npc[(int)pp_Var22].m_MapY - iVar5) - local_34,
               uVar19 = (int)uVar13 >> 0x1f, iVar15 = (uVar19 ^ uVar13) - uVar19, iVar15 <= iVar9))
              && (uVar13 = iVar11 - iVar15 >> 0x1f,
                 (int)(((iVar11 - iVar15 ^ uVar13) - uVar13) + (iVar15 + iVar11) * 4) < iVar21)) &&
             (NVar14 = KNpcSet::GetRelation(&::::NpcSet,this->m_nIndex,(int)pp_Var22),
             (NVar14 & relation_enemy) != 0)) {
            pp_Var22 = pKVar6[1]._vptr_KNode;
            if (::::Npc[(int)pp_Var22].m_Kind == 0) {
              BVar12 = KFightPartner::TargetCircle::IsDoIt
                                 ((TargetCircle *)&pKVar1[0x1d].m_eType,(int)pp_Var22);
              if (BVar12 != 0) {
                local_44 = pKVar6[1]._vptr_KNode;
              }
            }
            else {
              BVar12 = KFightPartner::TargetCircle::IsDoIt
                                 ((TargetCircle *)&pKVar1[0x1d].m_eType,(int)pp_Var22);
              if (BVar12 != 0) {
                return (int)pKVar6[1]._vptr_KNode;
              }
            }
          }
        }
LAB_080ab223:
      }
      break;
    default:
      goto switchD_080aafab_default;
    }
    local_3c = local_3c + 1;
  } while (local_3c != 9);
switchD_080aafab_default:
  return (int)local_44;
}

// ============================================================================
// KNpcAI::ProcessPartnerRecreance
// Address : 0x080ab4f0  |  Size: 539 bytes
// Symbol  : _ZN6KNpcAI23ProcessPartnerRecreanceEv
// ============================================================================
/* DWARF original prototype: void ProcessPartnerRecreance(KNpcAI * this) */

void __thiscall KNpcAI::ProcessPartnerRecreance(KNpcAI *this)

{
  KPartner *pKVar1;
  NPCCMD NVar2;
  KNpc *pKVar3;
  int iVar4;
  BOOL BVar5;
  int iVar6;
  UINT UVar7;
  int iVar8;
  KFightPartner *pFightPartner;
  
                    /* Unresolved local var: KPartner * pPartner@[???]
                       Unresolved local var: KPlayer * pOwnerPlayer@[???] */
  CheckAttackTarget(this);
  pKVar1 = ::::Npc[this->m_nIndex].m_pPartner;
  if (pKVar1 == (KPartner *)0x0) {
    return;
  }
  pFightPartner = (KFightPartner *)0x0;
  iVar4 = (**pKVar1->_vptr_KPartner)(pKVar1,1,&pFightPartner);
  if (iVar4 == 0) {
    return;
  }
  if (pFightPartner == (KFightPartner *)0x0) {
    return;
  }
  if ((::::Npc[this->m_nIndex].m_pPartner)->m_pPlayer == (KPlayer *)0x0) {
    return;
  }
  BVar5 = ProcessPartnerAIBase(this);
  if (BVar5 != 0) {
    return;
  }
  iVar4 = this->m_nIndex;
  iVar8 = ::::Npc[iVar4].m_nLastDamageIdx;
  if (0 < iVar8) {
    if (((::::Npc[iVar8].m_dwID != 0) && (NVar2 = ::::Npc[iVar8].m_eDoing, NVar2 != do_death)) &&
       (NVar2 != do_revive)) {
                    /* Unresolved local var: int nDisSquare@[???] */
      iVar6 = KNpcSet::GetDistanceSquare(iVar8,iVar4);
      if (0 < iVar6) {
        iVar4 = this->m_nIndex;
        if (::::Npc[iVar4].m_VisionRadius * ::::Npc[iVar4].m_VisionRadius <= iVar6)
        goto LAB_080ab660;
        BVar5 = KNpc::IsHide4Npc(::::Npc + iVar8,iVar4);
        if (BVar5 == 0) {
                    /* Unresolved local var: int nFeeRate@[???] */
          iVar4 = this->m_nIndex;
          iVar8 = ::::Npc[iVar4].m_CurrentLifeMax_Yan;
          if (::::Npc[iVar4].m_CurrentLifeMax_Yin < iVar8) {
            iVar6 = ::::Npc[iVar4].m_AiParam[1];
          }
          else {
            iVar6 = ::::Npc[iVar4].m_AiParam[1];
            iVar8 = ::::Npc[iVar4].m_CurrentLifeMax_Yin;
          }
          if (iVar8 * 100 < iVar6 * iVar8) {
            iVar4 = ::::Npc[iVar4].m_AiParam[3];
          }
          else {
            iVar4 = ::::Npc[iVar4].m_AiParam[2];
          }
          UVar7 = g_Random(100);
          pKVar3 = ::::Npc;
          if (iVar4 <= (int)UVar7) {
            ::::Npc[this->m_nIndex].m_nPeopleIdx = 0;
            Flee(this,pKVar3[this->m_nIndex].m_nLastDamageIdx);
            return;
          }
        }
      }
      iVar4 = this->m_nIndex;
    }
  }
LAB_080ab660:
  pKVar3 = ::::Npc;
  iVar8 = ::::Npc[iVar4].m_nPeopleIdx;
  if (iVar8 < 1) {
    iVar8 = PartnerRecreanceFindAim2(this);
    pKVar3[iVar4].m_nPeopleIdx = iVar8;
    iVar8 = ::::Npc[this->m_nIndex].m_nPeopleIdx;
    if (iVar8 < 1) {
      KFightPartner::RunToOwner(pFightPartner);
      return;
    }
  }
  FollowAttack(this,iVar8);
  return;
}

// ============================================================================
// KNpcAI::PartnerRascalFindAim
// Address : 0x080ab710  |  Size: 1682 bytes
// Symbol  : _ZN6KNpcAI20PartnerRascalFindAimEv
// ============================================================================
/* DWARF original prototype: int PartnerRascalFindAim(KNpcAI * this) */

int __thiscall KNpcAI::PartnerRascalFindAim(KNpcAI *this)

{
  KPartner *pKVar1;
  KPlayer *pKVar2;
  int iVar3;
  int nMapX;
  int iVar4;
  int iVar5;
  BOOL BVar6;
  int iVar7;
  KSubWorld *pKVar8;
  int iVar9;
  int iVar10;
  int iVar11;
  int Ry;
  int nMapY;
  _Rb_tree_node_base *p_Var12;
  KPlayer *pPlayer;
  int local_c4;
  int local_b0;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_a4;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_9c [2];
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_88;
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_70;
  pair<const_int,int> local_58;
  pair<const_int,int> local_50;
  int local_48;
  int local_44;
  int local_40;
  int local_3c;
  int local_38;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_18 [2];
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???]
                       Unresolved local var: int nOwnerX@[???]
                       Unresolved local var: int nOwnerY@[???]
                       Unresolved local var: int nPartnerX@[???]
                       Unresolved local var: int nPartnerY@[???]
                       Unresolved local var: int nRangeSquare@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nRegionTop@[???]
                       Unresolved local var: int nCxTop@[???]
                       Unresolved local var: int nCyTop@[???]
                       Unresolved local var: int _nDx@[???]
                       Unresolved local var: int _nDy@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpPlayerfound@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpNpcFound@[???]
                       Unresolved local var: int left@[???]
                       Unresolved local var: int top@[???]
                       Unresolved local var: int right@[???]
                       Unresolved local var: int bottom@[???]
                       Unresolved local var: int nCx@[???]
                       Unresolved local var: int nCy@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int ii@[???] */
  if (((::::Npc[this->m_nIndex].m_ActiveRadius < 1) ||
      (pKVar1 = ::::Npc[this->m_nIndex].m_pPartner, pKVar1 == (KPartner *)0x0)) ||
     (pKVar2 = pKVar1->m_pPlayer, pKVar2 == (KPlayer *)0x0)) {
    return 0;
  }
  iVar4 = KPlayerPK::GetEnmityPKState(&pKVar2->m_cPK);
  if (iVar4 == 2) {
                    /* Unresolved local var: int nEnmityAim@[???] */
    iVar4 = KPlayerPK::GetEnmityPKAim(&pKVar2->m_cPK);
    iVar4 = ::::Player[iVar4].m_nIndex;
    if (iVar4 < 1) {
      iVar10 = this->m_nIndex;
    }
    else {
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
      iVar10 = this->m_nIndex;
      if (((0 < iVar10) && (-1 < ::::Npc[iVar4].m_RegionIndex)) &&
         (-1 < ::::Npc[iVar10].m_RegionIndex)) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar10].m_SubWorldIndex,
                           ::::Npc[iVar10].m_RegionIndex,::::Npc[iVar10].m_MapX,
                           ::::Npc[iVar10].m_MapY,::::Npc[iVar10].m_OffX,::::Npc[iVar10].m_OffY,
                           &local_3c,&local_40);
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,
                           ::::Npc[iVar4].m_RegionIndex,::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,
                           ::::Npc[iVar4].m_OffX,::::Npc[iVar4].m_OffY,&local_44,&local_48);
        iVar10 = this->m_nIndex;
        if ((local_40 - local_48) * (local_40 - local_48) +
            (local_3c - local_44) * (local_3c - local_44) <=
            ::::Npc[iVar10].m_ActiveRadius * ::::Npc[iVar10].m_ActiveRadius) {
          BVar6 = KNpc::IsHide4Npc(::::Npc + iVar4,iVar10);
          if ((BVar6 == 0) &&
             (BVar6 = KFightPartner::TargetCircle::IsDoIt
                                ((TargetCircle *)&pKVar1[0x1d].m_eType,iVar4), BVar6 != 0)) {
            return iVar4;
          }
          iVar10 = this->m_nIndex;
        }
      }
    }
  }
  else {
    iVar10 = this->m_nIndex;
  }
  iVar4 = pKVar2->m_nIndex;
  iVar10 = ::::Npc[iVar10].m_SubWorldIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                     ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                     ::::Npc[iVar4].m_OffY,local_18,&local_1c);
  iVar4 = this->m_nIndex;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                     ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                     ::::Npc[iVar4].m_OffY,&local_20,&local_24);
  local_70._M_impl._M_header._M_color = _S_red;
  local_70._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_88._M_impl._M_header._M_color = _S_red;
  local_88._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  iVar3 = ::::Npc[this->m_nIndex].m_ActiveRadius;
  local_70._M_impl._M_node_count = 0;
  local_88._M_impl._M_node_count = 0;
  local_70._M_impl._M_header._M_left = &local_70._M_impl._M_header;
  local_88._M_impl._M_header._M_left = &local_88._M_impl._M_header;
  iVar4 = ::::Npc[this->m_nIndex].m_ActiveRadius;
  local_b0 = local_18[0] - iVar4;
  iVar9 = local_1c + iVar4;
  Ry = local_1c - iVar4;
  iVar4 = iVar4 + local_18[0];
  local_88._M_impl._M_header._M_right = local_88._M_impl._M_header._M_left;
  local_70._M_impl._M_header._M_right = local_70._M_impl._M_header._M_left;
                    /* try { // try from 080ab92a to 080abae2 has its CatchHandler @ 080abd69 */
  KSubWorld::Mps2Map(::::SubWorld + iVar10,local_b0,Ry,&local_28,&local_2c,&local_30,&local_34,
                     &local_38);
  if (local_b0 < iVar4) {
    do {
      if (local_2c + 1 < (int)0x10) {
        local_2c = local_2c + 1;
      }
      else {
        local_28 = ::::SubWorld[iVar10].m_Region[local_28].m_nConnectRegion[6];
        local_2c = local_2c + -0xf;
      }
      nMapX = local_2c;
      if (local_28 == -1) break;
      iVar5 = local_18[0] - local_b0;
      pKVar8 = ::::SubWorld;
      if (Ry < iVar9) {
        iVar11 = Ry;
        iVar7 = local_30;
        local_c4 = local_28;
        do {
          nMapY = iVar7;
          if ((local_1c - iVar11) * (local_1c - iVar11) + iVar5 * iVar5 <= iVar3 * iVar3) {
            nMapY = iVar7 + 1;
            if (0x1f < nMapY) {
              nMapY = iVar7 + -0x1f;
              local_c4 = pKVar8[iVar10].m_Region[local_c4].m_nConnectRegion[0];
            }
            if (local_c4 == -1) break;
            iVar7 = KRegion::FindNpc(pKVar8[iVar10].m_Region + local_c4,nMapX,nMapY,this->m_nIndex,8
                                    );
            if ((iVar7 < 1) ||
               (BVar6 = KFightPartner::TargetCircle::IsDoIt
                                  ((TargetCircle *)&pKVar1[0x1d].m_eType,iVar7), BVar6 == 0)) {
              pKVar8 = ::::SubWorld;
            }
            else {
              if (::::Npc[iVar7].m_Kind - 1 < 2) {
                local_58.first = ::::Npc[iVar7].m_CurrentLife;
                local_58.second = iVar7;
                    /* try { // try from 080abca3 to 080abca7 has its CatchHandler @ 080abd69 */
                std::
                _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                ::insert_unique(local_9c,&local_70,&local_58);
              }
              else {
                local_50.first = ::::Npc[iVar7].m_CurrentLife;
                local_50.second = iVar7;
                std::
                _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                ::insert_unique(&local_a4,&local_88,&local_50);
              }
              pKVar8 = ::::SubWorld;
            }
          }
          iVar11 = iVar11 + pKVar8[iVar10].m_nCellHeight;
          iVar7 = nMapY;
        } while (iVar11 < iVar9);
      }
      local_b0 = local_b0 + pKVar8[iVar10].m_nCellWidth;
    } while (local_b0 < iVar4);
  }
  if (local_70._M_impl._M_node_count == 0) {
    p_Var12 = (_Rb_tree_node_base *)0x0;
    if (local_88._M_impl._M_node_count != 0) {
      p_Var12 = local_88._M_impl._M_header._M_left[1]._M_parent;
    }
  }
  else {
    p_Var12 = local_70._M_impl._M_header._M_left[1]._M_parent;
  }
                    /* try { // try from 080abcf2 to 080abcf6 has its CatchHandler @ 080abd9e */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_88,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_88._M_impl._M_header._M_parent);
                    /* try { // try from 080abd04 to 080abd08 has its CatchHandler @ 080abd9a */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_70,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_70._M_impl._M_header._M_parent);
  return (int)p_Var12;
}

// ============================================================================
// KNpcAI::PartnerRascalFindAim2
// Address : 0x080abdb0  |  Size: 2371 bytes
// Symbol  : _ZN6KNpcAI21PartnerRascalFindAim2Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int PartnerRascalFindAim2(KNpcAI * this) */

int __thiscall KNpcAI::PartnerRascalFindAim2(KNpcAI *this)

{
  _Rb_tree_node_base *p_Var1;
  KPartner *pKVar2;
  KPlayer *pKVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  KNode *pKVar7;
  _func_int_varargs **pp_Var8;
  int iVar9;
  int iVar10;
  int iVar11;
  BOOL BVar12;
  uint uVar13;
  _Rb_tree_node_base *p_Var14;
  NPC_RELATION NVar15;
  _Rb_tree_node_base *p_Var16;
  uint uVar17;
  int iVar18;
  uint uVar19;
  int iVar20;
  uint uVar21;
  uint uVar22;
  uint uVar23;
  int iVar24;
  int iVar25;
  _Rb_tree_node_base *p_Var26;
  KPlayer *pPlayer;
  int local_90;
  DWORD local_8c;
  int local_88;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_74;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_6c;
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_64;
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_4c;
  pair<const_int,int> local_34;
  pair<const_int,int> local_2c;
  int local_24;
  int local_20;
  int local_1c;
  int local_18 [2];
  
                    /* Unresolved local var: KFightPartner * pFightPartner@[???]
                       Unresolved local var: int nxRange@[???]
                       Unresolved local var: int nyRange@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nPlayerX@[???]
                       Unresolved local var: int nPlayerY@[???]
                       Unresolved local var: int nPlayerRegion@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpPlayerfound@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mpNpcFound@[???]
                       Unresolved local var: int nRangeDis@[???]
                       Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nStep@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nXOffset@[???]
                       Unresolved local var: int nYOffset@[???]
                       Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                        */
  if (::::Npc[this->m_nIndex].m_ActiveRadius < 1) {
    return 0;
  }
  pKVar2 = ::::Npc[this->m_nIndex].m_pPartner;
  if (pKVar2 == (KPartner *)0x0) {
    return 0;
  }
  pKVar3 = pKVar2->m_pPlayer;
  if (pKVar3 == (KPlayer *)0x0) {
    return 0;
  }
  iVar9 = KPlayerPK::GetEnmityPKState(&pKVar3->m_cPK);
  if (iVar9 == 2) {
                    /* Unresolved local var: int nEnmityAim@[???] */
    iVar9 = KPlayerPK::GetEnmityPKAim(&pKVar3->m_cPK);
    iVar9 = ::::Player[iVar9].m_nIndex;
    if (iVar9 < 1) {
      iVar25 = this->m_nIndex;
    }
    else {
                    /* Unresolved local var: int nIMpsX@[???]
                       Unresolved local var: int nIMpsY@[???]
                       Unresolved local var: int nYouMpsX@[???]
                       Unresolved local var: int nYouMpsY@[???] */
      iVar25 = this->m_nIndex;
      if (((0 < iVar25) && (-1 < ::::Npc[iVar9].m_RegionIndex)) &&
         (-1 < ::::Npc[iVar25].m_RegionIndex)) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar25].m_SubWorldIndex,
                           ::::Npc[iVar25].m_RegionIndex,::::Npc[iVar25].m_MapX,
                           ::::Npc[iVar25].m_MapY,::::Npc[iVar25].m_OffX,::::Npc[iVar25].m_OffY,
                           local_18,&local_1c);
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar9].m_SubWorldIndex,
                           ::::Npc[iVar9].m_RegionIndex,::::Npc[iVar9].m_MapX,::::Npc[iVar9].m_MapY,
                           ::::Npc[iVar9].m_OffX,::::Npc[iVar9].m_OffY,&local_20,&local_24);
        iVar25 = this->m_nIndex;
        if ((local_1c - local_24) * (local_1c - local_24) +
            (local_18[0] - local_20) * (local_18[0] - local_20) <=
            ::::Npc[iVar25].m_ActiveRadius * ::::Npc[iVar25].m_ActiveRadius) {
          BVar12 = KNpc::IsHide4Npc(::::Npc + iVar9,iVar25);
          if (BVar12 == 0) {
            BVar12 = KFightPartner::TargetCircle::IsDoIt
                               ((TargetCircle *)&pKVar2[0x1d].m_eType,iVar9);
            if (BVar12 != 0) {
              return iVar9;
            }
            iVar25 = this->m_nIndex;
          }
          else {
            iVar25 = this->m_nIndex;
          }
        }
      }
    }
  }
  else {
    iVar25 = this->m_nIndex;
  }
  iVar9 = ::::Npc[iVar25].m_SubWorldIndex;
  iVar4 = pKVar3->m_nIndex;
  iVar5 = ::::Npc[iVar4].m_MapX;
  iVar6 = ::::Npc[iVar4].m_MapY;
  iVar4 = ::::Npc[iVar4].m_RegionIndex;
  if ((iVar4 < 0) || (::::Npc[iVar25].m_RegionIndex < 0)) {
    return 0;
  }
  local_4c._M_impl._M_node_count = 0;
  local_4c._M_impl._M_header._M_color = _S_red;
  p_Var26 = &local_64._M_impl._M_header;
  local_4c._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_64._M_impl._M_node_count = 0;
  local_64._M_impl._M_header._M_color = _S_red;
  local_64._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  iVar10 = ::::Npc[iVar25].m_ActiveRadius / ::::SubWorld[iVar9].m_nCellWidth + 1;
  uVar17 = iVar5 - iVar6;
  iVar11 = ::::Npc[iVar25].m_ActiveRadius / ::::SubWorld[iVar9].m_nCellHeight + 1;
  p_Var1 = &local_4c._M_impl._M_header;
  uVar19 = iVar10 - iVar11 >> 0x1f;
  iVar25 = ((iVar10 - iVar11 ^ uVar19) - uVar19) + (iVar11 + iVar10) * 4;
  uVar19 = (int)(uVar17 + 0x10) >> 0x1f;
  iVar20 = iVar6 + iVar5;
  local_90 = 0;
  local_8c = 0;
  local_88 = 0;
  uVar21 = (int)(iVar20 - 0x10U) >> 0x1f;
  uVar22 = (int)(iVar20 - 0x20U) >> 0x1f;
  iVar24 = iVar4;
  local_64._M_impl._M_header._M_left = p_Var26;
  local_64._M_impl._M_header._M_right = p_Var26;
  local_4c._M_impl._M_header._M_left = p_Var1;
  local_4c._M_impl._M_header._M_right = p_Var1;
LAB_080ac03c:
  p_Var14 = local_4c._M_impl._M_header._M_left;
  for (pKVar7 = ::::SubWorld[iVar9].m_Region[iVar24].m_NpcList.m_pHead;
      local_4c._M_impl._M_header._M_left = p_Var14, pKVar7 != (KNode *)0x0; pKVar7 = pKVar7->m_pNext
      ) {
                    /* Unresolved local var: int xDis@[???]
                       Unresolved local var: int yDis@[???]
                       Unresolved local var: int nDis@[???] */
    pp_Var8 = pKVar7[1]._vptr_KNode;
                    /* try { // try from 080ac097 to 080ac1d4 has its CatchHandler @ 080ac6c4 */
    if (((pp_Var8 != (_func_int_varargs **)pKVar3->m_nIndex) &&
        (pp_Var8 != (_func_int_varargs **)this->m_nIndex)) &&
       (BVar12 = KNpc::IsHide4Npc(::::Npc + (int)pp_Var8,this->m_nIndex), BVar12 == 0)) {
      pp_Var8 = pKVar7[1]._vptr_KNode;
      uVar13 = (::::Npc[(int)pp_Var8].m_MapX - iVar5) - local_8c;
      uVar23 = (int)uVar13 >> 0x1f;
      iVar24 = (uVar23 ^ uVar13) - uVar23;
      if (((iVar24 <= iVar10) &&
          (uVar13 = (::::Npc[(int)pp_Var8].m_MapY - iVar6) - local_88, uVar23 = (int)uVar13 >> 0x1f,
          iVar18 = (uVar23 ^ uVar13) - uVar23, iVar18 <= iVar11)) &&
         (uVar13 = iVar24 - iVar18 >> 0x1f,
         (int)(((iVar24 - iVar18 ^ uVar13) - uVar13) + (iVar18 + iVar24) * 4) < iVar25)) {
        if (::::Npc[(int)pp_Var8].m_Kind == 0) {
          local_34.first = ::::Npc[(int)pp_Var8].m_CurrentLife;
          local_34.second = (int)pp_Var8;
          std::
          _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
          ::insert_unique(&local_6c,&local_64,&local_34);
        }
        else {
                    /* try { // try from 080ac221 to 080ac2bb has its CatchHandler @ 080ac6c4 */
          NVar15 = KNpcSet::GetRelation(&::::NpcSet,this->m_nIndex,(int)pp_Var8);
          if ((NVar15 & relation_enemy) != 0) {
            local_2c.second = (int)pKVar7[1]._vptr_KNode;
            local_2c.first = ::::Npc[local_2c.second].m_CurrentLife;
            std::
            _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
            ::insert_unique(&local_74,&local_4c,&local_2c);
          }
        }
      }
    }
    p_Var14 = local_4c._M_impl._M_header._M_left;
  }
  do {
    switch(local_90) {
    case 0:
      if ((iVar5 - iVar10 < 0) &&
         (iVar24 = ::::SubWorld[iVar9].m_Region[iVar4].m_nConnectRegion[2], -1 < iVar24))
      goto code_r0x080ac67d;
      break;
    case 1:
      if (((int)0x10 < iVar10 + iVar5) &&
         (iVar24 = ::::SubWorld[iVar9].m_Region[iVar4].m_nConnectRegion[6], -1 < iVar24)) {
        local_8c = 0xfffffff0;
        goto LAB_080ac43c;
      }
      break;
    case 2:
      if (iVar6 - iVar11 < 0) {
        iVar24 = ::::SubWorld[iVar9].m_Region[iVar4].m_nConnectRegion[4];
        if (-1 < iVar24) {
          local_8c = 0;
          local_88 = 0x20;
          goto LAB_080ac43c;
        }
LAB_080ac46e:
        local_88 = 0x20;
      }
      break;
    case 3:
      if (0x20 < iVar11 + iVar6) {
        iVar24 = ::::SubWorld[iVar9].m_Region[iVar4].m_nConnectRegion[0];
        if (-1 < iVar24) {
          local_8c = 0;
          local_88 = -0x20;
          goto LAB_080ac43c;
        }
LAB_080ac4a6:
        local_88 = -0x20;
      }
      break;
    case 4:
      if ((int)(((uVar17 ^ (int)uVar17 >> 0x1f) - ((int)uVar17 >> 0x1f)) + 8 + iVar20 * 4) < iVar25)
      {
        iVar24 = ::::SubWorld[iVar9].m_Region[iVar4].m_nConnectRegion[3];
        if (iVar24 < 0) goto LAB_080ac46e;
        local_8c = 0x10;
        local_88 = 0x20;
        goto LAB_080ac43c;
      }
      break;
    case 5:
      if ((int)(((iVar20 - 0x20U ^ uVar22) - uVar22) + ((iVar5 + 0x22) - iVar6) * 4) < iVar25) {
        iVar24 = ::::SubWorld[iVar9].m_Region[iVar4].m_nConnectRegion[1];
        if (iVar24 < 0) goto LAB_080ac4a6;
        local_8c = 0x10;
        local_88 = -0x20;
        goto LAB_080ac43c;
      }
      break;
    case 6:
      if ((int)(((iVar20 - 0x10U ^ uVar21) - uVar21) + ((iVar6 + 0x12) - iVar5) * 4) < iVar25) {
        iVar24 = ::::SubWorld[iVar9].m_Region[iVar4].m_nConnectRegion[5];
        if (iVar24 < 0) goto LAB_080ac46e;
        local_8c = 0xfffffff0;
        local_88 = 0x20;
        goto LAB_080ac43c;
      }
      break;
    case 7:
      if ((int)(((uVar17 + 0x10 ^ uVar19) - uVar19) + ((0x32 - iVar6) - iVar5) * 4) < iVar25) {
        iVar24 = ::::SubWorld[iVar9].m_Region[iVar4].m_nConnectRegion[7];
        if (iVar24 < 0) goto LAB_080ac4a6;
        local_8c = 0xfffffff0;
        local_88 = -0x20;
        goto LAB_080ac43c;
      }
      break;
    default:
      p_Var16 = local_64._M_impl._M_header._M_left;
      if (p_Var1 == p_Var14) goto joined_r0x080ac270;
      goto LAB_080ac1c6;
    }
    local_90 = local_90 + 1;
  } while( true );
  while( true ) {
    p_Var14 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var14);
    p_Var16 = local_64._M_impl._M_header._M_left;
    if (p_Var1 == p_Var14) break;
LAB_080ac1c6:
    BVar12 = KFightPartner::TargetCircle::IsDoIt
                       ((TargetCircle *)&pKVar2[0x1d].m_eType,(int)p_Var14[1]._M_parent);
    if (BVar12 != 0) goto LAB_080ac1d9;
  }
joined_r0x080ac270:
  do {
    p_Var14 = p_Var16;
    if (p_Var14 == p_Var26) break;
    NVar15 = KNpcSet::GetRelation(&::::NpcSet,this->m_nIndex,(int)p_Var14[1]._M_parent);
    if (((NVar15 & relation_enemy) != 0) &&
       (BVar12 = KFightPartner::TargetCircle::IsDoIt
                           ((TargetCircle *)&pKVar2[0x1d].m_eType,(int)p_Var14[1]._M_parent),
       BVar12 != 0)) goto LAB_080ac1d9;
    p_Var16 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var14);
  } while( true );
  p_Var26 = (_Rb_tree_node_base *)0x0;
  goto LAB_080ac1dc;
code_r0x080ac67d:
  local_8c = 0x10;
LAB_080ac43c:
  local_90 = local_90 + 1;
  goto LAB_080ac03c;
LAB_080ac1d9:
  p_Var26 = p_Var14[1]._M_parent;
LAB_080ac1dc:
                    /* try { // try from 080ac1e9 to 080ac1ed has its CatchHandler @ 080ac68d */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_64,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_64._M_impl._M_header._M_parent);
                    /* try { // try from 080ac1fb to 080ac1ff has its CatchHandler @ 080ac6c0 */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_4c,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_4c._M_impl._M_header._M_parent);
  return (int)p_Var26;
}

// ============================================================================
// KNpcAI::ProcessPartnerRascal
// Address : 0x080ac700  |  Size: 468 bytes
// Symbol  : _ZN6KNpcAI20ProcessPartnerRascalEv
// ============================================================================
/* DWARF original prototype: void ProcessPartnerRascal(KNpcAI * this) */

void __thiscall KNpcAI::ProcessPartnerRascal(KNpcAI *this)

{
  KPartner *pKVar1;
  NPCCMD NVar2;
  KNpc *pKVar3;
  int iVar4;
  BOOL BVar5;
  int iVar6;
  UINT UVar7;
  int iVar8;
  KFightPartner *pFightPartner;
  
                    /* Unresolved local var: KPartner * pPartner@[???]
                       Unresolved local var: KPlayer * pOwnerPlayer@[???] */
  CheckAttackTarget(this);
  pKVar1 = ::::Npc[this->m_nIndex].m_pPartner;
  if (pKVar1 == (KPartner *)0x0) {
    return;
  }
  pFightPartner = (KFightPartner *)0x0;
  iVar4 = (**pKVar1->_vptr_KPartner)(pKVar1,1,&pFightPartner);
  if (iVar4 == 0) {
    return;
  }
  if (pFightPartner == (KFightPartner *)0x0) {
    return;
  }
  if ((::::Npc[this->m_nIndex].m_pPartner)->m_pPlayer == (KPlayer *)0x0) {
    return;
  }
  BVar5 = ProcessPartnerAIBase(this);
  if (BVar5 != 0) {
    return;
  }
  iVar4 = this->m_nIndex;
  iVar8 = ::::Npc[iVar4].m_CurrentLifeMax_Yin;
  if (::::Npc[iVar4].m_CurrentLifeMax_Yin < ::::Npc[iVar4].m_CurrentLifeMax_Yan) {
    iVar8 = ::::Npc[iVar4].m_CurrentLifeMax_Yan;
  }
  if ((::::Npc[iVar4].m_CurrentLife * 100 < iVar8 * ::::Npc[iVar4].m_AiParam[1]) &&
     (iVar8 = ::::Npc[iVar4].m_nLastDamageIdx, 0 < iVar8)) {
    if ((::::Npc[iVar8].m_dwID != 0) &&
       ((NVar2 = ::::Npc[iVar8].m_eDoing, NVar2 != do_death && (NVar2 != do_revive)))) {
                    /* Unresolved local var: int nDisSquare@[???] */
      iVar6 = KNpcSet::GetDistanceSquare(iVar8,iVar4);
      if (0 < iVar6) {
        iVar4 = this->m_nIndex;
        if (::::Npc[iVar4].m_VisionRadius * ::::Npc[iVar4].m_VisionRadius <= iVar6)
        goto LAB_080ac837;
        BVar5 = KNpc::IsHide4Npc(::::Npc + iVar8,iVar4);
        if (BVar5 == 0) {
                    /* Unresolved local var: int Random@[???] */
          UVar7 = g_Random(100);
          iVar4 = this->m_nIndex;
          if ((int)UVar7 <= ::::Npc[iVar4].m_AiParam[2]) {
            Flee(this,::::Npc[iVar4].m_nLastDamageIdx);
            return;
          }
          goto LAB_080ac837;
        }
      }
      iVar4 = this->m_nIndex;
    }
  }
LAB_080ac837:
  pKVar3 = ::::Npc;
  iVar8 = ::::Npc[iVar4].m_nPeopleIdx;
  if (iVar8 < 1) {
    iVar8 = PartnerRascalFindAim2(this);
    pKVar3[iVar4].m_nPeopleIdx = iVar8;
    iVar8 = ::::Npc[this->m_nIndex].m_nPeopleIdx;
    if (iVar8 < 1) {
      KFightPartner::RunToOwner(pFightPartner);
      return;
    }
  }
  FollowAttack(this,iVar8);
  return;
}

// ============================================================================
// KNpcAI::Activate
// Address : 0x080ac8e0  |  Size: 304 bytes
// Symbol  : _ZN6KNpcAI8ActivateEi
// ============================================================================
/* DWARF original prototype: void Activate(KNpcAI * this, int nIndex) */

void __thiscall KNpcAI::Activate(KNpcAI *this,int nIndex)

{
  int iVar1;
  int iVar2;
  KNpc *pKVar3;
  
                    /* Unresolved local var: int nCurTime@[???] */
  pKVar3 = ::::Npc;
  this->m_nIndex = nIndex;
  if (pKVar3[nIndex].m_Kind == 1) {
    ProcessPlayer(this);
    return;
  }
  if (nIndex == pKVar3[nIndex].m_nPeopleIdx) {
    pKVar3[nIndex].m_nPeopleIdx = 0;
  }
  iVar1 = this->m_nIndex;
  iVar2 = ::::Npc[iVar1].m_CurrentLifeMax_Yan;
  if (iVar2 <= ::::Npc[iVar1].m_CurrentLifeMax_Yin) {
    iVar2 = ::::Npc[iVar1].m_CurrentLifeMax_Yin;
  }
  if ((iVar2 != 0) &&
     (::::Npc[iVar1].m_NextAITime <=
      (int)::::SubWorld[::::Npc[iVar1].m_SubWorldIndex].m_dwCurrentTime)) {
    switch(::::Npc[iVar1].m_AiMode) {
    case 1:
      ProcessAIType01(this);
      return;
    case 2:
      ProcessAIType02(this);
      return;
    case 3:
      ProcessAIType03(this);
      return;
    case 4:
      ProcessAIType04(this);
      return;
    case 5:
      ProcessAIType05(this);
      return;
    case 6:
      ProcessAIType06(this);
      return;
    case 7:
      ProcessAIType07(this);
      return;
    case 8:
      ProcessAIType08(this);
      return;
    case 9:
      ProcessAIType09(this);
      return;
    case 10:
      ProcessAIType10(this);
      return;
    case 0x15:
      ProcessPartnerBrave(this);
      return;
    case 0x16:
      ProcessPartnerGuard(this);
      return;
    case 0x17:
      ProcessPartnerRascal(this);
      return;
    case 0x18:
      ProcessPartnerRecreance(this);
      return;
    }
  }
  return;
}
