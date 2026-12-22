/*
 * KPlayer (Exp/Level/Money/Stats)
 * Kinh nghiem, len cap, tien te, diem tiem nang (10 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_d950f843e48a011e5e64d11d56257de99a0c9383dbc6020ce9ad4f7ff3b2ee26)
 * Functions: 10/10 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080c0830  (  36 bytes)  KPlayer::Pay  [ok]
// 0x080c1be0  (  45 bytes)  KPlayer::Earn  [ok]
// 0x080c1d00  ( 106 bytes)  KPlayer::PayExtPoint  [ok]
// 0x080c33f0  ( 194 bytes)  KPlayer::AddLeadExp  [ok]
// 0x080c39e0  ( 252 bytes)  KPlayer::AddBaseDexterity  [ok]
// 0x080c3ae0  ( 204 bytes)  KPlayer::AddBaseStrength  [ok]
// 0x080c3e90  ( 299 bytes)  KPlayer::AddBaseVitality  [ok]
// 0x080c8f30  (1540 bytes)  KPlayer::LevelUp  [ok]
// 0x080c95e0  ( 607 bytes)  KPlayer::DirectAddExp  [ok]
// 0x080c9ba0  (1538 bytes)  KPlayer::AddExp  [ok]

// ============================================================================
// KPlayer::Pay
// Address : 0x080c0830  |  Size: 36 bytes
// Symbol  : _ZN7KPlayer3PayEi
// ============================================================================
/* DWARF original prototype: BOOL Pay(KPlayer * this, int nMoney) */

BOOL __thiscall KPlayer::Pay(KPlayer *this,int nMoney)

{
  BOOL BVar1;
  
  if (nMoney < 0) {
    return 0;
  }
  BVar1 = KItemList::CostMoney(&this->m_ItemList,nMoney);
  return BVar1;
}

// ============================================================================
// KPlayer::Earn
// Address : 0x080c1be0  |  Size: 45 bytes
// Symbol  : _ZN7KPlayer4EarnEi
// ============================================================================
/* DWARF original prototype: BOOL Earn(KPlayer * this, int nMoney) */

BOOL __thiscall KPlayer::Earn(KPlayer *this,int nMoney)

{
  BOOL BVar1;
  
  BVar1 = 0;
  if (-1 < nMoney) {
    BVar1 = KItemList::AddMoney(&this->m_ItemList,0,nMoney);
  }
  return BVar1;
}

// ============================================================================
// KPlayer::PayExtPoint
// Address : 0x080c1d00  |  Size: 106 bytes
// Symbol  : _ZN7KPlayer11PayExtPointEii
// ============================================================================
/* DWARF original prototype: BOOL PayExtPoint(KPlayer * this, int nIndex, int nPoint) */

BOOL __thiscall KPlayer::PayExtPoint(KPlayer *this,int nIndex,int nPoint)

{
  int iVar1;
  
  if (((uint)nIndex < 8) && (iVar1 = (this->m_ExtPointInfo).nExtPoint[nIndex], nPoint <= iVar1)) {
    (this->m_ExtPointInfo).nExtPoint[nIndex] = iVar1 - nPoint;
    KSG_ExtPoint::PayExtPoint
              (&::::g_KSG_ExtPoint,this->m_nPlayerIndex,this->m_AccountName,this->m_PlayerName,
               nIndex,-nPoint);
    return 1;
  }
  return 0;
}

// ============================================================================
// KPlayer::AddLeadExp
// Address : 0x080c33f0  |  Size: 194 bytes
// Symbol  : _ZN7KPlayer10AddLeadExpEi
// ============================================================================
/* DWARF original prototype: void AddLeadExp(KPlayer * this, int nExp) */

void __thiscall KPlayer::AddLeadExp(KPlayer *this,int nExp)

{
  uint uVar1;
  DWORD DVar2;
  uint uVar3;
  undefined1 local_11;
  DWORD local_10;
  
                    /* Unresolved local var: PLAYER_LEAD_EXP_SYNC sLeadExp@[???] */
  if ((((this->m_dwLeadLevel < 100) && (::::Npc[this->m_nIndex].m_eDoing != do_death)) &&
      (::::Npc[this->m_nIndex].m_eDoing != do_revive)) && (0 < nExp)) {
    uVar3 = nExp + this->m_dwLeadExp;
    this->m_dwLeadExp = uVar3;
    uVar1 = KTeamLeadExp::GetLevelExp(&::::PlayerSet.m_cLeadExp,this->m_dwLeadLevel);
    if (uVar1 <= uVar3) {
      DVar2 = KTeamLeadExp::GetLevel
                        (&::::PlayerSet.m_cLeadExp,this->m_dwLeadExp,this->m_dwLeadLevel);
      this->m_dwLeadLevel = DVar2;
    }
    local_11 = 0x7f;
    local_10 = this->m_dwLeadExp;
    SendData(this,&local_11,5);
  }
  return;
}

// ============================================================================
// KPlayer::AddBaseDexterity
// Address : 0x080c39e0  |  Size: 252 bytes
// Symbol  : _ZN7KPlayer16AddBaseDexterityEii
// ============================================================================
/* DWARF original prototype: void AddBaseDexterity(KPlayer * this, int nData, BOOL bForce) */

void __thiscall KPlayer::AddBaseDexterity(KPlayer *this,int nData,BOOL bForce)

{
  int iVar1;
  int iVar2;
  undefined1 local_16;
  undefined1 local_15;
  int local_14;
  int local_10;
  int local_c;
  
  if ((nData < 1) && (bForce == 0)) {
    return;
  }
  if (nData <= this->m_nAttributePoint) {
                    /* Unresolved local var: int nOld@[???]
                       Unresolved local var: PLAYER_ATTRIBUTE_SYNC sSync@[???] */
    iVar2 = this->m_nDexterity;
    this->m_nCurDexterity = this->m_nCurDexterity + nData;
    iVar1 = nData + iVar2;
    this->m_nDexterity = iVar1;
    if (iVar1 < 0) {
      iVar1 = this->m_nCurDexterity;
      this->m_nDexterity = 0;
    }
    else {
      iVar1 = this->m_nCurDexterity;
    }
    if (iVar1 < 0) {
      this->m_nCurDexterity = 0;
    }
    this->m_nAttributePoint = this->m_nAttributePoint - (this->m_nDexterity - iVar2);
    SetNpcAttackRating(this);
    SetNpcDefence(this);
    UpdataCurData(this,0);
    SetNpcPhysicsDamage(this);
    local_16 = 0x5d;
    local_15 = 1;
    local_14 = this->m_nDexterity;
    local_10 = this->m_nCurDexterity;
    local_c = this->m_nAttributePoint;
    SendData(this,&local_16,0xe);
  }
  return;
}

// ============================================================================
// KPlayer::AddBaseStrength
// Address : 0x080c3ae0  |  Size: 204 bytes
// Symbol  : _ZN7KPlayer15AddBaseStrengthEii
// ============================================================================
/* DWARF original prototype: void AddBaseStrength(KPlayer * this, int nData, BOOL bForce) */

void __thiscall KPlayer::AddBaseStrength(KPlayer *this,int nData,BOOL bForce)

{
  int iVar1;
  uint uVar2;
  undefined1 local_16;
  undefined1 local_15;
  int local_14;
  int local_10;
  int local_c;
  
  if (((bForce != 0) || (0 < nData)) && (nData <= this->m_nAttributePoint)) {
                    /* Unresolved local var: int nOld@[???]
                       Unresolved local var: PLAYER_ATTRIBUTE_SYNC sSync@[???] */
    iVar1 = this->m_nStrength;
    uVar2 = nData + this->m_nCurStrength;
    this->m_nStrength = nData + iVar1;
    this->m_nCurStrength = uVar2 & ~((int)uVar2 >> 0x1f);
    if (this->m_nStrength < 0) {
      this->m_nStrength = 0;
    }
    this->m_nAttributePoint = this->m_nAttributePoint - (this->m_nStrength - iVar1);
    UpdataCurData(this,0);
    SetNpcPhysicsDamage(this);
    local_16 = 0x5d;
    local_15 = 0;
    local_14 = this->m_nStrength;
    local_10 = this->m_nCurStrength;
    local_c = this->m_nAttributePoint;
    SendData(this,&local_16,0xe);
  }
  return;
}

// ============================================================================
// KPlayer::AddBaseVitality
// Address : 0x080c3e90  |  Size: 299 bytes
// Symbol  : _ZN7KPlayer15AddBaseVitalityEii
// ============================================================================
/* DWARF original prototype: void AddBaseVitality(KPlayer * this, int nData, BOOL bForce) */

void __thiscall KPlayer::AddBaseVitality(KPlayer *this,int nData,BOOL bForce)

{
  int iVar1;
  int iVar2;
  undefined1 local_1a;
  undefined1 local_19;
  int local_18;
  int local_14;
  int local_10;
  
  if ((nData < 1) && (bForce == 0)) {
    return;
  }
  if (nData <= this->m_nAttributePoint) {
                    /* Unresolved local var: int nOld@[???]
                       Unresolved local var: PLAYER_ATTRIBUTE_SYNC sSync@[???] */
    iVar1 = this->m_nVitality;
    this->m_nCurVitality = this->m_nCurVitality + nData;
    iVar2 = nData + iVar1;
    this->m_nVitality = iVar2;
    if (iVar2 < 0) {
      iVar2 = this->m_nCurVitality;
      this->m_nVitality = 0;
    }
    else {
      iVar2 = this->m_nCurVitality;
    }
    if (iVar2 < 0) {
      this->m_nCurVitality = 0;
    }
    this->m_nAttributePoint = this->m_nAttributePoint - (this->m_nVitality - iVar1);
    iVar2 = KLevelAdd::GetLifePerVitality
                      (&::::PlayerSet.m_cLevelAdd,::::Npc[this->m_nIndex].m_Series);
    KNpc::AddBaseLifeMax(::::Npc + this->m_nIndex,iVar2 * nData);
    UpdataCurData(this,0);
    local_1a = 0x5d;
    local_19 = 2;
    local_18 = this->m_nVitality;
    local_14 = this->m_nCurVitality;
    local_10 = this->m_nAttributePoint;
    SendData(this,&local_1a,0xe);
  }
  return;
}

// ============================================================================
// KPlayer::LevelUp
// Address : 0x080c8f30  |  Size: 1540 bytes
// Symbol  : _ZN7KPlayer7LevelUpEi
// ============================================================================
/* DWARF original prototype: void LevelUp(KPlayer * this, BOOL bUp) */

void __thiscall KPlayer::LevelUp(KPlayer *this,BOOL bUp)

{
  DWORD DVar1;
  KNpc *pKVar2;
  int iVar3;
  DWORD DVar4;
  int iVar5;
  INT64 IVar6;
  undefined1 local_19;
  ushort local_18;
  undefined1 local_16;
  undefined1 local_15;
  DWORD local_14;
  
                    /* Unresolved local var: int nLevelUp@[???]
                       Unresolved local var: int nResistAppend@[???]
                       Unresolved local var: int nOldCurCamp@[???] */
  *(undefined4 *)&this->m_nExp = 0;
  *(undefined4 *)((int)&this->m_nExp + 4) = 0;
  if (bUp == 0) {
    if (::::Npc[this->m_nIndex].m_Level < 2) {
      return;
    }
    iVar5 = -1;
    ::::Npc[this->m_nIndex].m_Level = ::::Npc[this->m_nIndex].m_Level + -1;
    IVar6 = KLevelAdd::GetLevelExp(&::::PlayerSet.m_cLevelAdd,this,::::Npc[this->m_nIndex].m_Level);
    this->m_nAttributePoint = this->m_nAttributePoint + -5;
    this->m_nSkillPoint = this->m_nSkillPoint + -1;
    this->m_nNextLevelExp = IVar6;
  }
  else {
    if (199 < ::::Npc[this->m_nIndex].m_Level) {
      return;
    }
    iVar5 = 1;
    ::::Npc[this->m_nIndex].m_Level = ::::Npc[this->m_nIndex].m_Level + 1;
    IVar6 = KLevelAdd::GetLevelExp(&::::PlayerSet.m_cLevelAdd,this,::::Npc[this->m_nIndex].m_Level);
    this->m_nAttributePoint = this->m_nAttributePoint + 5;
    this->m_nSkillPoint = this->m_nSkillPoint + 1;
    this->m_nNextLevelExp = IVar6;
  }
  LevelAddBaseLifeMax(this,iVar5);
  LevelAddBaseStaminaMax(this,iVar5);
  LevelAddBaseManaMax(this,iVar5);
  iVar5 = KLevelAdd::GetFireResist
                    (&::::PlayerSet.m_cLevelAdd,::::Npc[this->m_nIndex].m_Series,
                     ::::Npc[this->m_nIndex].m_Level,(uint)(this->m_byRenascenceCount != '\0'));
  pKVar2 = ::::Npc;
  ::::Npc[this->m_nIndex].m_FireResist = iVar5;
  pKVar2[this->m_nIndex].m_CurrentFireResist_Yin = pKVar2[this->m_nIndex].m_FireResist;
  iVar5 = KLevelAdd::GetColdResist
                    (&::::PlayerSet.m_cLevelAdd,::::Npc[this->m_nIndex].m_Series,
                     ::::Npc[this->m_nIndex].m_Level,(uint)(this->m_byRenascenceCount != '\0'));
  pKVar2 = ::::Npc;
  ::::Npc[this->m_nIndex].m_ColdResist = iVar5;
  pKVar2[this->m_nIndex].m_CurrentColdResist_Yin = pKVar2[this->m_nIndex].m_ColdResist;
  iVar5 = KLevelAdd::GetPoisonResist
                    (&::::PlayerSet.m_cLevelAdd,::::Npc[this->m_nIndex].m_Series,
                     ::::Npc[this->m_nIndex].m_Level,(uint)(this->m_byRenascenceCount != '\0'));
  pKVar2 = ::::Npc;
  ::::Npc[this->m_nIndex].m_PoisonResist = iVar5;
  pKVar2[this->m_nIndex].m_CurrentPoisonResist_Yin = pKVar2[this->m_nIndex].m_PoisonResist;
  iVar5 = KLevelAdd::GetLightResist
                    (&::::PlayerSet.m_cLevelAdd,::::Npc[this->m_nIndex].m_Series,
                     ::::Npc[this->m_nIndex].m_Level,(uint)(this->m_byRenascenceCount != '\0'));
  pKVar2 = ::::Npc;
  ::::Npc[this->m_nIndex].m_LightResist = iVar5;
  pKVar2[this->m_nIndex].m_CurrentLightResist_Yin = pKVar2[this->m_nIndex].m_LightResist;
  iVar5 = KLevelAdd::GetPhysicsResist
                    (&::::PlayerSet.m_cLevelAdd,::::Npc[this->m_nIndex].m_Series,
                     ::::Npc[this->m_nIndex].m_Level,(uint)(this->m_byRenascenceCount != '\0'));
  pKVar2 = ::::Npc;
  ::::Npc[this->m_nIndex].m_PhysicsResist = iVar5;
  pKVar2[this->m_nIndex].m_CurrentPhysicsResist_Yin = pKVar2[this->m_nIndex].m_PhysicsResist;
  pKVar2[this->m_nIndex].m_CurrentFireResistMax = pKVar2[this->m_nIndex].m_FireResistMax;
  pKVar2[this->m_nIndex].m_CurrentColdResistMax = pKVar2[this->m_nIndex].m_ColdResistMax;
  pKVar2[this->m_nIndex].m_CurrentPoisonResistMax = pKVar2[this->m_nIndex].m_PoisonResistMax;
  pKVar2[this->m_nIndex].m_CurrentLightResistMax = pKVar2[this->m_nIndex].m_LightResistMax;
  pKVar2[this->m_nIndex].m_CurrentPhysicsResistMax = pKVar2[this->m_nIndex].m_PhysicsResistMax;
  iVar5 = pKVar2[this->m_nIndex].m_CurrentCamp;
  UpdataCurData(this,1);
  SetNpcPhysicsDamage(this);
  pKVar2 = ::::Npc;
  ::::Npc[this->m_nIndex].m_CurrentCamp = iVar5;
  iVar5 = this->m_nIndex;
  iVar3 = pKVar2[iVar5].m_CurrentLifeMax_Yin;
  if (pKVar2[iVar5].m_CurrentLifeMax_Yin < pKVar2[iVar5].m_CurrentLifeMax_Yan) {
    iVar3 = pKVar2[iVar5].m_CurrentLifeMax_Yan;
  }
  pKVar2[iVar5].m_CurrentLife = iVar3;
  ::::Npc[this->m_nIndex].m_CurrentStamina = ::::Npc[this->m_nIndex].m_CurrentStaminaMax;
  iVar5 = this->m_nIndex;
  iVar3 = ::::Npc[iVar5].m_CurrentManaMax_Yin;
  if (::::Npc[iVar5].m_CurrentManaMax_Yin < ::::Npc[iVar5].m_CurrentManaMax_Yan) {
    iVar3 = ::::Npc[iVar5].m_CurrentManaMax_Yan;
  }
  ::::Npc[iVar5].m_CurrentMana = iVar3;
  SyncLevelUp(this);
  if ((this->m_cTeam).m_nFlag != 0) {
                    /* Unresolved local var: S2C_TEAM_TEAMMATE_LEVEL sLevel@[???] */
    local_19 = 0x69;
    local_16 = 0xb;
    local_18 = 8;
    local_15 = (undefined1)::::Npc[this->m_nIndex].m_Level;
    local_14 = ::::Npc[this->m_nIndex].m_dwID;
    if ((this->m_cTeam).m_nFigure != 0) {
      SendData(::::Player + ::::g_Team[(this->m_cTeam).m_nID].m_nCaptain,&local_19,9);
    }
    iVar5 = 0;
    do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nIndex@[???] */
      iVar3 = ::::g_Team[(this->m_cTeam).m_nID].m_nMember[iVar5];
      if ((0 < iVar3) && (iVar3 != this->m_nPlayerIndex)) {
        SendData(::::Player + iVar3,&local_19,local_18 + 1);
      }
      iVar5 = iVar5 + 1;
    } while (iVar5 != 7);
  }
  if ((this->m_cTong).m_nFlag != 0) {
    iVar5 = ::::Npc[this->m_nIndex].m_Level;
    DVar1 = (this->m_cTong).m_dwMemberID;
    DVar4 = KPlayerTong::GetTongNameID(&this->m_cTong);
    (*((::::g_TongManAgent.
        super_KTongManagerT<KTongDataSenderT<TongExProtocolRG>,KTongDataSenderT<TongExProtocolGC>,KTongLogic_GameSvr_Apply,KTongLogic_GameSvr_Result,KTongScriptRunner_Core>
       .m_pApplyLogic)->super_KTongLogic)._vptr_KTongLogic[0x42])
              (::::g_TongManAgent.
               super_KTongManagerT<KTongDataSenderT<TongExProtocolRG>,KTongDataSenderT<TongExProtocolGC>,KTongLogic_GameSvr_Apply,KTongLogic_GameSvr_Result,KTongScriptRunner_Core>
               .m_pApplyLogic,DVar4,DVar1,6,iVar5);
  }
  if (bUp != 0) {
    ExecuteScript(this,"\\script\\global\\server_playerlevelup.lua","main",
                  ::::Npc[this->m_nIndex].m_Level,0);
  }
  if (this->m_byRenascenceCount == '\0') {
    return;
  }
  KSkillList::ActivePassivitySkill_OnLevelUp_TransLife(&::::Npc[this->m_nIndex].m_SkillList);
  return;
}

// ============================================================================
// KPlayer::DirectAddExp
// Address : 0x080c95e0  |  Size: 607 bytes
// Symbol  : _ZN7KPlayer12DirectAddExpEx
// ============================================================================
/* WARNING: Removing unreachable block (ram,0x080c9789) */
/* WARNING: Removing unreachable block (ram,0x080c9831) */
/* WARNING: Removing unreachable block (ram,0x080c9817) */
/* DWARF original prototype: void DirectAddExp(KPlayer * this, INT64 nExp) */

void __thiscall KPlayer::DirectAddExp(KPlayer *this,INT64 nExp)

{
  longlong lVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  uint uVar5;
  uint local_4c;
  int local_48;
  undefined1 local_1d;
  uint local_1c;
  int local_18;
  
  if ((nExp < 1) || (::::Npc[this->m_nIndex].m_Level < 200)) {
    iVar4 = *(int *)((int)&this->m_nExp + 4);
    uVar2 = (uint)this->m_nExp;
    if (-1 < iVar4) {
      local_4c = (uint)this->m_nNextLevelExp;
      local_48 = *(int *)((int)&this->m_nNextLevelExp + 4);
      lVar1 = this->m_nNextLevelExp;
      if (nExp <= CONCAT44((local_48 - iVar4) - (uint)(local_4c < uVar2),local_4c - uVar2)) {
        lVar1 = nExp + this->m_nExp;
      }
      this->m_nExp = lVar1;
      goto LAB_080c9676;
    }
  }
  else {
    iVar4 = *(int *)((int)&this->m_nExp + 4);
    uVar2 = (uint)this->m_nExp;
    if (-1 < iVar4) {
      return;
    }
  }
  local_4c = (uint)this->m_nNextLevelExp;
  local_48 = *(int *)((int)&this->m_nNextLevelExp + 4);
  uVar5 = -local_4c;
  iVar3 = -(local_48 + (uint)(local_4c != 0));
  lVar1 = CONCAT44(iVar3,uVar5);
  if (CONCAT44((iVar3 - iVar4) - (uint)(uVar5 < uVar2),uVar5 - uVar2) <= nExp) {
    lVar1 = nExp + CONCAT44(iVar4,uVar2);
  }
  this->m_nExp = lVar1;
LAB_080c9676:
  iVar3 = -(local_48 + (uint)(local_4c != 0));
  iVar4 = *(int *)((int)&this->m_nExp + 4);
  if ((iVar4 <= iVar3) && ((iVar4 < iVar3 || ((uint)this->m_nExp < -local_4c)))) {
    *(uint *)&this->m_nExp = -local_4c;
    *(int *)((int)&this->m_nExp + 4) = iVar3;
  }
  iVar4 = *(int *)((int)&this->m_nExp + 4);
  if ((-1 < iVar4) &&
     (((0 < iVar4 || ((int)this->m_nExp != 0)) && (199 < ::::Npc[this->m_nIndex].m_Level)))) {
    *(undefined4 *)&this->m_nExp = 0;
    *(undefined4 *)((int)&this->m_nExp + 4) = 0;
  }
  local_18 = *(int *)((int)&this->m_nExp + 4);
  iVar4 = *(int *)((int)&this->m_nNextLevelExp + 4);
  local_1c = (uint)this->m_nExp;
  if ((local_18 < iVar4) || ((local_18 <= iVar4 && (local_1c < (uint)this->m_nNextLevelExp)))) {
                    /* Unresolved local var: PLAYER_EXP_SYNC2 sSyncExp@[???] */
    local_1d = 0xc6;
    SendData(this,&local_1d,9);
  }
  else {
    LevelUp(this,1);
  }
  return;
}

// ============================================================================
// KPlayer::AddExp
// Address : 0x080c9ba0  |  Size: 1538 bytes
// Symbol  : _ZN7KPlayer6AddExpEiii
// ============================================================================
/* DWARF original prototype: void AddExp(KPlayer * this, int nExp, int nTarLevel, int nAttacker) */

void __thiscall KPlayer::AddExp(KPlayer *this,int nExp,int nTarLevel,int nAttacker)

{
  bool bVar1;
  float fVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int *piVar6;
  double dVar7;
  int local_54;
  int local_50;
  int local_40 [8];
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int[8] nShareFlag@[???]
                       Unresolved local var: int nTotalLevel@[???]
                       Unresolved local var: int nTotalPlayer@[???]
                       Unresolved local var: int nMpsX@[???]
                       Unresolved local var: int nMpsY@[???]
                       Unresolved local var: int nNpcIdx@[???]
                       Unresolved local var: int nSelfSubIdx@[???]
                       Unresolved local var: int nSelfMpsX@[???]
                       Unresolved local var: int nSelfMpsY@[???]
                       Unresolved local var: int k@[???]
                       Unresolved local var: int k1@[???]
                       Unresolved local var: int nGetExp@[???] */
  if (nExp < 0) {
    return;
  }
  if ((this->m_cTeam).m_nFlag == 0) {
    AddSelfExp(this,nExp,nTarLevel);
    return;
  }
  piVar6 = local_40;
  for (iVar4 = 8; iVar4 != 0; iVar4 = iVar4 + -1) {
    *piVar6 = 0;
    piVar6 = piVar6 + 1;
  }
  iVar4 = this->m_nIndex;
  iVar5 = ::::Npc[iVar4].m_SubWorldIndex;
  KSubWorld::Map2Mps(::::SubWorld + iVar5,::::Npc[iVar4].m_RegionIndex,::::Npc[iVar4].m_MapX,
                     ::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,::::Npc[iVar4].m_OffY,&local_1c,
                     &local_20);
  iVar3 = (this->m_cTeam).m_nID;
  iVar4 = ::::Player[::::g_Team[iVar3].m_nCaptain].m_nIndex;
  if (::::Npc[iVar4].m_SubWorldIndex == iVar5) {
    KSubWorld::Map2Mps(::::SubWorld + iVar5,::::Npc[iVar4].m_RegionIndex,::::Npc[iVar4].m_MapX,
                       ::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,::::Npc[iVar4].m_OffY,&local_14,
                       &local_18);
    if ((local_18 - local_20) * (local_18 - local_20) +
        (local_14 - local_1c) * (local_14 - local_1c) < 0x100001) {
      local_50 = 1;
      local_54 = ::::Npc[iVar4].m_Level;
      local_40[0] = 1;
      iVar3 = (this->m_cTeam).m_nID;
      bVar1 = false;
      if (::::g_Team[iVar3].m_nMemNum + 1 < 2) goto LAB_080c9cec;
      goto LAB_080c9c94;
    }
    iVar3 = (this->m_cTeam).m_nID;
  }
  local_54 = 0;
  local_50 = 0;
LAB_080c9c94:
  iVar4 = 0;
  do {
    if (((-1 < ::::g_Team[iVar3].m_nMember[iVar4]) &&
        (iVar3 = ::::Player[::::g_Team[iVar3].m_nMember[iVar4]].m_nIndex,
        ::::Npc[iVar3].m_SubWorldIndex == iVar5)) &&
       (KSubWorld::Map2Mps(::::SubWorld + iVar5,::::Npc[iVar3].m_RegionIndex,::::Npc[iVar3].m_MapX,
                           ::::Npc[iVar3].m_MapY,::::Npc[iVar3].m_OffX,::::Npc[iVar3].m_OffY,
                           &local_14,&local_18),
       (local_18 - local_20) * (local_18 - local_20) + (local_14 - local_1c) * (local_14 - local_1c)
       < 0x100001)) {
      local_50 = local_50 + 1;
      local_54 = local_54 + ::::Npc[iVar3].m_Level;
      local_40[iVar4 + 1] = 1;
      if (::::g_Team[(this->m_cTeam).m_nID].m_nMemNum + 1 <= local_50) break;
    }
    iVar4 = iVar4 + 1;
    if (6 < iVar4) break;
    iVar3 = (this->m_cTeam).m_nID;
  } while( true );
  bVar1 = local_50 < 1;
LAB_080c9cec:
  if (((0 < local_54) && (!bVar1)) &&
     ((local_50 < 9 && (::::Npc[this->m_nIndex].m_Level <= local_54)))) {
    if (local_50 == 1) {
      AddSelfExp(this,nExp,nTarLevel);
    }
    else {
      fVar2 = SQRT((float)local_50);
      if (NAN(fVar2)) {
        dVar7 = sqrt((double)local_50);
        fVar2 = (float)dVar7;
      }
      if (local_40[0] != 0) {
                    /* Unresolved local var: int nLeadExp@[???] */
        if (::::g_Team[(this->m_cTeam).m_nID].m_nCaptain == nAttacker) {
          iVar4 = (nExp * (local_50 + 100)) / 100;
          if (iVar4 < 1) {
            iVar4 = 1;
          }
          AddSelfExp(::::Player + nAttacker,iVar4,nTarLevel);
        }
        else {
          iVar4 = (::::Npc[::::Player[::::g_Team[(this->m_cTeam).m_nID].m_nCaptain].m_nIndex].
                   m_Level * (int)ROUND(fVar2 * 100.0)) / local_54;
          if (0x3c < iVar4) {
            iVar4 = 0x3c;
          }
          iVar4 = (nExp * iVar4) / 100;
          if (iVar4 < 1) {
            iVar4 = 1;
          }
          AddSelfExp(::::Player + ::::g_Team[(this->m_cTeam).m_nID].m_nCaptain,iVar4,nTarLevel);
        }
        iVar4 = KLevelAdd::GetLeadExpShare
                          (&::::PlayerSet.m_cLevelAdd,::::Npc[this->m_nIndex].m_Series);
        AddLeadExp(::::Player + ::::g_Team[(this->m_cTeam).m_nID].m_nCaptain,
                   ((local_54 - ::::Npc[this->m_nIndex].m_Level) * nExp * (local_50 * 0xf + 100) *
                   iVar4) / (local_54 * 10000));
      }
      iVar5 = 0;
      iVar4 = (nExp * (local_50 + 100)) / 100;
      do {
        if (local_40[iVar5 + 1] != 0) {
          if (::::g_Team[(this->m_cTeam).m_nID].m_nMember[iVar5] == nAttacker) {
            iVar3 = iVar4;
            if (iVar4 < 1) {
              iVar3 = 1;
            }
            AddSelfExp(::::Player + nAttacker,iVar3,nTarLevel);
          }
          else {
            iVar3 = (::::Npc[::::Player[::::g_Team[(this->m_cTeam).m_nID].m_nMember[iVar5]].m_nIndex
                            ].m_Level * (int)ROUND(fVar2 * 100.0)) / local_54;
            if (0x3c < iVar3) {
              iVar3 = 0x3c;
            }
            iVar3 = (iVar3 * nExp) / 100;
            if (iVar3 < 1) {
              iVar3 = 1;
            }
            AddSelfExp(::::Player + ::::g_Team[(this->m_cTeam).m_nID].m_nMember[iVar5],iVar3,
                       nTarLevel);
          }
        }
        iVar5 = iVar5 + 1;
      } while (iVar5 != 7);
    }
  }
  return;
}
