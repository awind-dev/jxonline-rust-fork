/*
 * KTeam
 * To doi (toan bo 23 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_295e7888d9043bde4d9bb87a792a2547d78f7d00c0b721e8d31ad31e8583723b)
 * Functions: 23/23 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080e4720  (  64 bytes)  KTeam::Release  [ok]
// 0x080e4780  (  13 bytes)  KTeam::SetIndex  [ok]
// 0x080e4790  (  31 bytes)  KTeam::FindFree  [ok]
// 0x080e47b0  (  82 bytes)  KTeam::FindMemberID  [ok]
// 0x080e4810  (  44 bytes)  KTeam::FindMemberPos  [ok]
// 0x080e4840  (  11 bytes)  KTeam::IsOpen  [ok]
// 0x080e4850  (  89 bytes)  KTeam::CheckAddCondition  [ok]
// 0x080e48b0  (  53 bytes)  KTeam::FindMember  [ok]
// 0x080e48f0  (  41 bytes)  KTeam::InTeam  [ok]
// 0x080e4920  (  35 bytes)  KTeam::CreateTeam  [ok]
// 0x080e4950  ( 313 bytes)  KTeam::AutoFindNewCaption  [ok]
// 0x080e4a90  (  49 bytes)  KTeam::CheckIn  [ok]
// 0x080e4ad0  (   5 bytes)  KTeam::ReCalcResistEffect  [ok]
// 0x080e4ee0  ( 210 bytes)  KTeam::GetAroundTeammateNum  [ok]
// 0x080e4fc0  (  46 bytes)  KTeam::CalcCaptainPower  [ok]
// 0x080e4ff0  (  57 bytes)  KTeam::CheckFull  [ok]
// 0x080e5030  ( 103 bytes)  KTeam::AddMember  [ok]
// 0x080e50a0  ( 304 bytes)  KTeam::SetTeamClose  [ok]
// 0x080e51d0  ( 452 bytes)  KTeam::SetTeamOpen  [ok]
// 0x080e55d0  ( 526 bytes)  KTeam::QuitTeam  [ok]
// 0x080e57e0  ( 394 bytes)  KTeam::AutoChangeCaption  [ok]
// 0x080e5970  (1493 bytes)  KTeam::BuildATeam  [ok]
// 0x080e5f50  ( 841 bytes)  KTeam::DeleteMember  [ok]

// ============================================================================
// KTeam::Release
// Address : 0x080e4720  |  Size: 64 bytes
// Symbol  : _ZN5KTeam7ReleaseEv
// ============================================================================
/* DWARF original prototype: void Release(KTeam * this) */

void __thiscall KTeam::Release(KTeam *this)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[???] */
  iVar1 = 1;
  this->m_nCaptain = -1;
  this->m_nMemNum = 0;
  do {
    this->m_nMember[iVar1 + -1] = -1;
    iVar1 = iVar1 + 1;
  } while (iVar1 != 8);
  this->m_nState = 0;
  this->m_bIsAutoRelease = 1;
  return;
}

// ============================================================================
// KTeam::SetIndex
// Address : 0x080e4780  |  Size: 13 bytes
// Symbol  : _ZN5KTeam8SetIndexEi
// ============================================================================
/* DWARF original prototype: void SetIndex(KTeam * this, int nIndex) */

void __thiscall KTeam::SetIndex(KTeam *this,int nIndex)

{
  this->m_nIndex = nIndex;
  return;
}

// ============================================================================
// KTeam::FindFree
// Address : 0x080e4790  |  Size: 31 bytes
// Symbol  : _ZN5KTeam8FindFreeEv
// ============================================================================
/* DWARF original prototype: int FindFree(KTeam * this) */

int __thiscall KTeam::FindFree(KTeam *this)

{
  int iVar1;
  
  iVar1 = 0;
  do {
                    /* Unresolved local var: int i@[???] */
    if (this->m_nMember[iVar1] < 0) {
      return iVar1;
    }
    iVar1 = iVar1 + 1;
  } while (iVar1 != 7);
  return -1;
}

// ============================================================================
// KTeam::FindMemberID
// Address : 0x080e47b0  |  Size: 82 bytes
// Symbol  : _ZN5KTeam12FindMemberIDEm
// ============================================================================
/* DWARF original prototype: int FindMemberID(KTeam * this, DWORD dwNpcID) */

int __thiscall KTeam::FindMemberID(KTeam *this,DWORD dwNpcID)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[DW_OP_reg2(EDX)] */
  iVar1 = 0;
  while ((this->m_nMember[iVar1] < 0 ||
         (::::Npc[::::Player[this->m_nMember[iVar1]].m_nIndex].m_dwID != dwNpcID))) {
    iVar1 = iVar1 + 1;
    if (iVar1 == 7) {
      return -1;
    }
  }
  return iVar1;
}

// ============================================================================
// KTeam::FindMemberPos
// Address : 0x080e4810  |  Size: 44 bytes
// Symbol  : _ZN5KTeam13FindMemberPosEi
// ============================================================================
/* DWARF original prototype: int FindMemberPos(KTeam * this, int nIdx) */

int __thiscall KTeam::FindMemberPos(KTeam *this,int nIdx)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[???] */
  iVar1 = 0;
  while ((this->m_nMember[iVar1] < 1 || (this->m_nMember[iVar1] != nIdx))) {
    iVar1 = iVar1 + 1;
    if (iVar1 == 7) {
      return -1;
    }
  }
  return iVar1;
}

// ============================================================================
// KTeam::IsOpen
// Address : 0x080e4840  |  Size: 11 bytes
// Symbol  : _ZN5KTeam6IsOpenEv
// ============================================================================
/* DWARF original prototype: BOOL IsOpen(KTeam * this) */

BOOL __thiscall KTeam::IsOpen(KTeam *this)

{
  return this->m_nState;
}

// ============================================================================
// KTeam::CheckAddCondition
// Address : 0x080e4850  |  Size: 89 bytes
// Symbol  : _ZN5KTeam17CheckAddConditionEi
// ============================================================================
/* DWARF original prototype: BOOL CheckAddCondition(KTeam * this, int nPlayerIndex) */

BOOL __thiscall KTeam::CheckAddCondition(KTeam *this,int nPlayerIndex)

{
  uint uVar1;
  
  uVar1 = 1;
  if (::::Npc[::::Player[nPlayerIndex].m_nIndex].m_Camp != 0) {
    uVar1 = (uint)(::::Npc[::::Player[this->m_nCaptain].m_nIndex].m_Camp != 0);
  }
  return uVar1;
}

// ============================================================================
// KTeam::FindMember
// Address : 0x080e48b0  |  Size: 53 bytes
// Symbol  : _ZN5KTeam10FindMemberEi
// ============================================================================
/* DWARF original prototype: int FindMember(KTeam * this, int nPlayerIndex) */

int __thiscall KTeam::FindMember(KTeam *this,int nPlayerIndex)

{
  int iVar1;
  int iVar2;
  
                    /* Unresolved local var: int i@[???] */
  if (this->m_nMemNum < 1) {
LAB_080e48dd:
    iVar2 = -1;
  }
  else {
    iVar1 = this->m_nMember[0];
    iVar2 = 0;
    while (iVar1 != nPlayerIndex) {
      if (iVar2 + 1 == this->m_nMemNum) goto LAB_080e48dd;
      iVar1 = this->m_nMember[iVar2 + 1];
      iVar2 = iVar2 + 1;
    }
  }
  return iVar2;
}

// ============================================================================
// KTeam::InTeam
// Address : 0x080e48f0  |  Size: 41 bytes
// Symbol  : _ZN5KTeam6InTeamEi
// ============================================================================
/* DWARF original prototype: BOOL InTeam(KTeam * this, int nPlayerIndex) */

BOOL __thiscall KTeam::InTeam(KTeam *this,int nPlayerIndex)

{
  uint uVar1;
  
  uVar1 = 1;
  if (this->m_nCaptain != nPlayerIndex) {
    uVar1 = FindMember(this,nPlayerIndex);
    uVar1 = ~uVar1 >> 0x1f;
  }
  return uVar1;
}

// ============================================================================
// KTeam::CreateTeam
// Address : 0x080e4920  |  Size: 35 bytes
// Symbol  : _ZN5KTeam10CreateTeamEi
// ============================================================================
/* DWARF original prototype: BOOL CreateTeam(KTeam * this, int nPlayerIndex) */

BOOL __thiscall KTeam::CreateTeam(KTeam *this,int nPlayerIndex)

{
  Release(this);
  this->m_nCaptain = nPlayerIndex;
  return 1;
}

// ============================================================================
// KTeam::AutoFindNewCaption
// Address : 0x080e4950  |  Size: 313 bytes
// Symbol  : _ZN5KTeam18AutoFindNewCaptionEv
// ============================================================================
/* DWARF original prototype: int AutoFindNewCaption(KTeam * this) */

int __thiscall KTeam::AutoFindNewCaption(KTeam *this)

{
  int iVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  int nMaxPos;
  int nSameMaxPos;
  uint local_18;
  DWORD dwSameMaxLevel;
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: DWORD dwMaxLevel@[???] */
  nMaxPos = -1;
  nSameMaxPos = -1;
  local_18 = 0;
  dwSameMaxLevel = 0;
  iVar3 = 0;
  do {
    while (iVar4 = iVar3, iVar3 = this->m_nMember[iVar4], iVar3 < 1) {
LAB_080e49c3:
      iVar3 = iVar4 + 1;
      if (iVar4 + 1 == 7) goto LAB_080e4a43;
    }
    iVar1 = ::::Player[iVar3].m_nIndex;
    if (iVar1 < 1) goto LAB_080e49c3;
    uVar2 = ::::Player[iVar3].m_dwLeadLevel;
    if (local_18 < uVar2) {
      iVar3 = this->m_nCaptain;
      if (::::Npc[::::Player[iVar3].m_nIndex].m_Camp == 0) {
        nMaxPos = iVar4;
        local_18 = uVar2;
      }
      else {
        if (::::Npc[iVar1].m_Camp == 0) goto LAB_080e49c3;
        nMaxPos = iVar4;
        local_18 = uVar2;
      }
    }
    else {
      iVar3 = this->m_nCaptain;
    }
    if ((::::Npc[iVar1].m_Camp != ::::Npc[::::Player[iVar3].m_nIndex].m_Camp) ||
       (uVar2 <= dwSameMaxLevel)) goto LAB_080e49c3;
    iVar3 = iVar4 + 1;
    nSameMaxPos = iVar4;
    dwSameMaxLevel = uVar2;
  } while (iVar4 + 1 != 7);
LAB_080e4a43:
  if (nSameMaxPos < 0) {
    return nMaxPos;
  }
  return nSameMaxPos;
}

// ============================================================================
// KTeam::CheckIn
// Address : 0x080e4a90  |  Size: 49 bytes
// Symbol  : _ZN5KTeam7CheckInEi
// ============================================================================
/* DWARF original prototype: BOOL CheckIn(KTeam * this, int nPlayerIndex) */

BOOL __thiscall KTeam::CheckIn(KTeam *this,int nPlayerIndex)

{
  int iVar1;
  
  if (0 < nPlayerIndex) {
    if (this->m_nCaptain == nPlayerIndex) {
      return 1;
    }
    iVar1 = 1;
    do {
                    /* Unresolved local var: int i@[???] */
      if (this->m_nMember[iVar1 + -1] == nPlayerIndex) {
        return 1;
      }
      iVar1 = iVar1 + 1;
    } while (iVar1 != 8);
  }
  return 0;
}

// ============================================================================
// KTeam::ReCalcResistEffect
// Address : 0x080e4ad0  |  Size: 5 bytes
// Symbol  : _ZN5KTeam18ReCalcResistEffectEv
// ============================================================================
/* DWARF original prototype: void ReCalcResistEffect(KTeam * this) */

void __thiscall KTeam::ReCalcResistEffect(KTeam *this)

{
  return;
}

// ============================================================================
// KTeam::GetAroundTeammateNum
// Address : 0x080e4ee0  |  Size: 210 bytes
// Symbol  : _ZN5KTeam20GetAroundTeammateNumEi
// ============================================================================
/* DWARF original prototype: int GetAroundTeammateNum(KTeam * this, int nPlayerIdx) */

int __thiscall KTeam::GetAroundTeammateNum(KTeam *this,int nPlayerIdx)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int nDistance@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int nNum@[???]
                       Unresolved local var: int nMinDistance@[???] */
  iVar3 = 0;
  if (0 < nPlayerIdx) {
    if (((this->m_nCaptain == nPlayerIdx) ||
        (iVar1 = KNpcSet::GetDistanceSquare
                           (::::Player[nPlayerIdx].m_nIndex,::::Player[this->m_nCaptain].m_nIndex),
        iVar1 < 0)) || (iVar3 = 1, 0xfffff < iVar1)) {
      iVar3 = 0;
    }
    iVar1 = 1;
    do {
      iVar2 = this->m_nMember[iVar1 + -1];
      if (((0 < iVar2) && (nPlayerIdx != iVar2)) &&
         (iVar2 = KNpcSet::GetDistanceSquare
                            (::::Player[nPlayerIdx].m_nIndex,::::Player[iVar2].m_nIndex), -1 < iVar2
         )) {
        iVar3 = iVar3 + (uint)(iVar2 < 0x100000);
      }
      iVar1 = iVar1 + 1;
    } while (iVar1 != 8);
  }
  return iVar3;
}

// ============================================================================
// KTeam::CalcCaptainPower
// Address : 0x080e4fc0  |  Size: 46 bytes
// Symbol  : _ZN5KTeam16CalcCaptainPowerEv
// ============================================================================
/* DWARF original prototype: int CalcCaptainPower(KTeam * this) */

int __thiscall KTeam::CalcCaptainPower(KTeam *this)

{
  int iVar1;
  
  iVar1 = KTeamLeadExp::GetMemNumFromLevel
                    (&::::PlayerSet.m_cLeadExp,::::Player[this->m_nCaptain].m_dwLeadLevel);
  return iVar1;
}

// ============================================================================
// KTeam::CheckFull
// Address : 0x080e4ff0  |  Size: 57 bytes
// Symbol  : _ZN5KTeam9CheckFullEv
// ============================================================================
/* DWARF original prototype: BOOL CheckFull(KTeam * this) */

BOOL __thiscall KTeam::CheckFull(KTeam *this)

{
  int iVar1;
  int iVar2;
  
  if (this->m_bIsAutoRelease == 0) {
    return 0;
  }
  iVar1 = this->m_nMemNum;
  iVar2 = CalcCaptainPower(this);
  return (uint)(iVar2 <= iVar1);
}

// ============================================================================
// KTeam::AddMember
// Address : 0x080e5030  |  Size: 103 bytes
// Symbol  : _ZN5KTeam9AddMemberEi
// ============================================================================
/* DWARF original prototype: BOOL AddMember(KTeam * this, int nPlayerIndex) */

BOOL __thiscall KTeam::AddMember(KTeam *this,int nPlayerIndex)

{
  BOOL BVar1;
  int iVar2;
  
                    /* Unresolved local var: int n@[???] */
  if ((((this->m_nCaptain < 0) || (0x4af < (uint)nPlayerIndex)) ||
      (BVar1 = CheckAddCondition(this,nPlayerIndex), BVar1 == 0)) ||
     ((BVar1 = CheckFull(this), BVar1 != 0 || (iVar2 = FindFree(this), iVar2 < 0)))) {
    return 0;
  }
  this->m_nMemNum = this->m_nMemNum + 1;
  this->m_nMember[iVar2] = nPlayerIndex;
  return 1;
}

// ============================================================================
// KTeam::SetTeamClose
// Address : 0x080e50a0  |  Size: 304 bytes
// Symbol  : _ZN5KTeam12SetTeamCloseEv
// ============================================================================
/* DWARF original prototype: BOOL SetTeamClose(KTeam * this) */

BOOL __thiscall KTeam::SetTeamClose(KTeam *this)

{
  BOOL BVar1;
  undefined1 local_119;
  undefined2 local_118;
  DWORD local_116;
  undefined1 local_112;
  undefined1 local_11;
  undefined2 local_10;
  undefined1 local_e;
  undefined1 local_d;
  
                    /* Unresolved local var: S2C_TEAM_OPEN_CLOSE sTeamState@[???]
                       Unresolved local var: NPC_SET_MENU_STATE_SYNC sSync@[???] */
  BVar1 = KPlayer::CheckTrading(::::Player + this->m_nCaptain);
  if (BVar1 == 0) {
    this->m_nState = 0;
    local_11 = 0x69;
    local_e = 6;
    local_d = 0;
    local_10 = 4;
    KPlayer::SendData(::::Player + this->m_nCaptain,&local_11,5);
    KPlayerMenuState::SetState
              (&::::Player[this->m_nCaptain].m_cMenuState,this->m_nCaptain,0,(char *)0x0,0,0);
    local_119 = 0x76;
    local_118 = 7;
    local_116 = ::::Npc[::::Player[this->m_nCaptain].m_nIndex].m_dwID;
    local_112 = 0;
    KNpc::SendDataToNearRegion(::::Npc + ::::Player[this->m_nCaptain].m_nIndex,&local_119,8,100,0);
  }
  return (uint)(BVar1 == 0);
}

// ============================================================================
// KTeam::SetTeamOpen
// Address : 0x080e51d0  |  Size: 452 bytes
// Symbol  : _ZN5KTeam11SetTeamOpenEv
// ============================================================================
/* DWARF original prototype: BOOL SetTeamOpen(KTeam * this) */

BOOL __thiscall KTeam::SetTeamOpen(KTeam *this)

{
  int iVar1;
  BOOL BVar2;
  undefined1 local_122;
  undefined2 local_121;
  DWORD local_11f;
  undefined1 local_11b;
  undefined1 local_1a;
  undefined2 local_19;
  undefined2 local_17;
  void *local_15;
  undefined1 local_11;
  undefined2 local_10;
  undefined1 local_e;
  undefined1 local_d;
  
                    /* Unresolved local var: S2C_TEAM_OPEN_CLOSE sTeamState@[???]
                       Unresolved local var: NPC_SET_MENU_STATE_SYNC sSync@[???] */
  BVar2 = KPlayer::CheckTrading(::::Player + this->m_nCaptain);
  if (BVar2 == 0) {
    iVar1 = this->m_nCaptain;
    if (::::Player[iVar1].m_cStall.m_nStallState == 0) {
      if (::::Player[iVar1].m_cTeam.m_nAutoSetCaptainFlag == 0) {
        BVar2 = CheckFull(this);
        if (BVar2 == 0) {
          this->m_nState = 1;
          local_11 = 0x69;
          local_e = 6;
          local_d = 1;
          local_10 = 4;
          KPlayer::SendData(::::Player + this->m_nCaptain,&local_11,5);
          KPlayerMenuState::SetState
                    (&::::Player[this->m_nCaptain].m_cMenuState,this->m_nCaptain,1,(char *)0x0,0,0);
          local_122 = 0x76;
          local_121 = 7;
          local_11f = ::::Npc[::::Player[this->m_nCaptain].m_nIndex].m_dwID;
          local_11b = 1;
          KNpc::SendDataToNearRegion
                    (::::Npc + ::::Player[this->m_nCaptain].m_nIndex,&local_122,8,100,0);
          return 1;
        }
      }
      else {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
        local_15 = (void *)0x0;
        local_1a = 0x86;
        local_17 = 0x28;
        local_19 = 4;
                    /* try { // try from 080e525b to 080e525f has its CatchHandler @ 080e537b */
        KPlayer::SendData(::::Player + iVar1,&local_1a,5);
        if (local_15 != (void *)0x0) {
          operator_delete__(local_15);
          return 0;
        }
      }
    }
  }
  return 0;
}

// ============================================================================
// KTeam::QuitTeam
// Address : 0x080e55d0  |  Size: 526 bytes
// Symbol  : _ZN5KTeam8QuitTeamEv
// ============================================================================
/* DWARF original prototype: BOOL QuitTeam(KTeam * this) */

BOOL __thiscall KTeam::QuitTeam(KTeam *this)

{
  int iVar1;
  BOOL BVar2;
  int iVar3;
  undefined1 local_21;
  ushort local_20;
  undefined2 local_1e;
  void *local_1c;
  undefined1 local_18;
  ushort local_17;
  undefined1 local_15;
  DWORD local_14;
  
                    /* Unresolved local var: S2C_TEAM_LEAVE sLeaveTeam@[???]
                       Unresolved local var: SHOW_MSG_SYNC sMsg@[???]
                       Unresolved local var: int nPlayerIndex@[???] */
  local_18 = 0x69;
  local_15 = 9;
  local_21 = 0x86;
  local_17 = 7;
  local_1c = (void *)0x0;
  local_1e = 2;
  local_20 = 4;
  if (this->m_nMemNum < 1) {
    BVar2 = 0;
    Release(this);
  }
  else {
    iVar3 = this->m_nCaptain;
    if (0 < iVar3) {
                    /* try { // try from 080e5637 to 080e57b3 has its CatchHandler @ 080e57c5 */
      KPlayer::SendData(::::Player + iVar3,&local_21,5);
      KPlayerTeam::Release(&::::Player[iVar3].m_cTeam);
      if ((::::Player[iVar3].m_bDisableTeamChangeCurCamp == 0) &&
         (::::Player[iVar3].m_bUseCurCampCreateTeam == 0)) {
        KNpc::RestoreCurrentCamp(::::Npc + ::::Player[iVar3].m_nIndex);
      }
      local_14 = ::::Npc[::::Player[iVar3].m_nIndex].m_dwID;
      KPlayer::SendData(::::Player + iVar3,&local_18,local_17 + 1);
    }
    iVar3 = 1;
    do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nMemberIndex@[???] */
      iVar1 = this->m_nMember[iVar3 + -1];
      if (0 < iVar1) {
        KPlayer::SendData(::::Player + iVar1,&local_21,local_20 + 1);
        if ((::::Player[iVar1].m_bDisableTeamChangeCurCamp == 0) &&
           (::::Player[iVar1].m_bUseCurCampCreateTeam == 0)) {
          KNpc::RestoreCurrentCamp(::::Npc + ::::Player[iVar1].m_nIndex);
        }
        KPlayerTeam::Release(&::::Player[iVar1].m_cTeam);
        local_14 = ::::Npc[::::Player[iVar1].m_nIndex].m_dwID;
        KPlayer::SendData(::::Player + iVar1,&local_18,local_17 + 1);
      }
      iVar3 = iVar3 + 1;
    } while (iVar3 != 8);
    BVar2 = 1;
    Release(this);
  }
  if (local_1c != (void *)0x0) {
    operator_delete__(local_1c);
  }
  return BVar2;
}

// ============================================================================
// KTeam::AutoChangeCaption
// Address : 0x080e57e0  |  Size: 394 bytes
// Symbol  : _ZN5KTeam17AutoChangeCaptionEv
// ============================================================================
/* DWARF original prototype: BOOL AutoChangeCaption(KTeam * this) */

BOOL __thiscall KTeam::AutoChangeCaption(KTeam *this)

{
  int iVar1;
  int iVar2;
  KNpc *pKVar3;
  KPlayer *pKVar4;
  BOOL BVar5;
  int iVar6;
  undefined1 local_2c;
  ushort local_2b;
  undefined1 local_29;
  DWORD local_28;
  DWORD local_24;
  C2S_APPLY_LEAVE_TEAM local_20;
  C2S_APPLY_LEAVE_TEAM local_18;
  
                    /* Unresolved local var: int nNewCaptainPos@[???]
                       Unresolved local var: int nNewCaptain@[???]
                       Unresolved local var: int nOldCaptain@[???]
                       Unresolved local var: S2C_TEAM_AUTO_CHANGE_CAPTAIN sChange@[???]
                       Unresolved local var: C2S_APPLY_LEAVE_TEAM sApply@[???] */
  BVar5 = 0;
  if (0 < this->m_nCaptain) {
    SetTeamClose(this);
    if (this->m_nMemNum == 0) {
                    /* Unresolved local var: C2S_APPLY_LEAVE_TEAM sApply@[???] */
      local_20.super_tag_STEAM_PROTOCOL_HEAD.super_tagProtocolHeader.field_0 =
           (anon_union_dwarf_1b552)'S';
      local_20.super_tag_STEAM_PROTOCOL_HEAD.btMsgID = '\x06';
      local_20.super_tag_STEAM_PROTOCOL_HEAD.wLength = 7;
      local_20.dwParam = 0;
      KPlayer::LeaveTeam(::::Player + this->m_nCaptain,&local_20);
      return 1;
    }
    iVar6 = AutoFindNewCaption(this);
    pKVar3 = ::::Npc;
    if (iVar6 < 0) {
      QuitTeam(this);
      BVar5 = 0;
    }
    else {
      iVar1 = this->m_nMember[iVar6];
      iVar2 = this->m_nCaptain;
      local_2b = 0xb;
      this->m_nCaptain = iVar1;
      this->m_nMember[iVar6] = iVar2;
      pKVar4 = ::::Player;
      ::::Player[iVar2].m_cTeam.m_nFigure = 1;
      pKVar4[iVar1].m_cTeam.m_nAutoSetCaptainFlag = 1;
      pKVar4[iVar1].m_cTeam.m_nFigure = 0;
      local_2c = 0x69;
      local_29 = 0xd;
      local_28 = pKVar3[pKVar4[iVar1].m_nIndex].m_dwID;
      local_24 = pKVar3[pKVar4[iVar2].m_nIndex].m_dwID;
      iVar6 = 0;
      KPlayer::SendData(pKVar4 + iVar1,&local_2c,0xc);
      do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nMemberIndex@[???] */
        if (0 < this->m_nMember[iVar6]) {
          KPlayer::SendData(::::Player + this->m_nMember[iVar6],&local_2c,local_2b + 1);
        }
        iVar6 = iVar6 + 1;
      } while (iVar6 != 7);
      local_18.super_tag_STEAM_PROTOCOL_HEAD.super_tagProtocolHeader.field_0 =
           (anon_union_dwarf_1b552)'S';
      local_18.super_tag_STEAM_PROTOCOL_HEAD.wLength = 7;
      local_18.super_tag_STEAM_PROTOCOL_HEAD.btMsgID = '\x06';
      local_18.dwParam = 0;
      KPlayer::LeaveTeam(::::Player + iVar2,&local_18);
      BVar5 = 1;
    }
  }
  return BVar5;
}

// ============================================================================
// KTeam::BuildATeam
// Address : 0x080e5970  |  Size: 1493 bytes
// Symbol  : _ZN5KTeam10BuildATeamEPiiii
// ============================================================================
int KTeam::BuildATeam(int *pPlayerIndex,int nMemberCount,int nCamp,BOOL bForbitAction)

{
  BOOL BVar1;
  KNpc *pKVar2;
  KPlayer *pKVar3;
  int iVar4;
  int iVar5;
  undefined1 *puVar6;
  char *pcVar7;
  int local_1ac;
  int local_1a8;
  int local_1a4;
  int local_1a0;
  int *local_19c;
  int local_198;
  int local_194;
  undefined1 local_188;
  ushort local_187;
  undefined1 local_185;
  undefined1 local_184;
  DWORD local_183 [6];
  undefined1 local_168 [5];
  char local_163 [256];
  int local_63;
  DWORD local_5f;
  undefined1 local_5b;
  undefined1 local_5a [7];
  undefined1 local_53;
  ushort local_52;
  undefined1 local_50;
  undefined1 local_4f;
  DWORD local_4e;
  char local_4a [32];
  undefined1 local_2a;
  undefined2 local_29;
  undefined2 local_27;
  void *local_25;
  undefined1 local_21;
  undefined2 local_20;
  undefined1 local_1e;
  int local_1d;
  undefined1 local_19;
  C2S_APPLY_LEAVE_TEAM local_18;
  
                    /* Unresolved local var: DWORD dwTeamId@[???]
                       Unresolved local var: int nTeamMemberCount@[???]
                       Unresolved local var: int nMasterPlayerIndex@[???]
                       Unresolved local var: int i@[???] */
  if ((((pPlayerIndex == (int *)0x0) || (nMemberCount == 0)) || (iVar4 = *pPlayerIndex, iVar4 < 1))
     || (nMemberCount < 1)) {
                    /* Unresolved local var: int nNpcIndex@[???]
                       Unresolved local var: S2C_TEAM_SELF_INFO sSelfInfo@[???] */
    local_194 = 0;
  }
  else {
    local_1a4 = 0;
    local_1ac = 0;
    local_1a8 = 0;
    local_198 = 0;
    do {
      pKVar3 = ::::Player + iVar4;
      KPlayer::LeaveTeam(pKVar3,&local_18);
      if (local_198 == 0) {
                    /* Unresolved local var: int nPlayerIndex@[???]
                       Unresolved local var: KPlayer * pPlayer@[???]
                       Unresolved local var: C2S_APPLY_LEAVE_TEAM sLeaveTeam@[???] */
        local_1ac = KTeamSet::CreateTeam(&::::g_TeamSet,iVar4);
                    /* Unresolved local var: S2C_TEAM_CREATE_TEAM_SUCCESS sCreateSuccess@[???] */
        ::::g_Team[local_1ac].m_bIsAutoRelease = bForbitAction;
        (pKVar3->m_cTeam).m_nID = local_1ac;
        (pKVar3->m_cTeam).m_nFlag = 1;
        (pKVar3->m_cTeam).m_nFigure = 0;
        (pKVar3->m_cTeam).m_nApplyCaptainID = 0;
        KNpc::SetCurrentCamp(::::Npc + pKVar3->m_nIndex,nCamp);
        if ((pKVar3->m_cMenuState).m_nState == 2) {
          KPlayerMenuState::SetState(&pKVar3->m_cMenuState,iVar4,0,(char *)0x0,0,0);
        }
        local_1a8 = local_1a8 + 1;
        local_19 = (undefined1)nCamp;
        local_21 = 0x69;
        local_1e = 4;
        local_20 = 8;
        local_1d = local_1ac;
        KPlayer::SendData(::::Player + iVar4,&local_21,9);
        SetTeamOpen(::::g_Team + local_1ac);
        (pKVar3->m_cTeam).m_nAutoSetCaptainFlag = 0;
        local_1a4 = iVar4;
      }
      else {
        BVar1 = AddMember(::::g_Team + local_1ac,iVar4);
        if (BVar1 != 0) {
          if (6 < ::::g_Team[local_1ac].m_nMemNum) {
            SetTeamClose(::::g_Team + local_1ac);
          }
          local_1a8 = local_1a8 + 1;
          KPlayerTeam::Release(&::::Player[iVar4].m_cTeam);
          pKVar3 = ::::Player;
          ::::Player[iVar4].m_cTeam.m_nFlag = 1;
          pKVar3[iVar4].m_cTeam.m_nFigure = 1;
          pKVar3[iVar4].m_cTeam.m_nID = local_1ac;
          KNpc::SetCurrentCamp(::::Npc + pKVar3[iVar4].m_nIndex,nCamp);
        }
      }
      local_198 = local_198 + 1;
    } while ((local_198 != nMemberCount) && (iVar4 = pPlayerIndex[local_198], 0 < iVar4));
    local_194 = local_1a8;
    if (0 < local_1a8) {
      memset(local_163,0,0x100);
      local_188 = 0x69;
      local_63 = local_1ac;
      local_185 = 2;
      local_5f = ::::Player[local_1a4].m_dwLeadExp;
      local_187 = 0x134;
      local_184 = (undefined1)::::g_Team[local_1ac].m_nState;
      KPlayerTeam::SetCanTeamFlag(&::::Player[local_1a4].m_cTeam,local_1a4,bForbitAction,0);
      pKVar2 = ::::Npc + ::::Player[local_1a4].m_nIndex;
      local_183[0] = pKVar2->m_dwID;
      local_5b = (undefined1)pKVar2->m_Level;
      strcpy(local_163,pKVar2->Name);
      iVar4 = 0;
      puVar6 = local_168;
      do {
        while (-1 < ::::g_Team[local_1ac].m_nMember[iVar4]) {
          iVar5 = iVar4 + 1;
          pKVar2 = ::::Npc + ::::Player[::::g_Team[local_1ac].m_nMember[iVar4]].m_nIndex;
          local_183[iVar5] = pKVar2->m_dwID;
          local_5a[iVar4] = (char)pKVar2->m_Level;
          strcpy(puVar6 + 0x25,pKVar2->Name);
          iVar4 = iVar5;
          puVar6 = puVar6 + 0x20;
          if (6 < iVar5) goto LAB_080e5d37;
        }
        iVar5 = iVar4 + 1;
        local_183[iVar5] = 0;
        local_5a[iVar4] = 0;
        iVar4 = iVar5;
        puVar6 = puVar6 + 0x20;
      } while (iVar5 < 7);
LAB_080e5d37:
      local_1a0 = 0;
      local_19c = ::::g_Team[local_1ac].m_nMember;
      do {
        iVar4 = *local_19c;
        if (-1 < iVar4) {
                    /* Unresolved local var: int nTeamPlayerIndex@[???]
                       Unresolved local var: SHOW_MSG_SYNC sMsg@[???]
                       Unresolved local var: S2C_TEAM_ADD_MEMBER sAddMem@[???] */
          KPlayer::SendData(::::Player + iVar4,&local_188,local_187 + 1);
          local_2a = 0x86;
          local_27 = 5;
          local_29 = 8;
          local_25 = (void *)0x0;
                    /* try { // try from 080e5dd5 to 080e5eab has its CatchHandler @ 080e5f2c */
          KPlayer::SendData(::::Player + iVar4,&local_2a,9);
          pKVar2 = ::::Npc;
          local_53 = 0x69;
          pcVar7 = local_4a;
          for (iVar5 = 8; iVar5 != 0; iVar5 = iVar5 + -1) {
            pcVar7[0] = '\0';
            pcVar7[1] = '\0';
            pcVar7[2] = '\0';
            pcVar7[3] = '\0';
            pcVar7 = pcVar7 + 4;
          }
          local_50 = 8;
          local_52 = 0x28;
          pcVar7 = local_4a;
          for (iVar5 = 8; iVar5 != 0; iVar5 = iVar5 + -1) {
            pcVar7[0] = '\0';
            pcVar7[1] = '\0';
            pcVar7[2] = '\0';
            pcVar7[3] = '\0';
            pcVar7 = pcVar7 + 4;
          }
          local_4e = pKVar2[::::Player[iVar4].m_nIndex].m_dwID;
          local_4f = (undefined1)pKVar2[::::Player[iVar4].m_nIndex].m_Level;
          strcpy(local_4a,pKVar2[::::Player[iVar4].m_nIndex].Name);
          KPlayer::SendData(::::Player + local_1a4,&local_53,local_52 + 1);
          KPlayerTeam::SetCanTeamFlag(&::::Player[iVar4].m_cTeam,local_1a4,bForbitAction,0);
          if (local_25 != (void *)0x0) {
            operator_delete__(local_25);
          }
          local_25 = (void *)0x0;
        }
        local_1a0 = local_1a0 + 1;
        local_19c = local_19c + 1;
      } while (local_1a0 != 7);
    }
  }
  return local_194;
}

// ============================================================================
// KTeam::DeleteMember
// Address : 0x080e5f50  |  Size: 841 bytes
// Symbol  : _ZN5KTeam12DeleteMemberEi
// ============================================================================
/* DWARF original prototype: BOOL DeleteMember(KTeam * this, int nPlayerIndex) */

BOOL __thiscall KTeam::DeleteMember(KTeam *this,int nPlayerIndex)

{
  int iVar1;
  int iVar2;
  undefined1 local_21;
  ushort local_20;
  undefined2 local_1e;
  void *local_1c;
  undefined1 local_18;
  ushort local_17;
  undefined1 local_15;
  DWORD local_14;
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: S2C_TEAM_LEAVE sLeaveTeam@[???] */
  local_18 = 0x69;
  local_15 = 9;
  local_17 = 7;
  if (this->m_nCaptain == nPlayerIndex) {
    if ((this->m_bIsAutoRelease == 0) && (0 < this->m_nMemNum)) {
      AutoChangeCaption(this);
      return 1;
    }
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
    local_1c = (void *)0x0;
    local_21 = 0x86;
    local_1e = 2;
    local_20 = 4;
                    /* try { // try from 080e60db to 080e61e6 has its CatchHandler @ 080e6280 */
    KPlayer::SendData(::::Player + nPlayerIndex,&local_21,5);
    KPlayerTeam::Release(&::::Player[nPlayerIndex].m_cTeam);
    if ((::::Player[nPlayerIndex].m_bDisableTeamChangeCurCamp == 0) &&
       (::::Player[nPlayerIndex].m_bUseCurCampCreateTeam == 0)) {
                    /* try { // try from 080e6259 to 080e627a has its CatchHandler @ 080e6280 */
      KNpc::RestoreCurrentCamp(::::Npc + ::::Player[nPlayerIndex].m_nIndex);
    }
    local_14 = ::::Npc[::::Player[nPlayerIndex].m_nIndex].m_dwID;
    KPlayer::SendData(::::Player + nPlayerIndex,&local_18,local_17 + 1);
    iVar2 = 1;
    do {
                    /* Unresolved local var: int nMemberIndex@[???] */
      iVar1 = this->m_nMember[iVar2 + -1];
      if (0 < iVar1) {
        KPlayer::SendData(::::Player + iVar1,&local_21,local_20 + 1);
        if ((::::Player[iVar1].m_bDisableTeamChangeCurCamp == 0) &&
           (::::Player[iVar1].m_bUseCurCampCreateTeam == 0)) {
          KNpc::RestoreCurrentCamp(::::Npc + ::::Player[iVar1].m_nIndex);
        }
        KPlayerTeam::Release(&::::Player[iVar1].m_cTeam);
        local_14 = ::::Npc[::::Player[iVar1].m_nIndex].m_dwID;
        KPlayer::SendData(::::Player + iVar1,&local_18,local_17 + 1);
      }
      iVar2 = iVar2 + 1;
    } while (iVar2 != 8);
    Release(this);
    if (local_1c != (void *)0x0) {
      operator_delete__(local_1c);
      return 1;
    }
  }
  else {
    iVar2 = 1;
    KPlayerTeam::Release(&::::Player[nPlayerIndex].m_cTeam);
    local_14 = ::::Npc[::::Player[nPlayerIndex].m_nIndex].m_dwID;
    KPlayer::SendData(::::Player + this->m_nCaptain,&local_18,local_17 + 1);
    do {
      while (iVar1 = this->m_nMember[iVar2 + -1], iVar1 != nPlayerIndex) {
                    /* Unresolved local var: int nMemberIndex@[???] */
        if (0 < iVar1) {
          KPlayer::SendData(::::Player + iVar1,&local_18,local_17 + 1);
        }
        iVar2 = iVar2 + 1;
        if (iVar2 == 8) {
          return 1;
        }
      }
      if ((::::Player[nPlayerIndex].m_bDisableTeamChangeCurCamp == 0) &&
         (::::Player[nPlayerIndex].m_bUseCurCampCreateTeam == 0)) {
        KNpc::RestoreCurrentCamp(::::Npc + ::::Player[nPlayerIndex].m_nIndex);
      }
      this->m_nMember[iVar2 + -1] = -1;
      iVar2 = iVar2 + 1;
      this->m_nMemNum = this->m_nMemNum + -1;
      KPlayer::SendData(::::Player + nPlayerIndex,&local_18,local_17 + 1);
    } while (iVar2 != 8);
  }
  return 1;
}
