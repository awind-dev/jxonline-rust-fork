/*
 * KPlayerPK
 * Co PK, diem PK, cuu sat, ty thi (toan bo 18 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_e1fcac02c4d10836d2e079b98a5d097b32514eb3bfdabc9b1a3835784d020a85)
 * Functions: 18/18 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080da540  (  90 bytes)  KPlayerPK::Init  [ok]
// 0x080da5a0  (  11 bytes)  KPlayerPK::GetEnmityPKState  [ok]
// 0x080da5b0  (  11 bytes)  KPlayerPK::GetEnmityPKAim  [ok]
// 0x080da5c0  (  11 bytes)  KPlayerPK::GetExercisePKAim  [ok]
// 0x080da5d0  (  11 bytes)  KPlayerPK::GetPKValue  [ok]
// 0x080da5e0  ( 200 bytes)  KPlayerPK::ExercisePKClose  [ok]
// 0x080da6b0  ( 237 bytes)  KPlayerPK::EnmityPKClose  [ok]
// 0x080da7a0  (  31 bytes)  KPlayerPK::CloseAll  [ok]
// 0x080da7c0  ( 269 bytes)  KPlayerPK::EnmityPKCountDown  [ok]
// 0x080da8d0  ( 486 bytes)  KPlayerPK::ExercisePKOpen  [ok]
// 0x080daac0  (  76 bytes)  KPlayerPK::Active  [ok]
// 0x080dab10  (  67 bytes)  KPlayerPK::KPlayerPK  [ok]
// 0x080dab60  (  67 bytes)  KPlayerPK::KPlayerPK  [ok]
// 0x080dabb0  ( 200 bytes)  KPlayerPK::CheckLockPK  [ok]
// 0x080dac80  ( 105 bytes)  KPlayerPK::SetPKValue  [ok]
// 0x080dacf0  ( 105 bytes)  KPlayerPK::AddPKValue  [ok]
// 0x080dad60  ( 376 bytes)  KPlayerPK::SetNormalPKState  [ok]
// 0x080daee0  (1122 bytes)  KPlayerPK::EnmityPKOpen  [ok]

// ============================================================================
// KPlayerPK::Init
// Address : 0x080da540  |  Size: 90 bytes
// Symbol  : _ZN9KPlayerPK4InitEi
// ============================================================================
/* DWARF original prototype: void Init(KPlayerPK * this, int nPlayerIdx) */

void __thiscall KPlayerPK::Init(KPlayerPK *this,int nPlayerIdx)

{
  this->m_nNormalPKFlag = emNORMALPKSTAT_EXERCISE;
  this->m_nPlayerIndex = nPlayerIdx;
  this->m_nNormalPKTime = 0;
  this->m_nEnmityPKState = 0;
  this->m_nEnmityPKAim = 0;
  this->m_nEnmityPKTime = 0;
  this->m_bIsEnmityPKLauncher = 0;
  this->m_nExercisePKFlag = 0;
  this->m_nExercisePKAim = 0;
  this->m_nPKValue = 0;
  this->m_bForbidClientChangePKFlag = 0;
  this->m_bForbidEnmityFlag = 0;
  return;
}

// ============================================================================
// KPlayerPK::GetEnmityPKState
// Address : 0x080da5a0  |  Size: 11 bytes
// Symbol  : _ZN9KPlayerPK16GetEnmityPKStateEv
// ============================================================================
/* DWARF original prototype: int GetEnmityPKState(KPlayerPK * this) */

int __thiscall KPlayerPK::GetEnmityPKState(KPlayerPK *this)

{
  return this->m_nEnmityPKState;
}

// ============================================================================
// KPlayerPK::GetEnmityPKAim
// Address : 0x080da5b0  |  Size: 11 bytes
// Symbol  : _ZN9KPlayerPK14GetEnmityPKAimEv
// ============================================================================
/* DWARF original prototype: int GetEnmityPKAim(KPlayerPK * this) */

int __thiscall KPlayerPK::GetEnmityPKAim(KPlayerPK *this)

{
  return this->m_nEnmityPKAim;
}

// ============================================================================
// KPlayerPK::GetExercisePKAim
// Address : 0x080da5c0  |  Size: 11 bytes
// Symbol  : _ZN9KPlayerPK16GetExercisePKAimEv
// ============================================================================
/* DWARF original prototype: int GetExercisePKAim(KPlayerPK * this) */

int __thiscall KPlayerPK::GetExercisePKAim(KPlayerPK *this)

{
  return this->m_nExercisePKAim;
}

// ============================================================================
// KPlayerPK::GetPKValue
// Address : 0x080da5d0  |  Size: 11 bytes
// Symbol  : _ZN9KPlayerPK10GetPKValueEv
// ============================================================================
/* DWARF original prototype: int GetPKValue(KPlayerPK * this) */

int __thiscall KPlayerPK::GetPKValue(KPlayerPK *this)

{
  return this->m_nPKValue;
}

// ============================================================================
// KPlayerPK::ExercisePKClose
// Address : 0x080da5e0  |  Size: 200 bytes
// Symbol  : _ZN9KPlayerPK15ExercisePKCloseEv
// ============================================================================
/* DWARF original prototype: void ExercisePKClose(KPlayerPK * this) */

void __thiscall KPlayerPK::ExercisePKClose(KPlayerPK *this)

{
  int iVar1;
  KPlayer *pKVar2;
  undefined1 local_34;
  ushort local_33;
  undefined1 local_31;
  undefined4 local_30;
  
                    /* Unresolved local var: PK_EXERCISE_STATE_SYNC sState@[???] */
  if (this->m_nExercisePKFlag == 0) {
    return;
  }
  local_34 = 0x92;
  local_31 = 0;
  local_30 = 0;
  local_33 = 7;
  KPlayer::SendData(::::Player + this->m_nPlayerIndex,&local_34,8);
  if (this->m_nExercisePKAim - 1U < 0x4af) {
    KPlayer::SendData(::::Player + this->m_nExercisePKAim,&local_34,local_33 + 1);
    pKVar2 = ::::Player;
    iVar1 = this->m_nExercisePKAim;
    ::::Player[iVar1].m_cPK.m_nExercisePKFlag = 0;
    pKVar2[iVar1].m_cPK.m_nExercisePKAim = 0;
  }
  this->m_nExercisePKFlag = 0;
  this->m_nExercisePKAim = 0;
  return;
}

// ============================================================================
// KPlayerPK::EnmityPKClose
// Address : 0x080da6b0  |  Size: 237 bytes
// Symbol  : _ZN9KPlayerPK13EnmityPKCloseEv
// ============================================================================
/* DWARF original prototype: void EnmityPKClose(KPlayerPK * this) */

void __thiscall KPlayerPK::EnmityPKClose(KPlayerPK *this)

{
  int iVar1;
  KPlayer *pKVar2;
  undefined1 local_34;
  ushort local_33;
  undefined1 local_31;
  undefined4 local_30;
  
                    /* Unresolved local var: PK_ENMITY_STATE_SYNC sState@[???] */
  if (this->m_nEnmityPKState == 0) {
    return;
  }
  local_34 = 0x91;
  local_31 = 0;
  local_30 = 0;
  local_33 = 7;
  KPlayer::SendData(::::Player + this->m_nPlayerIndex,&local_34,8);
  if (this->m_nEnmityPKAim - 1U < 0x4af) {
    KPlayer::SendData(::::Player + this->m_nEnmityPKAim,&local_34,local_33 + 1);
    pKVar2 = ::::Player;
    iVar1 = this->m_nEnmityPKAim;
    ::::Player[iVar1].m_cPK.m_nEnmityPKState = 0;
    pKVar2[iVar1].m_cPK.m_nEnmityPKAim = 0;
    pKVar2[this->m_nEnmityPKAim].m_cPK.m_nEnmityPKTime = 0;
  }
  this->m_nEnmityPKState = 0;
  this->m_nEnmityPKAim = 0;
  this->m_nEnmityPKTime = 0;
  this->m_bIsEnmityPKLauncher = 0;
  return;
}

// ============================================================================
// KPlayerPK::CloseAll
// Address : 0x080da7a0  |  Size: 31 bytes
// Symbol  : _ZN9KPlayerPK8CloseAllEv
// ============================================================================
/* DWARF original prototype: void CloseAll(KPlayerPK * this) */

void __thiscall KPlayerPK::CloseAll(KPlayerPK *this)

{
  ExercisePKClose(this);
  EnmityPKClose(this);
  return;
}

// ============================================================================
// KPlayerPK::EnmityPKCountDown
// Address : 0x080da7c0  |  Size: 269 bytes
// Symbol  : _ZN9KPlayerPK17EnmityPKCountDownEv
// ============================================================================
/* DWARF original prototype: void EnmityPKCountDown(KPlayerPK * this) */

void __thiscall KPlayerPK::EnmityPKCountDown(KPlayerPK *this)

{
  char *pcVar1;
  KPlayer *pKVar2;
  int iVar3;
  uint *puVar4;
  uint *puVar5;
  uint uVar6;
  uint uVar7;
  undefined1 local_34;
  undefined2 local_33;
  undefined1 local_31;
  DWORD local_30;
  uint local_2c [8];
  
  if (this->m_nEnmityPKState == 1) {
                    /* Unresolved local var: PK_ENMITY_STATE_SYNC sState@[???] */
    iVar3 = this->m_nEnmityPKTime + -1;
    this->m_nEnmityPKTime = iVar3;
    pKVar2 = ::::Player;
    if (iVar3 < 1) {
      this->m_nEnmityPKTime = 0x2a30;
      this->m_nEnmityPKState = 2;
      if (0 < pKVar2[this->m_nEnmityPKAim].m_nIndex) {
        local_34 = 0x91;
        local_31 = 2;
        iVar3 = pKVar2[this->m_nEnmityPKAim].m_nIndex;
        local_30 = ::::Npc[iVar3].m_dwID;
        strcpy((char *)local_2c,::::Npc[iVar3].Name);
        puVar5 = local_2c;
        do {
          puVar4 = puVar5;
          puVar5 = puVar4 + 1;
          uVar6 = *puVar4 + 0xfefefeff & ~*puVar4;
          uVar7 = uVar6 & 0x80808080;
        } while (uVar7 == 0);
        if ((uVar6 & 0x8080) == 0) {
          uVar7 = uVar7 >> 0x10;
          puVar5 = (uint *)((int)puVar4 + 6);
        }
        pcVar1 = (char *)((int)puVar5 + (-(int)local_2c - (uint)CARRY1((byte)uVar7,(byte)uVar7)) + 4
                         );
        local_33 = SUB42(pcVar1,0);
        KPlayer::SendData(::::Player + this->m_nPlayerIndex,&local_34,((uint)pcVar1 & 0xffff) + 1);
      }
    }
  }
  else if ((this->m_nEnmityPKState == 2) &&
          (iVar3 = this->m_nEnmityPKTime + -1, this->m_nEnmityPKTime = iVar3, iVar3 < 1)) {
    this->m_nEnmityPKTime = 0;
    ExercisePKClose(this);
  }
  return;
}

// ============================================================================
// KPlayerPK::ExercisePKOpen
// Address : 0x080da8d0  |  Size: 486 bytes
// Symbol  : _ZN9KPlayerPK14ExercisePKOpenEi
// ============================================================================
/* DWARF original prototype: BOOL ExercisePKOpen(KPlayerPK * this, int nAim) */

BOOL __thiscall KPlayerPK::ExercisePKOpen(KPlayerPK *this,int nAim)

{
  char *pcVar1;
  int iVar2;
  KNpc *pKVar3;
  KPlayer *pKVar4;
  uint *puVar5;
  uint *puVar6;
  uint uVar7;
  uint uVar8;
  undefined1 local_38;
  undefined2 local_37;
  undefined1 local_35;
  DWORD local_34;
  uint local_30 [8];
  
                    /* Unresolved local var: PK_EXERCISE_STATE_SYNC sState@[???] */
  if (((::::Npc[::::Player[this->m_nPlayerIndex].m_nIndex].m_Camp != 0) &&
      (this->m_nExercisePKFlag != 1)) && (nAim - 1U < 0x4af)) {
    if ((0 < ::::Player[nAim].m_nIndex) && (::::Npc[::::Player[nAim].m_nIndex].m_Camp != 0)) {
      EnmityPKClose(this);
      EnmityPKClose(&::::Player[nAim].m_cPK);
      pKVar4 = ::::Player;
      iVar2 = this->m_nPlayerIndex;
      this->m_nExercisePKAim = nAim;
      pKVar3 = ::::Npc;
      this->m_nExercisePKFlag = 1;
      pKVar4[nAim].m_cPK.m_nExercisePKAim = iVar2;
      pKVar4[nAim].m_cPK.m_nExercisePKFlag = 1;
      local_38 = 0x92;
      local_35 = 1;
      local_34 = pKVar3[pKVar4[iVar2].m_nIndex].m_dwID;
      strcpy((char *)local_30,pKVar3[pKVar4[iVar2].m_nIndex].Name);
      puVar5 = local_30;
      do {
        puVar6 = puVar5;
        puVar5 = puVar6 + 1;
        uVar7 = *puVar6 + 0xfefefeff & ~*puVar6;
        uVar8 = uVar7 & 0x80808080;
      } while (uVar8 == 0);
      if ((uVar7 & 0x8080) == 0) {
        uVar8 = uVar8 >> 0x10;
        puVar5 = (uint *)((int)puVar6 + 6);
      }
      pcVar1 = (char *)((int)puVar5 + (-(int)local_30 - (uint)CARRY1((byte)uVar8,(byte)uVar8)) + 4);
      local_37 = SUB42(pcVar1,0);
      KPlayer::SendData(::::Player + nAim,&local_38,((uint)pcVar1 & 0xffff) + 1);
      local_34 = ::::Npc[::::Player[nAim].m_nIndex].m_dwID;
      strcpy((char *)local_30,::::Npc[::::Player[nAim].m_nIndex].Name);
      puVar5 = local_30;
      do {
        puVar6 = puVar5;
        puVar5 = puVar6 + 1;
        uVar7 = *puVar6 + 0xfefefeff & ~*puVar6;
        uVar8 = uVar7 & 0x80808080;
      } while (uVar8 == 0);
      if ((uVar7 & 0x8080) == 0) {
        uVar8 = uVar8 >> 0x10;
        puVar5 = (uint *)((int)puVar6 + 6);
      }
      pcVar1 = (char *)((int)puVar5 + (-(int)local_30 - (uint)CARRY1((byte)uVar8,(byte)uVar8)) + 4);
      local_37 = SUB42(pcVar1,0);
      KPlayer::SendData(::::Player + this->m_nPlayerIndex,&local_38,((uint)pcVar1 & 0xffff) + 1);
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KPlayerPK::Active
// Address : 0x080daac0  |  Size: 76 bytes
// Symbol  : _ZN9KPlayerPK6ActiveEv
// ============================================================================
/* DWARF original prototype: void Active(KPlayerPK * this) */

void __thiscall KPlayerPK::Active(KPlayerPK *this)

{
  int iVar1;
  
  iVar1 = (this->m_PKReduceState).nTime;
  this->m_nNormalPKTime = this->m_nNormalPKTime + 1;
  if ((iVar1 == 0) || (iVar1 = iVar1 + -1, (this->m_PKReduceState).nTime = iVar1, 0 < iVar1)) {
    EnmityPKCountDown(this);
    return;
  }
  (this->m_PKReduceState).nMagicAttrib = 0;
  (this->m_PKReduceState).nValue[0] = 0;
  (this->m_PKReduceState).nValue[1] = 0;
  (this->m_PKReduceState).nTime = 0;
  EnmityPKCountDown(this);
  return;
}

// ============================================================================
// KPlayerPK::KPlayerPK
// Address : 0x080dab10  |  Size: 67 bytes
// Symbol  : _ZN9KPlayerPKC1Ev
// ============================================================================
/* DWARF original prototype: void KPlayerPK(KPlayerPK * this) */

void __thiscall KPlayerPK::KPlayerPK(KPlayerPK *this)

{
  this->m_nPlayerIndex = 0;
  this->m_nNormalPKTime = 0;
  this->m_bForbidClientChangePKFlag = 0;
  this->m_bForbidEnmityFlag = 0;
  (this->m_PKReduceState).nMagicAttrib = 0;
  (this->m_PKReduceState).nValue[0] = 0;
  (this->m_PKReduceState).nValue[1] = 0;
  (this->m_PKReduceState).nTime = 0;
  return;
}

// ============================================================================
// KPlayerPK::KPlayerPK
// Address : 0x080dab60  |  Size: 67 bytes
// Symbol  : _ZN9KPlayerPKC2Ev
// ============================================================================
/* DWARF original prototype: void KPlayerPK(KPlayerPK * this) */

void __thiscall KPlayerPK::KPlayerPK(KPlayerPK *this)

{
  this->m_nPlayerIndex = 0;
  this->m_nNormalPKTime = 0;
  this->m_bForbidClientChangePKFlag = 0;
  this->m_bForbidEnmityFlag = 0;
  (this->m_PKReduceState).nMagicAttrib = 0;
  (this->m_PKReduceState).nValue[0] = 0;
  (this->m_PKReduceState).nValue[1] = 0;
  (this->m_PKReduceState).nTime = 0;
  return;
}

// ============================================================================
// KPlayerPK::CheckLockPK
// Address : 0x080dabb0  |  Size: 200 bytes
// Symbol  : _ZN9KPlayerPK11CheckLockPKEi
// ============================================================================
/* DWARF original prototype: BOOL CheckLockPK(KPlayerPK * this, BOOL bClear) */

BOOL __thiscall KPlayerPK::CheckLockPK(KPlayerPK *this,BOOL bClear)

{
  KPlayer *this_00;
  undefined1 local_15;
  undefined2 local_14;
  undefined2 local_12;
  int local_10;
  
                    /* Unresolved local var: KPlayer * pPlayer@[???] */
  if (((this->m_nPKValue < 3) ||
      (this_00 = ::::Player + this->m_nPlayerIndex, (this_00->m_ItemList).m_nSetPassword == 0)) ||
     ((this_00->m_ItemList).m_nLockFlag == 0)) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
    return 0;
  }
  if (bClear != 0) {
    SetNormalPKState(this,emNORMALPKSTAT_EXERCISE,1);
    EnmityPKClose(this);
  }
  local_15 = 0x86;
  local_10 = this->m_nPKValue;
  local_12 = 0x2b;
  local_14 = 8;
                    /* try { // try from 080dac29 to 080dac2d has its CatchHandler @ 080dac5f */
  KPlayer::SendData(this_00,&local_15,9);
  return 1;
}

// ============================================================================
// KPlayerPK::SetPKValue
// Address : 0x080dac80  |  Size: 105 bytes
// Symbol  : _ZN9KPlayerPK10SetPKValueEi
// ============================================================================
/* DWARF original prototype: void SetPKValue(KPlayerPK * this, int nValue) */

void __thiscall KPlayerPK::SetPKValue(KPlayerPK *this,int nValue)

{
  uint uVar1;
  undefined1 local_d;
  int local_c;
  
                    /* Unresolved local var: KPlayer * pPlayer@[???]
                       Unresolved local var: PK_VALUE_SYNC sValue@[???] */
  uVar1 = ~(nValue >> 0x1f) & nValue;
  this->m_nPKValue = uVar1;
  if (10 < (int)uVar1) {
    this->m_nPKValue = 10;
  }
  CheckLockPK(this,1);
  local_d = 0x93;
  local_c = this->m_nPKValue;
  KPlayer::SendData(::::Player + this->m_nPlayerIndex,&local_d,5);
  return;
}

// ============================================================================
// KPlayerPK::AddPKValue
// Address : 0x080dacf0  |  Size: 105 bytes
// Symbol  : _ZN9KPlayerPK10AddPKValueEi
// ============================================================================
/* DWARF original prototype: void AddPKValue(KPlayerPK * this, int nAdd) */

void __thiscall KPlayerPK::AddPKValue(KPlayerPK *this,int nAdd)

{
  int iVar1;
  UINT UVar2;
  
  if (((0 < nAdd) && (iVar1 = (this->m_PKReduceState).nValue[0], 0 < iVar1)) &&
     (UVar2 = g_Random(100), (int)UVar2 < iVar1)) {
    return;
  }
  SetPKValue(this,nAdd + this->m_nPKValue);
  if (this->m_nPKValue < 10) {
    ::::Player[this->m_nPlayerIndex].m_bDeathPunish_PK10 = 0;
  }
  return;
}

// ============================================================================
// KPlayerPK::SetNormalPKState
// Address : 0x080dad60  |  Size: 376 bytes
// Symbol  : _ZN9KPlayerPK16SetNormalPKStateE17KE_NORMALPKSTATUSi
// ============================================================================
/* DWARF original prototype: void SetNormalPKState(KPlayerPK * this, KE_NORMALPKSTATUS nFlag, BOOL
   bForce) */

void __thiscall KPlayerPK::SetNormalPKState(KPlayerPK *this,KE_NORMALPKSTATUS nFlag,BOOL bForce)

{
  BOOL BVar1;
  undefined1 local_13;
  undefined2 local_12;
  undefined2 local_10;
  void *local_e;
  undefined1 local_a;
  undefined1 local_9;
  
                    /* Unresolved local var: PK_NORMAL_FLAG_SYNC sFlag@[???] */
  if ((bForce != 0) || (this->m_bForbidClientChangePKFlag == 0)) {
    if (nFlag == emNORMALPKSTAT_FIGHT) {
                    /* Unresolved local var: KPlayer * pPlayer@[???] */
      if ((bForce == 0) && (BVar1 = CheckLockPK(this,1), BVar1 != 0)) {
        return;
      }
      if (this->m_nNormalPKFlag == emNORMALPKSTAT_EXERCISE) {
        this->m_nNormalPKTime = 0;
      }
      this->m_nNormalPKFlag = emNORMALPKSTAT_FIGHT;
    }
    else if (nFlag == emNORMALPKSTAT_BUTCHER) {
                    /* Unresolved local var: KPlayer * pPlayer@[???] */
      if ((bForce == 0) && (BVar1 = CheckLockPK(this,1), BVar1 != 0)) {
        return;
      }
      if (this->m_nNormalPKFlag == emNORMALPKSTAT_EXERCISE) {
        this->m_nNormalPKTime = 0;
      }
      this->m_nNormalPKFlag = emNORMALPKSTAT_BUTCHER;
    }
    else {
      if (nFlag != emNORMALPKSTAT_EXERCISE) {
        return;
      }
      if ((bForce == 0) &&
         ((this->m_nNormalPKFlag == emNORMALPKSTAT_EXERCISE ||
          (this->m_nNormalPKTime < ::::PlayerSet.m_nNormalPKTimeLong)))) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
        local_13 = 0x86;
        local_e = (void *)0x0;
        local_10 = 0x23;
        local_12 = 4;
                    /* try { // try from 080dadf1 to 080dadf5 has its CatchHandler @ 080daebf */
        KPlayer::SendData(::::Player + this->m_nPlayerIndex,&local_13,5);
        if (local_e != (void *)0x0) {
          operator_delete__(local_e);
        }
        local_e = (void *)0x0;
      }
      else {
        this->m_nNormalPKFlag = emNORMALPKSTAT_EXERCISE;
        this->m_nNormalPKTime = 0;
      }
    }
    local_a = 0x90;
    local_9 = (undefined1)this->m_nNormalPKFlag;
    KPlayer::SendData(::::Player + this->m_nPlayerIndex,&local_a,2);
  }
  return;
}

// ============================================================================
// KPlayerPK::EnmityPKOpen
// Address : 0x080daee0  |  Size: 1122 bytes
// Symbol  : _ZN9KPlayerPK12EnmityPKOpenEi
// ============================================================================
/* DWARF original prototype: BOOL EnmityPKOpen(KPlayerPK * this, int nAim) */

BOOL __thiscall KPlayerPK::EnmityPKOpen(KPlayerPK *this,int nAim)

{
  int iVar1;
  int iVar2;
  void *pvVar3;
  KPlayer *pKVar4;
  size_t sVar5;
  undefined1 local_77;
  ushort local_76;
  undefined1 local_74;
  DWORD local_73;
  char local_6f [32];
  undefined1 local_4f;
  undefined2 local_4e;
  undefined2 local_4c;
  void *local_4a;
  undefined1 local_46;
  undefined2 local_45;
  undefined2 local_43;
  void *local_41;
  undefined1 local_3d;
  undefined2 local_3c;
  undefined2 local_3a;
  void *local_38;
  undefined1 local_34;
  undefined2 local_33;
  undefined2 local_31;
  void *local_2f;
  undefined1 local_2b;
  undefined2 local_2a;
  undefined2 local_28;
  void *local_26;
  undefined1 local_22;
  undefined2 local_21;
  undefined2 local_1f;
  void *local_1d;
  undefined1 local_19;
  undefined2 local_18;
  undefined2 local_16;
  void *local_14;
  
                    /* Unresolved local var: PK_ENMITY_STATE_SYNC sState@[???] */
  if ((nAim - 1U < 0x4af) && (iVar1 = ::::Player[nAim].m_nIndex, 0 < iVar1)) {
    iVar2 = this->m_nPlayerIndex;
    if (::::Npc[::::Player[iVar2].m_nIndex].m_FightMode == 0) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      local_14 = (void *)0x0;
      local_19 = 0x86;
      local_16 = 0x14;
      local_18 = 4;
                    /* try { // try from 080db026 to 080db02a has its CatchHandler @ 080db2d4 */
      KPlayer::SendData(::::Player + iVar2,&local_19,5);
      pvVar3 = local_14;
    }
    else if (::::Npc[iVar1].m_FightMode == 0) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      local_1d = (void *)0x0;
      local_22 = 0x86;
      local_1f = 0x19;
      local_21 = 4;
                    /* try { // try from 080db06f to 080db073 has its CatchHandler @ 080db312 */
      KPlayer::SendData(::::Player + iVar2,&local_22,5);
      pvVar3 = local_1d;
    }
    else if (::::Npc[::::Player[iVar2].m_nIndex].m_Camp == 0) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      local_26 = (void *)0x0;
      local_2b = 0x86;
      local_28 = 0x15;
      local_2a = 4;
                    /* try { // try from 080db0af to 080db0b3 has its CatchHandler @ 080db332 */
      KPlayer::SendData(::::Player + iVar2,&local_2b,5);
      pvVar3 = local_26;
    }
    else if (this->m_nExercisePKFlag == 1) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      local_2f = (void *)0x0;
      local_34 = 0x86;
      local_31 = 0x16;
      local_33 = 4;
                    /* try { // try from 080db27b to 080db27f has its CatchHandler @ 080db2ed */
      KPlayer::SendData(::::Player + iVar2,&local_34,5);
      pvVar3 = local_2f;
    }
    else if (::::Player[nAim].m_cPK.m_nExercisePKFlag == 0) {
      if (this->m_nEnmityPKState == 0) {
        if (::::Npc[iVar1].m_Camp != 0) {
          EnmityPKClose(&::::Player[nAim].m_cPK);
          pKVar4 = ::::Player;
          iVar1 = this->m_nPlayerIndex;
          ::::Player[nAim].m_cPK.m_nEnmityPKState = 1;
          pKVar4[nAim].m_cPK.m_nEnmityPKTime = 200;
          pKVar4[nAim].m_cPK.m_nEnmityPKAim = iVar1;
          pKVar4[nAim].m_cPK.m_bIsEnmityPKLauncher = 0;
          this->m_nEnmityPKState = 1;
          this->m_nEnmityPKTime = 200;
          this->m_bIsEnmityPKLauncher = 1;
          this->m_nEnmityPKAim = nAim;
          local_77 = 0x91;
          local_74 = 1;
          local_73 = ::::Npc[pKVar4[iVar1].m_nIndex].m_dwID;
          strcpy(local_6f,::::Npc[pKVar4[iVar1].m_nIndex].Name);
          sVar5 = strlen(local_6f);
          local_76 = (short)sVar5 + 7;
          KPlayer::SendData(::::Player + nAim,&local_77,local_76 + 1);
          local_73 = ::::Npc[::::Player[nAim].m_nIndex].m_dwID;
          strcpy(local_6f,::::Npc[::::Player[nAim].m_nIndex].Name);
          sVar5 = strlen(local_6f);
          local_76 = (short)sVar5 + 7;
          KPlayer::SendData(::::Player + this->m_nPlayerIndex,&local_77,local_76 + 1);
          return 1;
        }
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
        local_4a = (void *)0x0;
        local_4f = 0x86;
        local_4c = 0x18;
        local_4e = 4;
                    /* try { // try from 080dafdc to 080dafe0 has its CatchHandler @ 080db303 */
        KPlayer::SendData(::::Player + iVar2,&local_4f,5);
        pvVar3 = local_4a;
      }
      else {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
        local_41 = (void *)0x0;
        local_46 = 0x86;
        local_43 = 0x17;
        local_45 = 4;
                    /* try { // try from 080db2bf to 080db2c3 has its CatchHandler @ 080db2f8 */
        KPlayer::SendData(::::Player + iVar2,&local_46,5);
        pvVar3 = local_41;
      }
    }
    else {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      local_38 = (void *)0x0;
      local_3d = 0x86;
      local_3a = 0x1a;
      local_3c = 4;
                    /* try { // try from 080db0f3 to 080db0f7 has its CatchHandler @ 080db322 */
      KPlayer::SendData(::::Player + iVar2,&local_3d,5);
      pvVar3 = local_38;
    }
    if (pvVar3 != (void *)0x0) {
      operator_delete__(pvVar3);
      return 0;
    }
  }
  return 0;
}
