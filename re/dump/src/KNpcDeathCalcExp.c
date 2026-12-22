/*
 * KNpcDeathCalcExp
 * Tinh chia EXP va chu so huu do roi theo sat thuong (toan bo 6 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_ea07758400b69bdd13079f2f3540a9cbdd5a9ca87a61143dbb27cdb28205ad9f)
 * Functions: 6/6 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080b2710  (  91 bytes)  KNpcDeathCalcExp::Active  [ok]
// 0x080b2770  ( 243 bytes)  KNpcDeathCalcExp::AddDamage  [ok]
// 0x080b2870  (  23 bytes)  KNpcDeathCalcExp::Clear  [ok]
// 0x080b2890  (  37 bytes)  KNpcDeathCalcExp::Init  [ok]
// 0x080b28c0  ( 693 bytes)  KNpcDeathCalcExp::CalcExp  [ok]
// 0x080b2b80  (1072 bytes)  KNpcDeathCalcExp::GetDistributeInfo  [ok]

// ============================================================================
// KNpcDeathCalcExp::Active
// Address : 0x080b2710  |  Size: 91 bytes
// Symbol  : _ZN16KNpcDeathCalcExp6ActiveEv
// ============================================================================
/* DWARF original prototype: void Active(KNpcDeathCalcExp * this) */

void __thiscall KNpcDeathCalcExp::Active(KNpcDeathCalcExp *this)

{
  int iVar1;
  int iVar2;
  
  if (::::Npc[this->m_nNpcIdx].m_Kind == 0) {
    iVar2 = 0;
    do {
                    /* Unresolved local var: int i@[???] */
      if ((0 < *(int *)((int)&this->m_sCalcInfo[0].m_nAttackIdx + iVar2)) &&
         (iVar1 = *(int *)((int)&this->m_sCalcInfo[0].m_nTime + iVar2) + -1,
         *(int *)((int)&this->m_sCalcInfo[0].m_nTime + iVar2) = iVar1, iVar1 < 1)) {
        *(undefined4 *)((int)&this->m_sCalcInfo[0].m_nTime + iVar2) = 0;
        *(undefined4 *)((int)&this->m_sCalcInfo[0].m_nAttackIdx + iVar2) = 0;
        *(undefined4 *)((int)&this->m_sCalcInfo[0].m_nTotalDamage + iVar2) = 0;
      }
      iVar2 = iVar2 + 0xc;
    } while (iVar2 != 0x24);
  }
  return;
}

// ============================================================================
// KNpcDeathCalcExp::AddDamage
// Address : 0x080b2770  |  Size: 243 bytes
// Symbol  : _ZN16KNpcDeathCalcExp9AddDamageEii
// ============================================================================
/* DWARF original prototype: void AddDamage(KNpcDeathCalcExp * this, int nPlayerIdx, int nDamage) */

void __thiscall KNpcDeathCalcExp::AddDamage(KNpcDeathCalcExp *this,int nPlayerIdx,int nDamage)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  
                    /* Unresolved local var: int i@[???] */
  if ((((::::Npc[this->m_nNpcIdx].m_Kind == 0) && (nPlayerIdx - 1U < 0x4af)) &&
      (0 < ::::Player[nPlayerIdx].m_nIndex)) &&
     ((::::Player[nPlayerIdx].m_cTeam.m_nFlag == 0 ||
      ((nPlayerIdx = ::::g_Team[::::Player[nPlayerIdx].m_cTeam.m_nID].m_nCaptain,
       nPlayerIdx - 1U < 0x4af && (0 < ::::Player[nPlayerIdx].m_nIndex)))))) {
    iVar2 = this->m_sCalcInfo[0].m_nAttackIdx;
    iVar4 = 0;
    if (iVar2 != nPlayerIdx) {
      iVar3 = this->m_sCalcInfo[1].m_nAttackIdx;
      iVar4 = 1;
      if (iVar3 != nPlayerIdx) {
        iVar4 = this->m_sCalcInfo[2].m_nAttackIdx;
        if (iVar4 != nPlayerIdx) {
          iVar5 = 0;
          if ((iVar2 != 0) && (iVar5 = 1, iVar3 != 0)) {
            if (iVar4 != 0) {
              return;
            }
            iVar5 = 2;
          }
          this->m_sCalcInfo[iVar5].m_nAttackIdx = nPlayerIdx;
          this->m_sCalcInfo[iVar5].m_nTime = 0x4b0;
          this->m_sCalcInfo[iVar5].m_nTotalDamage = nDamage;
          return;
        }
        iVar4 = 2;
      }
    }
    piVar1 = &this->m_sCalcInfo[iVar4].m_nTotalDamage;
    *piVar1 = *piVar1 + nDamage;
    this->m_sCalcInfo[iVar4].m_nTime = 0x4b0;
  }
  return;
}

// ============================================================================
// KNpcDeathCalcExp::Clear
// Address : 0x080b2870  |  Size: 23 bytes
// Symbol  : _ZN16KNpcDeathCalcExp5ClearEv
// ============================================================================
/* DWARF original prototype: void Clear(KNpcDeathCalcExp * this) */

void __thiscall KNpcDeathCalcExp::Clear(KNpcDeathCalcExp *this)

{
  int iVar1;
  
  for (iVar1 = 9; this = (KNpcDeathCalcExp *)this->m_sCalcInfo, iVar1 != 0; iVar1 = iVar1 + -1) {
    ((anon_struct_dwarf_2402e *)this)->m_nAttackIdx = 0;
  }
  return;
}

// ============================================================================
// KNpcDeathCalcExp::Init
// Address : 0x080b2890  |  Size: 37 bytes
// Symbol  : _ZN16KNpcDeathCalcExp4InitEi
// ============================================================================
/* DWARF original prototype: void Init(KNpcDeathCalcExp * this, int nNpcIdx) */

void __thiscall KNpcDeathCalcExp::Init(KNpcDeathCalcExp *this,int nNpcIdx)

{
  int iVar1;
  
  this->m_nNpcIdx = nNpcIdx & ~(nNpcIdx >> 0x1f);
  for (iVar1 = 9; this = (KNpcDeathCalcExp *)this->m_sCalcInfo, iVar1 != 0; iVar1 = iVar1 + -1) {
    ((anon_struct_dwarf_2402e *)this)->m_nAttackIdx = 0;
  }
  return;
}

// ============================================================================
// KNpcDeathCalcExp::CalcExp
// Address : 0x080b28c0  |  Size: 693 bytes
// Symbol  : _ZN16KNpcDeathCalcExp7CalcExpEi
// ============================================================================
/* DWARF original prototype: int CalcExp(KNpcDeathCalcExp * this, int nAttacker) */

int __thiscall KNpcDeathCalcExp::CalcExp(KNpcDeathCalcExp *this,int nAttacker)

{
  int iVar1;
  int iVar2;
  uint uVar3;
  int *piVar4;
  int iVar5;
  int local_28;
  int nMaxPlayer;
  int nPlayer;
  int local_1c;
  
                    /* Unresolved local var: float fTempScale@[???]
                       Unresolved local var: int nTempExp@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int nDamage@[???] */
  iVar1 = ::::Npc[this->m_nNpcIdx].m_CurrentLifeMax_Yin;
  if (::::Npc[this->m_nNpcIdx].m_CurrentLifeMax_Yin < ::::Npc[this->m_nNpcIdx].m_CurrentLifeMax_Yan)
  {
    iVar1 = ::::Npc[this->m_nNpcIdx].m_CurrentLifeMax_Yan;
  }
  nMaxPlayer = 0;
  if (0 < iVar1) {
    local_28 = 0;
    local_1c = 0;
    do {
      while (iVar1 = *(int *)((int)&this->m_sCalcInfo[0].m_nAttackIdx + local_1c), 0 < iVar1) {
        if ((::::Player[iVar1].m_cTeam.m_nFlag != 0) &&
           (iVar2 = ::::Player[iVar1].m_cTeam.m_nID, -1 < iVar2)) {
                    /* Unresolved local var: int nTeam@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nMinDistance@[???] */
          iVar1 = KNpcSet::GetDistanceSquare
                            (this->m_nNpcIdx,::::Player[::::g_Team[iVar2].m_nCaptain].m_nIndex);
          if ((iVar1 < 0) || (0xfffff < iVar1)) {
            nPlayer = 0;
            iVar1 = 0x100000;
          }
          else {
            nPlayer = ::::g_Team[iVar2].m_nCaptain;
          }
          iVar5 = 0;
          piVar4 = ::::g_Team[iVar2].m_nMember;
          do {
            if (((0 < *piVar4) &&
                (iVar2 = KNpcSet::GetDistanceSquare(this->m_nNpcIdx,::::Player[*piVar4].m_nIndex),
                -1 < iVar2)) && (iVar2 < iVar1)) {
              nPlayer = *piVar4;
              iVar1 = iVar2;
            }
            iVar5 = iVar5 + 1;
            piVar4 = piVar4 + 1;
          } while (iVar5 != 7);
          if (0 < nPlayer) {
            iVar1 = *(int *)((int)&this->m_sCalcInfo[0].m_nTotalDamage + local_1c);
            if (local_28 < iVar1) {
              nMaxPlayer = nPlayer;
              local_28 = iVar1;
            }
            iVar2 = this->m_nNpcIdx;
            iVar5 = ::::Npc[iVar2].m_CurrentLifeMax_Yin;
            if (::::Npc[iVar2].m_CurrentLifeMax_Yin < ::::Npc[iVar2].m_CurrentLifeMax_Yan) {
              iVar5 = ::::Npc[iVar2].m_CurrentLifeMax_Yan;
            }
            KPlayer::AddExp(::::Player + nPlayer,
                            (int)ROUND(((float)iVar1 / (float)iVar5) *
                                       (float)::::Npc[iVar2].m_Experience),::::Npc[iVar2].m_Level,
                            nAttacker);
          }
          break;
        }
        uVar3 = KNpcSet::GetDistanceSquare(this->m_nNpcIdx,::::Player[iVar1].m_nIndex);
        if (0xfffff < uVar3) break;
        iVar1 = *(int *)((int)&this->m_sCalcInfo[0].m_nTotalDamage + local_1c);
        if (local_28 < iVar1) {
          nMaxPlayer = *(int *)((int)&this->m_sCalcInfo[0].m_nAttackIdx + local_1c);
          local_28 = iVar1;
        }
        iVar2 = this->m_nNpcIdx;
        iVar5 = ::::Npc[iVar2].m_CurrentLifeMax_Yin;
        if (::::Npc[iVar2].m_CurrentLifeMax_Yin < ::::Npc[iVar2].m_CurrentLifeMax_Yan) {
          iVar5 = ::::Npc[iVar2].m_CurrentLifeMax_Yan;
        }
        KPlayer::AddExp(::::Player + *(int *)((int)&this->m_sCalcInfo[0].m_nAttackIdx + local_1c),
                        (int)ROUND(((float)iVar1 / (float)iVar5) *
                                   (float)::::Npc[iVar2].m_Experience),::::Npc[iVar2].m_Level,
                        nAttacker);
        local_1c = local_1c + 0xc;
        if (local_1c == 0x24) {
          return nMaxPlayer;
        }
      }
                    /* Unresolved local var: int nDistance@[???] */
      local_1c = local_1c + 0xc;
    } while (local_1c != 0x24);
  }
  return nMaxPlayer;
}

// ============================================================================
// KNpcDeathCalcExp::GetDistributeInfo
// Address : 0x080b2b80  |  Size: 1072 bytes
// Symbol  : _ZN16KNpcDeathCalcExp17GetDistributeInfoERNS_15TDistributeInfoEi
// ============================================================================
/* DWARF original prototype: void GetDistributeInfo(KNpcDeathCalcExp * this, TDistributeInfo *
   DistributeInfo, int nBonusPlan) */

void __thiscall
KNpcDeathCalcExp::GetDistributeInfo
          (KNpcDeathCalcExp *this,TDistributeInfo *DistributeInfo,int nBonusPlan)

{
  short sVar1;
  int iVar2;
  int iVar3;
  TDistribute *pTVar4;
  TDistribute *pTVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  int *piVar11;
  TDistributeInfo *pTVar12;
  int local_80;
  int local_7c;
  int local_78;
  TDistributeInfo *local_74;
  int local_70;
  int local_6c;
  int nAttacker_ply;
  int nTeam;
  int nCurMemberCount;
  int i;
  int local_4c;
  int i_1;
  int local_44;
  TDistributeInfo *local_40;
  int local_38;
  int local_30 [8];
  
                    /* Unresolved local var: float fTempScale@[???]
                       Unresolved local var: int nTempExp@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int nDamage@[???]
                       Unresolved local var: int nMaxPlayer@[???] */
  memset(DistributeInfo,0,0xe0);
  local_44 = 0;
  local_40 = DistributeInfo;
  do {
    iVar2 = *(int *)((int)&this->m_sCalcInfo[0].m_nAttackIdx + local_44);
    if (0 < iVar2) {
      if ((::::Player[iVar2].m_cTeam.m_nFlag == 0) ||
         (iVar8 = ::::Player[iVar2].m_cTeam.m_nID, iVar8 < 0)) {
        local_40->cDistribute[0].nTeamId = -1;
        iVar8 = (*(int *)((int)&this->m_sCalcInfo[0].m_nTotalDamage + local_44) * 100) / 100;
        if (0 < iVar8) {
          i_1 = 0;
          local_6c = 0;
          local_70 = 0;
          DistributeInfo->nTotalBonus = DistributeInfo->nTotalBonus + iVar8;
          pTVar12 = DistributeInfo;
          if (DistributeInfo->cDistribute[0].nTeamId == -1) goto LAB_080b2e29;
          do {
            do {
              i_1 = i_1 + 1;
              pTVar4 = pTVar12->cDistribute;
              local_70 = local_70 + 9;
              local_6c = local_6c + 0x48;
              if (i_1 == 3) goto joined_r0x080b2fa5;
              pTVar5 = pTVar12->cDistribute;
              pTVar12 = (TDistributeInfo *)(pTVar4 + 1);
            } while (pTVar5[1].nTeamId != -1);
LAB_080b2e29:
                    /* Unresolved local var: BOOL bFind@[???]
                       Unresolved local var: int j@[???] */
            sVar1 = pTVar12->cDistribute[0].sTeamPlayerCount;
            if (0 < sVar1) {
              if (iVar2 == pTVar12->cDistribute[0].cBonusData[0].nPlayerIndex) {
                iVar6 = 0;
LAB_080b2f8d:
                piVar11 = &DistributeInfo->cDistribute[0].cBonusData[local_70 + iVar6].nBonusRate;
                *piVar11 = *piVar11 + iVar8;
                goto joined_r0x080b2fa5;
              }
              iVar6 = 0;
              iVar7 = (int)&DistributeInfo->cDistribute[0].cBonusData[0].nPlayerIndex + local_6c;
              while (iVar6 = iVar6 + 1, iVar6 != sVar1) {
                piVar11 = (int *)(iVar7 + 8);
                iVar7 = iVar7 + 8;
                if (iVar2 == *piVar11) goto LAB_080b2f8d;
              }
            }
          } while (0 < sVar1);
          DistributeInfo->cDistribute[i_1].sTeamPlayerCount = sVar1 + 1;
          DistributeInfo->cDistribute[i_1].cBonusData[(short)(sVar1 + 1) + -1].nBonusRate = iVar8;
          DistributeInfo->cDistribute[i_1].cBonusData
          [DistributeInfo->cDistribute[i_1].sTeamPlayerCount + -1].nPlayerIndex = iVar2;
          DistributeInfo->nTotalPlayerCount = DistributeInfo->nTotalPlayerCount + 1;
        }
      }
      else {
        local_40->cDistribute[0].nTeamId = iVar8;
        piVar11 = local_30;
                    /* Unresolved local var: int nPlayer@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nMinDistance@[???]
                       Unresolved local var: int[8] nTeamMember@[???] */
        for (iVar8 = 8; iVar8 != 0; iVar8 = iVar8 + -1) {
          *piVar11 = 0;
          piVar11 = piVar11 + 1;
        }
        iVar8 = ::::Player[iVar2].m_cTeam.m_nID;
        iVar6 = KNpcSet::GetDistanceSquare
                          (this->m_nNpcIdx,::::Player[::::g_Team[iVar8].m_nCaptain].m_nIndex);
        if ((iVar6 < 0) || (0xfffff < iVar6)) {
          nCurMemberCount = 0;
        }
        else {
          nCurMemberCount = 1;
          local_30[0] = ::::g_Team[iVar8].m_nCaptain;
        }
        piVar11 = ::::g_Team[iVar8].m_nMember;
        iVar6 = 0;
        do {
          if (((0 < *piVar11) &&
              (iVar7 = KNpcSet::GetDistanceSquare(this->m_nNpcIdx,::::Player[*piVar11].m_nIndex),
              -1 < iVar7)) && (iVar7 < 0x100000)) {
            local_30[nCurMemberCount] = *piVar11;
            nCurMemberCount = nCurMemberCount + 1;
          }
          iVar6 = iVar6 + 1;
          piVar11 = piVar11 + 1;
        } while (iVar6 != 7);
        if (0 < nCurMemberCount) {
                    /* Unresolved local var: int nBonus@[???] */
          local_38 = 0;
          iVar6 = *(int *)((int)&this->m_sCalcInfo[0].m_nTotalDamage + local_44);
          iVar7 = ((100 - nBonusPlan) * iVar6) / 100;
          do {
            iVar3 = local_30[local_38];
            if (iVar2 == iVar3) {
              if (nBonusPlan == 0) {
                local_4c = iVar6 / nCurMemberCount;
              }
              else {
                local_4c = iVar7 / nCurMemberCount + (nBonusPlan * iVar6) / 100;
              }
            }
            else {
              local_4c = iVar7 / nCurMemberCount;
            }
            if (0 < local_4c) {
              i = 0;
              local_78 = 0;
              DistributeInfo->nTotalBonus = DistributeInfo->nTotalBonus + local_4c;
              local_74 = DistributeInfo;
              local_7c = 0;
              local_80 = 0;
              pTVar12 = DistributeInfo;
              do {
                if (iVar8 == pTVar12->cDistribute[0].nTeamId) {
                    /* Unresolved local var: BOOL bFind@[???]
                       Unresolved local var: int j@[???] */
                  sVar1 = pTVar12->cDistribute[0].sTeamPlayerCount;
                  if (0 < sVar1) {
                    if (iVar3 == pTVar12->cDistribute[0].cBonusData[0].nPlayerIndex) {
                      iVar9 = 0;
LAB_080b2f51:
                      piVar11 = &DistributeInfo->cDistribute[0].cBonusData[local_80 + iVar9].
                                 nBonusRate;
                      *piVar11 = *piVar11 + local_4c;
                      break;
                    }
                    iVar9 = 0;
                    iVar10 = (int)&DistributeInfo->cDistribute[0].cBonusData[0].nPlayerIndex +
                             local_7c;
                    while (iVar9 = iVar9 + 1, iVar9 != sVar1) {
                      piVar11 = (int *)(iVar10 + 8);
                      iVar10 = iVar10 + 8;
                      if (iVar3 == *piVar11) goto LAB_080b2f51;
                    }
                  }
                  if ((iVar8 != -1) || (sVar1 < 1)) {
                    local_74->cDistribute[0].sTeamPlayerCount = sVar1 + 1;
                    DistributeInfo->cDistribute[0].cBonusData[(short)(sVar1 + 1) + local_78 + -1].
                    nBonusRate = local_4c;
                    DistributeInfo->cDistribute[0].cBonusData
                    [local_74->cDistribute[0].sTeamPlayerCount + local_78 + -1].nPlayerIndex = iVar3
                    ;
                    DistributeInfo->nTotalPlayerCount = DistributeInfo->nTotalPlayerCount + 1;
                    break;
                  }
                }
                i = i + 1;
                pTVar12 = (TDistributeInfo *)(pTVar12->cDistribute + 1);
                local_80 = local_80 + 9;
                local_7c = local_7c + 0x48;
                local_78 = local_78 + 9;
                local_74 = (TDistributeInfo *)(local_74->cDistribute + 1);
              } while (i != 3);
            }
            local_38 = local_38 + 1;
          } while (local_38 != nCurMemberCount);
        }
      }
    }
joined_r0x080b2fa5:
    local_40 = (TDistributeInfo *)(local_40->cDistribute + 1);
    local_44 = local_44 + 0xc;
    if (local_44 == 0x24) {
      return;
    }
  } while( true );
}
