/*
 * KNpc (Combat Core)
 * Nhom ham combat/state/PK cot loi cua KNpc (18 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_060bc68df3459752399cd0de5fadfd2cf4d1424d2b9a137de8a32e5604660b66)
 * Functions: 18/18 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x08090710  (   5 bytes)  KNpc::RestoreLiveData  [ok]
// 0x08090e60  ( 258 bytes)  KNpc::ClearNormalState  [ok]
// 0x080930f0  (  80 bytes)  KNpc::ModifyAttrib  [ok]
// 0x080932e0  (  80 bytes)  KNpc::SetImmediatelySkillEffect  [ok]
// 0x080948c0  ( 891 bytes)  KNpc::DeathCalcPKValue  [ok]
// 0x08096ba0  ( 198 bytes)  KNpc::DoAttack  [ok]
// 0x08096d80  ( 243 bytes)  KNpc::DoJump  [ok]
// 0x08096e80  ( 182 bytes)  KNpc::DoMagic  [ok]
// 0x08099270  ( 565 bytes)  KNpc::DoHurt  [ok]
// 0x0809b200  ( 626 bytes)  KNpc::ServeMove  [ok]
// 0x0809bdb0  ( 276 bytes)  KNpc::OnSkill  [ok]
// 0x0809bfa0  ( 447 bytes)  KNpc::CastMeleeSkill  [ok]
// 0x0809c320  ( 693 bytes)  KNpc::DoSkill  [ok]
// 0x0809def0  (1392 bytes)  KNpc::DoDeath  [ok]
// 0x0809e790  (2693 bytes)  KNpc::CalcDamage  [ok]
// 0x080a11b0  (3099 bytes)  KNpc::SetStateSkillEffect  [ok]
// 0x080a1dd0  (4158 bytes)  KNpc::ReceiveDamage  [ok]
// 0x080a3120  ( 386 bytes)  KNpc::Activate  [ok]

// ============================================================================
// KNpc::RestoreLiveData
// Address : 0x08090710  |  Size: 5 bytes
// Symbol  : _ZN4KNpc15RestoreLiveDataEv
// ============================================================================
/* DWARF original prototype: void RestoreLiveData(KNpc * this) */

void __thiscall KNpc::RestoreLiveData(KNpc *this)

{
  return;
}

// ============================================================================
// KNpc::ClearNormalState
// Address : 0x08090e60  |  Size: 258 bytes
// Symbol  : _ZN4KNpc16ClearNormalStateEv
// ============================================================================
/* DWARF original prototype: void ClearNormalState(KNpc * this) */

void __thiscall KNpc::ClearNormalState(KNpc *this)

{
  (this->m_PoisonState).nMagicAttrib = 0;
  (this->m_PoisonState).nValue[0] = 0;
  (this->m_PoisonState).nValue[1] = 0;
  (this->m_PoisonState).nTime = 0;
  (this->m_FreezeState).nMagicAttrib = 0;
  (this->m_FreezeState).nValue[0] = 0;
  (this->m_FreezeState).nValue[1] = 0;
  (this->m_FreezeState).nTime = 0;
  (this->m_StunState).nMagicAttrib = 0;
  (this->m_StunState).nValue[0] = 0;
  (this->m_StunState).nValue[1] = 0;
  (this->m_StunState).nTime = 0;
  (this->m_LifeState).nMagicAttrib = 0;
  (this->m_LifeState).nValue[0] = 0;
  (this->m_LifeState).nValue[1] = 0;
  (this->m_LifeState).nTime = 0;
  (this->m_ManaState).nMagicAttrib = 0;
  (this->m_ManaState).nValue[0] = 0;
  (this->m_ManaState).nValue[1] = 0;
  (this->m_ManaState).nTime = 0;
  if (((this->m_Kind == 1) && (::::g_dwCurLuckyStarUUID != 0)) &&
     (::::g_dwCurLuckyStarUUID == ::::Player[this->m_nPlayerIdx].m_dwID)) {
    KPlayer::AddLuckyStar(::::Player + this->m_nPlayerIdx,0);
    return;
  }
  return;
}

// ============================================================================
// KNpc::ModifyAttrib
// Address : 0x080930f0  |  Size: 80 bytes
// Symbol  : _ZN4KNpc12ModifyAttribEiP12KMagicAttribi
// ============================================================================
/* DWARF original prototype: void ModifyAttrib(KNpc * this, int nAttacker, KMagicAttrib * pData,
   BOOL bIsEndProcess) */

void __thiscall KNpc::ModifyAttrib(KNpc *this,int nAttacker,KMagicAttrib *pData,BOOL bIsEndProcess)

{
  KNpc *pLauncher;
  
                    /* Unresolved local var: KNpc * pLauncher@[???] */
  if ((nAttacker < 1) || (::::g_GlobalSetting.m_nMaxNpcCount <= nAttacker)) {
    pLauncher = (KNpc *)0x0;
  }
  else {
    pLauncher = ::::Npc + nAttacker;
  }
  if (pData != (KMagicAttrib *)0x0) {
    KNpcAttribModify::ModifyAttrib(&::::g_NpcAttribModify,pLauncher,this,pData,bIsEndProcess);
  }
  return;
}

// ============================================================================
// KNpc::SetImmediatelySkillEffect
// Address : 0x080932e0  |  Size: 80 bytes
// Symbol  : _ZN4KNpc25SetImmediatelySkillEffectEiPK12KMagicAttribi
// ============================================================================
/* DWARF original prototype: void SetImmediatelySkillEffect(KNpc * this, int nLauncher, KMagicAttrib
   * pData, int nDataNum) */

void __thiscall
KNpc::SetImmediatelySkillEffect(KNpc *this,int nLauncher,KMagicAttrib *pData,int nDataNum)

{
  int iVar1;
  
                    /* Unresolved local var: int i@[???] */
  if (((pData != (KMagicAttrib *)0x0) && (nDataNum != 0)) && (0 < nDataNum)) {
    iVar1 = 0;
    do {
      iVar1 = iVar1 + 1;
      ModifyAttrib(this,nLauncher,pData,0);
      pData = pData + 1;
    } while (iVar1 != nDataNum);
  }
  return;
}

// ============================================================================
// KNpc::DeathCalcPKValue
// Address : 0x080948c0  |  Size: 891 bytes
// Symbol  : _ZN4KNpc16DeathCalcPKValueEiiRi
// ============================================================================
/* DWARF original prototype: int DeathCalcPKValue(KNpc * this, int nKillerNpcIdx, int nVictimNpcIdx,
   int * nPkValue) */

int __thiscall KNpc::DeathCalcPKValue(KNpc *this,int nKillerNpcIdx,int nVictimNpcIdx,int *nPkValue)

{
  KPlayerPK *this_00;
  int nKillerPlayerIndex;
  KPlayer *pKVar1;
  int iVar2;
  DWORD DVar3;
  DWORD DVar4;
  int iVar5;
  _Rb_tree_const_iterator<KTongWar::KTONGWAR> local_28;
  _Rb_tree_const_iterator<KTongWar::KTONGWAR> local_24 [3];
  KTONGWAR local_18;
  
                    /* Unresolved local var: int nVictimPlayerIdx@[???]
                       Unresolved local var: int nKillerPlayerIdx@[???]
                       Unresolved local var: KPlayerPK * pVictimPk@[???]
                       Unresolved local var: KPlayerPK * pKillerPk@[???]
                       Unresolved local var: int nVictimLevel@[???]
                       Unresolved local var: int nKillerLevel@[???] */
  *nPkValue = 0;
  if ((0 < nKillerNpcIdx) && (nKillerNpcIdx < ::::g_GlobalSetting.m_nMaxNpcCount)) {
    iVar5 = ::::Npc[nVictimNpcIdx].m_nPlayerIdx;
    nKillerPlayerIndex = ::::Npc[nKillerNpcIdx].m_nPlayerIdx;
    if ((iVar5 < 1) || (nVictimNpcIdx < 1)) {
      return 1;
    }
    if (::::Npc[nVictimNpcIdx].m_nCurPKPunishState == 3) {
      return 3;
    }
    if ((0 < nKillerPlayerIndex) && (this->m_FightMode != 0)) {
      if (((::::SubWorld[::::Npc[nVictimNpcIdx].m_SubWorldIndex].m_dwStatus & 1) == 0) &&
         ((((::::SubWorld[::::Npc[nKillerNpcIdx].m_SubWorldIndex].m_dwStatus & 1) == 0 &&
           (::::Player[iVar5].m_cTong.m_nFlag != 0)) &&
          (::::Player[nKillerPlayerIndex].m_cTong.m_nFlag != 0)))) {
                    /* Unresolved local var: DWORD dwKillerTong@[???]
                       Unresolved local var: DWORD dwVictimTong@[???]
                       Unresolved local var: KTongWar * pTongWar@[???] */
        DVar3 = KPlayerTong::GetTongNameID(&::::Player[nKillerPlayerIndex].m_cTong);
        DVar4 = KPlayerTong::GetTongNameID(&::::Player[iVar5].m_cTong);
                    /* Unresolved local var: KTONGWAR sKey@[???] */
        local_18.dwTong1 = DVar3;
        local_18.dwTong2 = DVar4;
        std::
        _Rb_tree<KTongWar::KTONGWAR,KTongWar::KTONGWAR,std::_Identity<KTongWar::KTONGWAR>,KTongWar::less_tongwar,std::allocator<KTongWar::KTONGWAR>_>
        ::find(local_24,(_Rb_tree<KTongWar::KTONGWAR,KTongWar::KTONGWAR,std::_Identity<KTongWar::KTONGWAR>,KTongWar::less_tongwar,std::allocator<KTongWar::KTONGWAR>_>
                         *)&KTongWar::ms_inst,&local_18);
                    /* Unresolved local var: KTONGWAR sKey@[???] */
        if ((local_24[0]._M_node != &KTongWar::ms_inst.m_setClaimed._M_t._M_impl._M_header) ||
           (local_18.dwTong1 = DVar4, local_18.dwTong2 = DVar3,
           std::
           _Rb_tree<KTongWar::KTONGWAR,KTongWar::KTONGWAR,std::_Identity<KTongWar::KTONGWAR>,KTongWar::less_tongwar,std::allocator<KTongWar::KTONGWAR>_>
           ::find(&local_28,
                  (_Rb_tree<KTongWar::KTONGWAR,KTongWar::KTONGWAR,std::_Identity<KTongWar::KTONGWAR>,KTongWar::less_tongwar,std::allocator<KTongWar::KTONGWAR>_>
                   *)&KTongWar::ms_inst,&local_18),
           local_28._M_node != &KTongWar::ms_inst.m_setClaimed._M_t._M_impl._M_header)) {
          return 4;
        }
      }
      this_00 = &::::Player[iVar5].m_cPK;
      pKVar1 = ::::Player + nKillerPlayerIndex;
      iVar2 = KPlayerPK::GetEnmityPKState(this_00);
      if ((iVar2 == 2) && (iVar2 = KPlayerPK::GetEnmityPKAim(this_00), iVar2 == nKillerPlayerIndex))
      {
        KKillerTask::ProcessPK(nKillerPlayerIndex,iVar5);
        if ((pKVar1->m_cPK).m_bIsEnmityPKLauncher != 0) {
          if (this->m_Kind == 2) {
            *nPkValue = ::::NpcSet.m_nKillPartnerAddPkValue;
            return 2;
          }
          *nPkValue = ::::NpcSet.m_nEnmityAddPKValue;
          return 2;
        }
      }
      else if ((::::Npc[nVictimNpcIdx].m_Level < 0x33) &&
              ((::::Npc[nKillerNpcIdx].m_Level * 3 <= ::::Npc[nKillerNpcIdx].m_Level * 2 &&
               (this->m_Kind != 2)))) {
        if (this_00->m_nNormalPKFlag == emNORMALPKSTAT_EXERCISE) {
          KKillerTask::ProcessPK(nKillerPlayerIndex,iVar5);
          if (::::Npc[nKillerNpcIdx].m_CurrentCamp == 4) {
            *nPkValue = ::::NpcSet.m_nKillerPKFactionAddPKValue;
            return 2;
          }
          *nPkValue = ::::NpcSet.m_nFactionPKFactionAddPKValue;
          return 2;
        }
      }
      else if ((this_00->m_nNormalPKFlag == emNORMALPKSTAT_EXERCISE) &&
              ((pKVar1->m_cPK).m_nNormalPKFlag == emNORMALPKSTAT_BUTCHER)) {
        if (this->m_Kind == 2) {
          *nPkValue = ::::NpcSet.m_nKillPartnerAddPkValue;
          return 2;
        }
        iVar5 = (::::NpcSet.m_nButcherPKExerciseAddPKValue + ::::Player[iVar5].m_nPkPunishEnhance) -
                ::::Player[nKillerPlayerIndex].m_nPkPunishWeaken;
        *nPkValue = iVar5;
        if (iVar5 < 0) {
          *nPkValue = 0;
          return 2;
        }
      }
      else {
        KKillerTask::ProcessPK(nKillerPlayerIndex,iVar5);
      }
      return 2;
    }
  }
  return 0;
}

// ============================================================================
// KNpc::DoAttack
// Address : 0x08096ba0  |  Size: 198 bytes
// Symbol  : _ZN4KNpc8DoAttackEv
// ============================================================================
/* DWARF original prototype: void DoAttack(KNpc * this) */

void __thiscall KNpc::DoAttack(KNpc *this)

{
  NPCCMD NVar1;
  int iVar2;
  
                    /* Unresolved local var: int nCurrentAttackSpeed@[???] */
  if (this->m_eDoing == do_attack) {
    return;
  }
  iVar2 = this->m_CurrentAttackSpeed_Yan;
  if (iVar2 <= this->m_CurrentAttackSpeed_Yin) {
    iVar2 = this->m_CurrentAttackSpeed_Yin;
  }
  iVar2 = iVar2 + 100;
  if (iVar2 < 1) {
    iVar2 = 1;
  }
  iVar2 = (this->m_AttackFrame * 100) / iVar2;
  if (iVar2 < 1) {
    NVar1 = this->m_eDoing;
    (this->m_Frames).nTotalFrame = 1;
    (this->m_Frames).nCurrentFrame = 0;
  }
  else {
    NVar1 = this->m_eDoing;
    (this->m_Frames).nTotalFrame = iVar2;
    (this->m_Frames).nCurrentFrame = 0;
  }
  if (NVar1 == do_runattack) {
    SetProcessAI(this);
    this->m_CurrentRunSpeed = this->m_CurrentRunSpeed - this->m_nTempAddRunSpeed;
    this->m_nTempAddRunSpeed = 0;
  }
  this->m_eDoing = do_attack;
  ClearProcessAI(this);
  return;
}

// ============================================================================
// KNpc::DoJump
// Address : 0x08096d80  |  Size: 243 bytes
// Symbol  : _ZN4KNpc6DoJumpEv
// ============================================================================
/* DWARF original prototype: void DoJump(KNpc * this) */

void __thiscall KNpc::DoJump(KNpc *this)

{
  undefined1 local_15;
  int local_14;
  int local_10;
  DWORD local_c;
  
                    /* Unresolved local var: NPC_JUMP_SYNC NetCommand@[???] */
  if ((-1 < this->m_RegionIndex) && (this->m_eDoing != do_jump)) {
    if (this->m_eDoing == do_runattack) {
      SetProcessAI(this);
      this->m_CurrentRunSpeed = this->m_CurrentRunSpeed - this->m_nTempAddRunSpeed;
      this->m_nTempAddRunSpeed = 0;
    }
    this->m_eDoing = do_jump;
    this->m_Dir = this->m_JumpDir;
    ClearProcessAI(this);
    this->m_JumpFirstSpeed = this->m_JumpStep * 5 + -5;
    local_15 = 0x54;
    local_c = this->m_dwID;
    local_10 = this->m_DesX;
    local_14 = this->m_DesY;
    SendDataToNearRegion(this,&local_15,0xd,100,0);
    if (this->m_JumpStep < 1) {
      (this->m_Frames).nTotalFrame = 1;
    }
    else {
      (this->m_Frames).nTotalFrame = this->m_JumpStep;
    }
    (this->m_Frames).nCurrentFrame = 0;
  }
  return;
}

// ============================================================================
// KNpc::DoMagic
// Address : 0x08096e80  |  Size: 182 bytes
// Symbol  : _ZN4KNpc7DoMagicEv
// ============================================================================
/* DWARF original prototype: void DoMagic(KNpc * this) */

void __thiscall KNpc::DoMagic(KNpc *this)

{
  NPCCMD NVar1;
  int iVar2;
  
  if (this->m_eDoing == do_magic) {
    return;
  }
  iVar2 = this->m_CurrentCastSpeed_Yin;
  if (this->m_CurrentCastSpeed_Yin < this->m_CurrentCastSpeed_Yan) {
    iVar2 = this->m_CurrentCastSpeed_Yan;
  }
  iVar2 = (this->m_CastFrame * 100) / (iVar2 + 100);
  if (iVar2 < 1) {
    NVar1 = this->m_eDoing;
    (this->m_Frames).nTotalFrame = 1;
    (this->m_Frames).nCurrentFrame = 0;
  }
  else {
    NVar1 = this->m_eDoing;
    (this->m_Frames).nTotalFrame = iVar2;
    (this->m_Frames).nCurrentFrame = 0;
  }
  if (NVar1 == do_runattack) {
    SetProcessAI(this);
    this->m_CurrentRunSpeed = this->m_CurrentRunSpeed - this->m_nTempAddRunSpeed;
    this->m_nTempAddRunSpeed = 0;
  }
  this->m_eDoing = do_magic;
  ClearProcessAI(this);
  return;
}

// ============================================================================
// KNpc::DoHurt
// Address : 0x08099270  |  Size: 565 bytes
// Symbol  : _ZN4KNpc6DoHurtEi
// ============================================================================
/* DWARF original prototype: void DoHurt(KNpc * this, int nAntiHitRecover) */

void __thiscall KNpc::DoHurt(KNpc *this,int nAntiHitRecover)

{
  int iVar1;
  UINT UVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nX@[???]
                       Unresolved local var: int nY@[???] */
  if ((-1 < this->m_RegionIndex) && (1 < this->m_eDoing - do_hurt)) {
    iVar1 = this->m_CurrentHitRecover_Yan;
    iVar4 = this->m_CurrentHitRecover_Yin;
    if (iVar4 < iVar1) {
      iVar3 = iVar1 - nAntiHitRecover;
      iVar4 = iVar1;
    }
    else {
      iVar3 = iVar4 - nAntiHitRecover;
    }
    iVar5 = nAntiHitRecover;
    g_120DBG(this->m_Index,"m_CurrentHitRecover:%d - AntiHitRecover:%d = %d",iVar4,nAntiHitRecover,
             iVar3);
    iVar1 = this->m_CurrentHitRecover_Yin;
    if (this->m_CurrentHitRecover_Yin < this->m_CurrentHitRecover_Yan) {
      iVar1 = this->m_CurrentHitRecover_Yan;
    }
    if ((iVar1 - nAntiHitRecover < 100) && (UVar2 = g_Random(100), 0x31 < (int)UVar2)) {
      iVar1 = this->m_CurrentIgnoreNegativeStatePercent;
      if (0 < iVar1) {
        UVar2 = g_Random(100);
        if ((int)UVar2 < iVar1) {
          g_120DBG(this->m_Index,"IgnoreNegState(Hurt):%d%%, Ignore!",
                   this->m_CurrentIgnoreNegativeStatePercent,iVar5,iVar3);
          return;
        }
        g_120DBG(this->m_Index,"IgnoreNegState(Hurt):%d%%, Hit!",
                 this->m_CurrentIgnoreNegativeStatePercent,iVar5,iVar3);
      }
      if (this->m_eDoing == do_runattack) {
        SetProcessAI(this);
        this->m_CurrentRunSpeed = this->m_CurrentRunSpeed - this->m_nTempAddRunSpeed;
        this->m_nTempAddRunSpeed = 0;
      }
      this->m_eDoing = do_hurt;
      ClearProcessAI(this);
      iVar1 = this->m_CurrentHitRecover_Yin;
      if (this->m_CurrentHitRecover_Yin < this->m_CurrentHitRecover_Yan) {
        iVar1 = this->m_CurrentHitRecover_Yan;
      }
      iVar1 = (((100 - iVar1) + nAntiHitRecover) * this->m_HurtFrame) / 100;
      if (iVar1 < 1) {
        (this->m_Frames).nTotalFrame = 1;
      }
      else {
        (this->m_Frames).nTotalFrame = iVar1;
      }
      (this->m_Frames).nCurrentFrame = 0;
      KSubWorld::Map2Mps(::::SubWorld + this->m_SubWorldIndex,this->m_RegionIndex,this->m_MapX,
                         this->m_MapY,this->m_OffX,this->m_OffY,&local_14,&local_18);
      BroadCastNetCommand(this,do_hurt,local_14,local_18,(this->m_Frames).nTotalFrame,0);
    }
  }
  return;
}

// ============================================================================
// KNpc::ServeMove
// Address : 0x0809b200  |  Size: 626 bytes
// Symbol  : _ZN4KNpc9ServeMoveEi
// ============================================================================
/* DWARF original prototype: void ServeMove(KNpc * this, int MoveSpeed) */

void __thiscall KNpc::ServeMove(KNpc *this,int MoveSpeed)

{
  KNpcFindPath *this_00;
  NPCCMD NVar1;
  uint uVar2;
  BOOL BVar3;
  int iVar4;
  INT IVar5;
  uint uVar6;
  int iVar7;
  int local_24;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nMoveX@[???]
                       Unresolved local var: int nMoveY@[???]
                       Unresolved local var: int nMpsX@[???]
                       Unresolved local var: int nMpsY@[???] */
  NVar1 = this->m_eDoing;
  if (((1 < NVar1 - do_walk) && (NVar1 != do_hurt)) && (NVar1 != do_runattack)) {
    return;
  }
  if (MoveSpeed < 1) {
    return;
  }
  if (MoveSpeed < ::::SubWorld[this->m_SubWorldIndex].m_nCellWidth) {
    iVar7 = this->m_RegionIndex;
  }
  else {
    MoveSpeed = ::::SubWorld[this->m_SubWorldIndex].m_nCellWidth + -1;
    iVar7 = this->m_RegionIndex;
  }
  if (iVar7 < 0) {
    return;
  }
  local_14 = 0;
  local_18 = 0;
  KSubWorld::Map2Mps(::::SubWorld + this->m_SubWorldIndex,this->m_RegionIndex,this->m_MapX,
                     this->m_MapY,this->m_OffX,this->m_OffY,&local_14,&local_18);
  uVar2 = this->m_DesX - local_14;
  uVar6 = (int)uVar2 >> 0x1f;
  if (((int)((uVar2 ^ uVar6) - uVar6) < 0x1389) &&
     (uVar2 = this->m_DesY - local_18, uVar6 = (int)uVar2 >> 0x1f,
     (int)((uVar2 ^ uVar6) - uVar6) < 0x1389)) {
    this_00 = &this->m_PathFinder;
    BVar3 = KNpcFindPath::CheckDistance
                      (this_00,local_14,local_18,this->m_DesX,this->m_DesY,MoveSpeed);
    if (BVar3 == 0) {
                    /* Unresolved local var: int nCheckBarrier@[???] */
      local_24 = (this->m_DesX - local_14) * 0x400;
      iVar7 = (this->m_DesY - local_18) * 0x400;
      iVar4 = KNpcFindPath::CheckBarrier(this_00,this->m_FightMode,local_24,iVar7);
      if (iVar4 == 0) {
        KNpcFindPath::ClearSomeParameter(this_00);
        DoStand(this);
LAB_0809b3b4:
        MovePos(this,local_24,iVar7);
        return;
      }
    }
    else {
      iVar7 = KNpcFindPath::GetDir
                        (this_00,this->m_FightMode,local_14,local_18,this->m_Dir,this->m_DesX,
                         this->m_DesY,MoveSpeed,&this->m_Dir);
      if (iVar7 == 1) {
        IVar5 = g_InternalDirSinCos(::::g_nCos,this->m_Dir,0x40);
        local_24 = IVar5 * MoveSpeed;
        IVar5 = g_InternalDirSinCos(::::g_nSin,this->m_Dir,0x40);
        iVar7 = IVar5 * MoveSpeed;
        goto LAB_0809b3b4;
      }
    }
  }
                    /* Unresolved local var: int nRet@[???] */
  DoStand(this);
  return;
}

// ============================================================================
// KNpc::OnSkill
// Address : 0x0809bdb0  |  Size: 276 bytes
// Symbol  : _ZN4KNpc7OnSkillEv
// ============================================================================
/* DWARF original prototype: void OnSkill(KNpc * this) */

void __thiscall KNpc::OnSkill(KNpc *this)

{
  BOOL BVar1;
  KSkill *this_00;
  int nSkillID;
  
                    /* Unresolved local var: KSkill * pSkill@[???] */
  BVar1 = WaitForFrame(this);
  if ((BVar1 != 0) && ((this->m_Frames).nTotalFrame != 0)) {
    DoStand(this);
LAB_0809be5a:
    SetProcessAI(this);
    return;
  }
  BVar1 = IsReachFrame(this,0x3c);
  if (BVar1 != 0) {
    if (((this->m_DesX != -1) || ((0 < this->m_DesY && (-1 < ::::Npc[this->m_DesY].m_RegionIndex))))
       && (this_00 = GetActiveSkill(this), this_00 != (KSkill *)0x0)) {
      nSkillID = (*(this_00->super_ISkill)._vptr_ISkill[2])(this_00);
      BVar1 = KSkillList::IsForbitUse(&this->m_SkillList,nSkillID);
      if (BVar1 == 0) {
        KSkill::Cast(this_00,this->m_Index,this->m_DesX,this->m_DesY,0,SKILL_SLT_Npc,0);
        SetNextSkillCastTime(this,this->m_ActiveSkillID,this_00->m_ulLevel);
      }
    }
    if ((this->m_Frames).nTotalFrame == 0) goto LAB_0809be5a;
  }
  return;
}

// ============================================================================
// KNpc::CastMeleeSkill
// Address : 0x0809bfa0  |  Size: 447 bytes
// Symbol  : _ZN4KNpc14CastMeleeSkillEP6KSkill
// ============================================================================
/* DWARF original prototype: BOOL CastMeleeSkill(KNpc * this, KSkill * pSkill) */

BOOL __thiscall KNpc::CastMeleeSkill(KNpc *this,KSkill *pSkill)

{
  ulong nLevel;
  int iVar1;
  BOOL BVar2;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: BOOL bSuceess@[???] */
  switch((pSkill->super_SSkillTableData).m_eMisslesForm) {
  case SKILL_MF_COUNT:
    BVar2 = DoBlurAttack(this);
    break;
  case SKILL_MF_COUNT|SKILL_MF_Line:
    BVar2 = NewJump(this,this->m_DesX,this->m_DesY);
    if (BVar2 == 0) {
LAB_0809c074:
      RunTo(this,this->m_DesX,this->m_DesY);
      return 0;
    }
    DoJump(this);
    goto LAB_0809c0bf;
  case SKILL_MF_COUNT|SKILL_MF_Spread:
    if (this->m_DesX < 0) {
      iVar1 = this->m_DesY;
      if (0 < iVar1) {
                    /* Unresolved local var: int x@[???]
                       Unresolved local var: int y@[???] */
        KSubWorld::Map2Mps(::::SubWorld + this->m_SubWorldIndex,::::Npc[iVar1].m_RegionIndex,
                           ::::Npc[iVar1].m_MapX,::::Npc[iVar1].m_MapY,::::Npc[iVar1].m_OffX,
                           ::::Npc[iVar1].m_OffY,&local_14,&local_18);
        this->m_DesX = local_14 + 1;
        this->m_DesY = local_18;
        iVar1 = local_18;
      }
    }
    else {
      iVar1 = this->m_DesY;
    }
    BVar2 = NewJump(this,this->m_DesX,iVar1);
    if (BVar2 == 0) goto LAB_0809c074;
    DoJumpAttack(this);
LAB_0809c0bf:
    BVar2 = 1;
    goto LAB_0809bff7;
  case SKILL_MF_COUNT|SKILL_MF_Circle:
    this->m_SpecialSkillStep = 0;
    BVar2 = DoRunAttack(this);
    break;
  case SKILL_MF_COUNT|SKILL_MF_Random:
    BVar2 = DoManyAttack(this);
    break;
  case SKILL_MF_COUNT|SKILL_MF_Zone:
    BVar2 = DoMovePos(this);
    break;
  default:
    SetProcessAI(this);
    return 0;
  }
  if (BVar2 != 0) {
LAB_0809bff7:
    nLevel = pSkill->m_ulLevel;
    iVar1 = (*(pSkill->super_ISkill)._vptr_ISkill[2])(pSkill);
    SetNextSkillCastTime(this,iVar1,nLevel);
  }
  return BVar2;
}

// ============================================================================
// KNpc::DoSkill
// Address : 0x0809c320  |  Size: 693 bytes
// Symbol  : _ZN4KNpc7DoSkillEii
// ============================================================================
/* DWARF original prototype: void DoSkill(KNpc * this, int nX, int nY) */

void __thiscall KNpc::DoSkill(KNpc *this,int nX,int nY)

{
  KSkill *pSkill;
  uint uVar1;
  BOOL BVar2;
  int iVar3;
  NPCATTRIB nType;
  undefined1 local_29;
  int local_28;
  int local_24;
  DWORD local_20;
  DWORD local_1c;
  int local_18;
  undefined4 local_14;
  
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if (this->m_RegionIndex < 0) {
    return;
  }
  if (this->m_eDoing == do_skill) {
    return;
  }
  pSkill = GetActiveSkill(this);
  if (pSkill == (KSkill *)0x0) {
    return;
  }
                    /* Unresolved local var: eSkillStyle eStyle@[???] */
  if (this->m_Kind == 1) {
    if ((this->m_FightMode == 0) &&
       (iVar3 = (*(pSkill->super_ISkill)._vptr_ISkill[0x11])(pSkill), iVar3 == 0)) {
      return;
    }
    if (0 < this->m_nPlayerIdx) {
      KItemList::Abrade(&::::Player[this->m_nPlayerIdx].m_ItemList,0);
    }
    if ((0 < nY) && (nY < ::::g_GlobalSetting.m_nMaxNpcCount)) {
      this->m_nPeopleIdx = nY;
    }
  }
  uVar1 = (*(pSkill->super_ISkill)._vptr_ISkill[4])(pSkill);
  BVar2 = KSkillList::CanCast(&this->m_SkillList,this->m_ActiveSkillID,
                              ::::SubWorld[this->m_SubWorldIndex].m_dwCurrentTime,this->m_Level);
  if ((BVar2 == 0) ||
     (iVar3 = (*(pSkill->super_ISkill)._vptr_ISkill[6])(pSkill,this->m_Index,&nX,&nY), iVar3 == 0))
  {
LAB_0809c547:
    this->m_nPeopleIdx = 0;
    this->m_nObjectIdx = 0;
  }
  else {
    if (this->m_Kind == 1) {
      iVar3 = (*(pSkill->super_ISkill)._vptr_ISkill[8])(pSkill,this);
      nType = (*(pSkill->super_ISkill)._vptr_ISkill[7])(pSkill);
      BVar2 = Cost(this,nType,iVar3,0);
      if (BVar2 == 0) goto LAB_0809c547;
    }
                    /* Unresolved local var: NPC_SKILL_SYNC NetCommand@[???] */
    if (0 < this->m_nHideMode) {
      ClearHideState(this);
    }
    local_29 = 0x5a;
    local_1c = this->m_dwID;
    local_24 = this->m_ActiveSkillID;
    local_18 = KSkillList::GetCurrentLevel(&this->m_SkillList,local_24,1);
    local_14 = 0;
    if (0 < nY) {
      local_28 = nX;
      if (nX == -1) {
        local_20 = ::::Npc[nY].m_dwID;
        if (local_20 == 0) {
          return;
        }
        if (::::Npc[nY].m_SubWorldIndex != this->m_SubWorldIndex) {
          return;
        }
      }
      else {
        local_20 = nY;
      }
      this->m_SkillParam1 = nX;
      this->m_SkillParam2 = nY;
      this->m_DesX = nX;
      this->m_DesY = nY;
      SendDataToNearRegion(this,&local_29,0x19,100,0);
      if ((uVar1 < 5) || (uVar1 == 0xe)) {
        DoOrdinSkill(this,pSkill,nX,nY);
        return;
      }
      if (uVar1 == 0xd) {
        (*(pSkill->super_ISkill)._vptr_ISkill[0x18])(pSkill,this,nX,nY);
        return;
      }
      return;
    }
  }
  DoStand(this);
  return;
}

// ============================================================================
// KNpc::DoDeath
// Address : 0x0809def0  |  Size: 1392 bytes
// Symbol  : _ZN4KNpc7DoDeathEii
// ============================================================================
/* DWARF original prototype: void DoDeath(KNpc * this, int nMode, int nAttacker) */

void __thiscall KNpc::DoDeath(KNpc *this,int nMode,int nAttacker)

{
  DWORD DVar1;
  char *pcVar2;
  int iVar3;
  size_t sVar4;
  KNpc *pKVar5;
  KPlayer *pKVar6;
  int nAttacker_00;
  int local_28;
  C2S_APPLY_LEAVE_TEAM local_1d;
  undefined1 local_15;
  DWORD local_14;
  
                    /* Unresolved local var: BOOL bDeathPunish_PK10@[???]
                       Unresolved local var: int nPlayer@[???] */
                    /* Unresolved local var: KPlayer * pPlayer@[???] */
  if ((((0 < nAttacker) && (::::Npc[nAttacker].m_Kind == 2)) &&
      (::::Npc[nAttacker].m_pPartner != (KPartner *)0x0)) &&
     (pKVar6 = (::::Npc[nAttacker].m_pPartner)->m_pPlayer, pKVar6 != (KPlayer *)0x0)) {
    nAttacker = pKVar6->m_nIndex;
  }
  if (this->m_RegionIndex < 0) {
    return;
  }
  if (this->m_eDoing == do_death) {
    return;
  }
  if (this->m_Kind == 1) {
    KPlayer::RegisterProcessEvent(::::Player + this->m_nPlayerIdx,0xb);
    if (this->m_FightMode == 0) goto LAB_0809e2be;
    KPlayer::CancelTrade(::::Player + this->m_nPlayerIdx);
    KPlayer::SetLastNetOperationTime(::::Player + this->m_nPlayerIdx,::::g_SubWorldSet.m_nLoopRate);
    CmdListClear(this);
    local_28 = ::::Player[this->m_nPlayerIdx].m_bDeathPunish_PK10;
  }
  else {
    if ((this->m_Kind == 2) && (this->m_FightMode == 0)) {
LAB_0809e2be:
      this->m_CurrentLife = 1;
      return;
    }
    local_28 = 0;
  }
  KSkillAutoCast::AutoCast(&this->m_cAutoDeathSkills,this->m_Index);
  if (0 < this->m_nHideMode) {
    ClearHideState(this);
  }
  if (this->m_eDoing == do_runattack) {
    SetProcessAI(this);
    this->m_CurrentRunSpeed = this->m_CurrentRunSpeed - this->m_nTempAddRunSpeed;
    this->m_nTempAddRunSpeed = 0;
  }
  this->m_eDoing = do_death;
  ClearProcessAI(this);
  this->m_ProcessState = 0;
  if (this->m_DeathFrame < 1) {
    (this->m_Frames).nTotalFrame = 1;
  }
  else {
    (this->m_Frames).nTotalFrame = this->m_DeathFrame;
  }
  DVar1 = this->m_Kind;
  (this->m_Frames).nCurrentFrame = 0;
  this->m_Height = 0;
  if (DVar1 - 1 < 2) {
    iVar3 = 0;
LAB_0809e00e:
    pKVar5 = ::::Npc + nAttacker;
    if (pKVar5->m_Kind != 1) goto LAB_0809e030;
LAB_0809e01d:
    nAttacker_00 = pKVar5->m_nPlayerIdx;
    if (nAttacker_00 < 1) goto LAB_0809e030;
  }
  else {
    iVar3 = 0;
    pKVar5 = ::::Npc + nAttacker;
    if (pKVar5->m_Kind == 1) {
      if (0 < pKVar5->m_nPlayerIdx) {
        iVar3 = KNpcDeathCalcExp::CalcExp(&this->m_cDeathCalcExp,pKVar5->m_nPlayerIdx);
        goto LAB_0809e00e;
      }
      iVar3 = 0;
      goto LAB_0809e01d;
    }
LAB_0809e030:
    nAttacker_00 = 0;
  }
  DeathPunish(this,nMode,iVar3,nAttacker_00);
  KNpcDeathCalcExp::Clear(&this->m_cDeathCalcExp);
  if ((this->m_Kind != 1) ||
     ((iVar3 = this->m_nPlayerIdx, ::::Player[iVar3].m_nPlayerDeathType == 0 &&
      ((local_28 == 0 || (::::Npc[nAttacker].m_Kind != 1)))))) {
                    /* Unresolved local var: NPC_DEATH_SYNC NetCommand@[???] */
    local_15 = 0x57;
    local_14 = this->m_dwID;
    SendDataToNearRegion(this,&local_15,5,100,0);
    if (this->m_Kind != 1) goto LAB_0809e112;
    iVar3 = this->m_nPlayerIdx;
  }
  if (((iVar3 != 0) && (pKVar6 = ::::Player + iVar3, (pKVar6->m_cTeam).m_nFlag != 0)) &&
     (::::g_Team[(pKVar6->m_cTeam).m_nID].m_bIsAutoRelease != 0)) {
    if ((pKVar6->m_cTeam).m_nFigure == 0) {
      KPlayer::TeamAutoChangeCaption(pKVar6);
    }
    else {
                    /* Unresolved local var: C2S_APPLY_LEAVE_TEAM sApply@[???] */
      local_1d.super_tag_STEAM_PROTOCOL_HEAD.super_tagProtocolHeader.field_0 =
           (anon_union_dwarf_1b552)'S';
      local_1d.super_tag_STEAM_PROTOCOL_HEAD.wLength = 7;
      local_1d.super_tag_STEAM_PROTOCOL_HEAD.btMsgID = '\x06';
      local_1d.dwParam = 0;
      KPlayer::LeaveTeam(pKVar6,&local_1d);
    }
  }
LAB_0809e112:
  if ((this->m_Kind == 1) &&
     ((nMode != 4 ||
      (KPlayer::ExecuteScript
                 (::::Player + this->m_nPlayerIdx,"\\script\\tong\\tong.lua",
                  "ClaimWar_Death_Process",0,"d",nAttacker), this->m_Kind == 1)))) {
    iVar3 = ::::Player[this->m_nPlayerIdx].m_nPlayerDeathType;
    if (iVar3 == 0) {
      if (local_28 == 0) {
        return;
      }
      if (::::Npc[nAttacker].m_Kind != 1) {
        return;
      }
    }
    else if (local_28 == 0) {
      if (0 < iVar3) {
        ::::Player[this->m_nPlayerIdx].m_nPlayerDeathType = iVar3 + -1;
      }
      OnDeathProcess(this);
      pcVar2 = ::::G_PLAYER_26;
      sVar4 = strlen(::::G_PLAYER_26);
      KPlayerChat::SendSystemInfo
                (1,this->m_nPlayerIdx,::::K_MESSAGE_SYSTEM_ANNOUCE_HEAD,pcVar2,sVar4);
      KPlayer::Revive(::::Player + this->m_nPlayerIdx,0,0);
      return;
    }
    OnDeathProcess(this);
    iVar3 = this->m_CurrentLifeMax_Yin;
    if (this->m_CurrentLifeMax_Yin < this->m_CurrentLifeMax_Yan) {
      iVar3 = this->m_CurrentLifeMax_Yan;
    }
    this->m_CurrentLife = iVar3;
    iVar3 = this->m_CurrentManaMax_Yin;
    if (this->m_CurrentManaMax_Yin < this->m_CurrentManaMax_Yan) {
      iVar3 = this->m_CurrentManaMax_Yan;
    }
    this->m_CurrentMana = iVar3;
    pcVar2 = ::::G_PLAYER_26;
    this->m_CurrentStamina = this->m_CurrentStaminaMax;
    sVar4 = strlen(pcVar2);
    KPlayerChat::SendSystemInfo(1,this->m_nPlayerIdx,::::K_MESSAGE_SYSTEM_ANNOUCE_HEAD,pcVar2,sVar4)
    ;
    KPlayer::Revive(::::Player + this->m_nPlayerIdx,2,0);
    KPlayer::ExecuteScript
              (::::Player + this->m_nPlayerIdx,"\\script\\global\\pk10_deathpunish.lua","main",0,"")
    ;
  }
  return;
}

// ============================================================================
// KNpc::CalcDamage
// Address : 0x0809e790  |  Size: 2693 bytes
// Symbol  : _ZN4KNpc10CalcDamageEiii11DAMAGE_TYPEiP21NPC_CALC_DAMAGE_PARAMPiii
// ============================================================================
/* DWARF original prototype: BOOL CalcDamage(KNpc * this, int nAttacker, int nMin, int nMax,
   DAMAGE_TYPE nType, BOOL bIsMelee, NPC_CALC_DAMAGE_PARAM * pCALCDamage_Param, int * nRealDamage,
   int nDoHurt, BOOL bStateHurt) */

BOOL __thiscall
KNpc::CalcDamage(KNpc *this,int nAttacker,int nMin,int nMax,DAMAGE_TYPE nType,BOOL bIsMelee,
                NPC_CALC_DAMAGE_PARAM *pCALCDamage_Param,int *nRealDamage,int nDoHurt,
                BOOL bStateHurt)

{
  KPartner *pKVar1;
  int *piVar2;
  UINT UVar3;
  int *piVar4;
  int iVar5;
  int iVar6;
  uint uVar7;
  int iVar8;
  int iVar9;
  int local_1c;
  int local_18;
  
                    /* Unresolved local var: int nAvgDamage@[???]
                       Unresolved local var: int nRes@[???]
                       Unresolved local var: int nDamageRange@[???]
                       Unresolved local var: int nDamage@[???]
                       Unresolved local var: int nAttackAntiRes@[???]
                       Unresolved local var: KNpc * pAttackNpc@[???] */
  if ((((this->m_eDoing == do_death) || (this->m_eDoing == do_revive)) || (this->m_RegionIndex < 0))
     || (::::Npc[nAttacker].m_Index == 0)) {
    return 0;
  }
  if (nMax + nMin < 1) {
    return 1;
  }
  UVar3 = nMax - nMin;
  if ((int)UVar3 < 0) {
    UVar3 = g_Random(-UVar3);
    local_1c = UVar3 + nMax;
  }
  else {
    UVar3 = g_Random(UVar3);
    local_1c = UVar3 + nMin;
  }
  if (local_1c < 1) {
    return 1;
  }
  if (this->m_bIgnoreDamage != 0) {
    return 0;
  }
  local_18 = 0;
  uVar7 = (uint)(::::Npc + nAttacker) & (::::Npc[nAttacker].m_Index < 1) - 1;
  switch(nType) {
  case damage_physics:
    iVar6 = this->m_CurrentPhysicsResist_Yin;
    iVar8 = iVar6;
    if (uVar7 != 0) {
      iVar8 = iVar6 - *(int *)(uVar7 + 0x12a8);
      g_120DBG(this->m_Index,"m_CurrentPhysics:%d - AntiRes:%d = %d",iVar6,*(int *)(uVar7 + 0x12a8),
               iVar8);
    }
    if (iVar8 < this->m_CurrentPhysicsResist_Yan) {
      iVar8 = this->m_CurrentPhysicsResist_Yan;
    }
    local_18 = CalcCurRes(this,iVar8,this->m_CurrentPhysicsResistMax - *(int *)(uVar7 + 0x12d0));
    if (0x5f < local_18) {
      local_18 = 0x5f;
    }
    g_MagicAttrib_DebugOut
              (nAttacker,"<color=yellow>enemy last PhysicsRes is <color=green>%d",local_18);
    break;
  case damage_fire:
    iVar6 = this->m_CurrentFireResist_Yin;
    iVar8 = iVar6;
    if (uVar7 != 0) {
      iVar8 = iVar6 - *(int *)(uVar7 + 0x12b0);
      g_120DBG(this->m_Index,"m_CurrentFireResist:%d - AntiRes:%d = %d",iVar6,
               *(int *)(uVar7 + 0x12b0),iVar8);
    }
    if (iVar8 < this->m_CurrentFireResist_Yan) {
      iVar8 = this->m_CurrentFireResist_Yan;
    }
    local_18 = CalcCurRes(this,iVar8,this->m_CurrentFireResistMax - *(int *)(uVar7 + 0x12d8));
    if (0x5f < local_18) {
      local_18 = 0x5f;
    }
    g_MagicAttrib_DebugOut(nAttacker,"<color=yellow>enemy last FireRes is <color=green>%d",local_18)
    ;
    break;
  case damage_cold:
    iVar6 = this->m_CurrentColdResist_Yin;
    iVar8 = iVar6;
    if (uVar7 != 0) {
      iVar8 = iVar6 - *(int *)(uVar7 + 0x12b8);
      g_120DBG(this->m_Index,"m_CurrentColdResist:%d - AntiRes:%d = %d",iVar6,
               *(int *)(uVar7 + 0x12b8),iVar8);
    }
    if (iVar8 < this->m_CurrentColdResist_Yan) {
      iVar8 = this->m_CurrentColdResist_Yan;
    }
    local_18 = CalcCurRes(this,iVar8,this->m_CurrentColdResistMax - *(int *)(uVar7 + 0x12e0));
    if (0x5f < local_18) {
      local_18 = 0x5f;
    }
    g_MagicAttrib_DebugOut(nAttacker,"<color=yellow>enemy last ColdRes is <color=green>%d",local_18)
    ;
    break;
  case damage_light:
    iVar6 = this->m_CurrentLightResist_Yin;
    iVar8 = iVar6;
    if (uVar7 != 0) {
      iVar8 = iVar6 - *(int *)(uVar7 + 0x12c0);
      g_120DBG(this->m_Index,"m_CurrentLightResist:%d - AntiRes:%d = %d",iVar6,
               *(int *)(uVar7 + 0x12c0),iVar8);
    }
    if (iVar8 < this->m_CurrentLightResist_Yan) {
      iVar8 = this->m_CurrentLightResist_Yan;
    }
    local_18 = CalcCurRes(this,iVar8,this->m_CurrentLightResistMax - *(int *)(uVar7 + 0x12e8));
    if (0x5f < local_18) {
      local_18 = 0x5f;
    }
    g_MagicAttrib_DebugOut
              (nAttacker,"<color=yellow>enemy last LightRes is <color=green>%d",local_18);
    break;
  case damage_poison:
    g_DebugLog(::::L_NPC_0,this->Name,local_1c);
    iVar6 = this->m_CurrentPoisonResist_Yin;
    iVar8 = iVar6;
    if (uVar7 != 0) {
      iVar8 = iVar6 - *(int *)(uVar7 + 0x12c8);
      g_120DBG(this->m_Index,"m_CurrentPoisonResist:%d - AntiRes:%d = %d",iVar6,
               *(int *)(uVar7 + 0x12c8),iVar8);
    }
    if (iVar8 < this->m_CurrentPoisonResist_Yan) {
      iVar8 = this->m_CurrentPoisonResist_Yan;
    }
    local_18 = CalcCurRes(this,iVar8,this->m_CurrentPoisonResistMax - *(int *)(uVar7 + 0x12f0));
    if (0x5f < local_18) {
      local_18 = 0x5f;
    }
    g_MagicAttrib_DebugOut
              (nAttacker,"<color=yellow>enemy last PoisonRes is <color=green>%d",local_18);
    break;
  case damage_magic:
    g_DebugLog(::::L_NPC_1,this->Name,local_1c);
    local_18 = 0;
    break;
  case damage_return:
    local_18 = this->m_CurrentReturnResist;
    if (0x5f < local_18) {
      local_18 = 0x5f;
    }
  }
  iVar6 = this->m_CurrentStaticMagicShield;
  if (0 < iVar6) {
                    /* Unresolved local var: vector<int,std::allocator<int>_> *
                       pAttribConstData@[???] */
    if (local_1c < iVar6) {
      this->m_CurrentStaticMagicShield = iVar6 - local_1c;
      g_120DBG(nAttacker,this->m_Index,"StaticMagicShield: Use=%d Rest=%d",local_1c,iVar6 - local_1c
              );
      return 1;
    }
    g_120DBG(nAttacker,this->m_Index,"StaticMagicShield: Use=%d Rest=0",iVar6);
    piVar2 = ::::g_AttribConstData[0xcb].super__Vector_base<int,std::allocator<int>_>._M_impl.
             _M_finish;
    piVar4 = ::::g_AttribConstData[0xcb].super__Vector_base<int,std::allocator<int>_>._M_impl.
             _M_start;
    local_1c = local_1c - this->m_CurrentStaticMagicShield;
                    /* Unresolved local var: int i@[???] */
    this->m_CurrentStaticMagicShield = 0;
    iVar6 = (int)piVar2 - (int)piVar4 >> 2;
    iVar8 = iVar6 + -1;
    if (-1 < iVar8) {
      iVar6 = iVar6 * 4;
      while( true ) {
        iVar6 = iVar6 + -4;
        RemoveStateSkillEffect(this,*(int *)(iVar6 + (int)piVar4),1);
        iVar8 = iVar8 + -1;
        if (iVar8 < 0) break;
        piVar4 = ::::g_AttribConstData[0xcb].super__Vector_base<int,std::allocator<int>_>._M_impl.
                 _M_start;
      }
    }
  }
  if (((this->m_CurrentDynamicMagicShield < 1) ||
      (pCALCDamage_Param == (NPC_CALC_DAMAGE_PARAM *)0x0)) ||
     ((pCALCDamage_Param->nTotalDamage < 1 ||
      (local_1c = local_1c -
                  (this->m_CurrentDynamicMagicShield * (nMax + nMin >> 1)) /
                  pCALCDamage_Param->nTotalDamage, 0 < local_1c)))) {
    if (20000000 < local_1c) {
      iVar6 = (local_1c / 100) * (100 - local_18);
      goto LAB_0809e9eb;
    }
  }
  else {
    local_1c = 1;
  }
  iVar6 = (local_1c * (100 - local_18)) / 100;
LAB_0809e9eb:
  if (iVar6 != 0) {
    if ((0 < nAttacker) && (nType != damage_return)) {
                    /* Unresolved local var: int nRetPercent@[???]
                       Unresolved local var: int nRetPoint@[???] */
      if (bStateHurt == 0) {
        if (bIsMelee == 0) {
          iVar8 = (iVar6 * this->m_CurrentRangeDmgRetPercent) / 100 + this->m_CurrentRangeDmgRet;
        }
        else {
          iVar8 = (iVar6 * this->m_CurrentMeleeDmgRetPercent) / 100 + this->m_CurrentMeleeDmgRet;
        }
      }
      else {
        iVar8 = 0;
        if (nType == damage_poison) {
          iVar5 = this->m_CurrentPoisonDmgRet;
          iVar9 = this->m_CurrentPoisonDmgRetPercent;
          if (iVar5 == 0 && iVar9 == 0) {
            iVar8 = (iVar9 * iVar6) / 100 + iVar5;
          }
          else {
            iVar8 = (iVar6 * iVar9) / 100 + iVar5;
            g_120DBG(this->m_Index,nAttacker,"ReturnPosion: %d + %d * %d%% = %d",iVar5,iVar6,iVar9,
                     iVar8);
          }
        }
      }
      CalcDamage(::::Npc + nAttacker,this->m_Index,iVar8,iVar8,damage_return,0,
                 (NPC_CALC_DAMAGE_PARAM *)0x0,(int *)0x0,0,0);
    }
    if ((this->m_Kind - 1 < 2) && (::::Npc[nAttacker].m_Kind - 1 < 2)) {
      iVar6 = (iVar6 * ::::NpcSet.m_nPKDamageRate) / 100;
    }
    if (((0 < iVar6) && (this->m_Kind == 1)) &&
       (::::Player[this->m_nPlayerIdx].m_bDamageCounter != 0)) {
      ::::Player[this->m_nPlayerIdx].m_nCurDamageCount =
           ::::Player[this->m_nPlayerIdx].m_nCurDamageCount + iVar6;
    }
    this->m_nLastDamageIdx = nAttacker;
    iVar8 = this->m_CurrentPoison2Mana;
    if ((iVar8 != 0) && (nType == damage_poison)) {
      iVar9 = this->m_CurrentMana - (iVar6 * iVar8) / 100;
      this->m_CurrentMana = iVar9;
      iVar5 = this->m_CurrentManaMax_Yin;
      if (this->m_CurrentManaMax_Yin < this->m_CurrentManaMax_Yan) {
        iVar5 = this->m_CurrentManaMax_Yan;
      }
      if (iVar5 < iVar9) {
        this->m_CurrentMana = iVar5;
      }
      else if (iVar9 < 0) {
        this->m_CurrentMana = 0;
      }
      g_120DBG(this->m_Index,"Posion2Mana: %d * %d%% = %d",iVar6,iVar8,(iVar6 * iVar8) / 100);
    }
    if (0 < iVar6) {
      iVar8 = this->m_CurrentSorbDamagePercent_Yin;
      if (this->m_CurrentSorbDamagePercent_Yin < this->m_CurrentSorbDamagePercent_Yan) {
        iVar8 = this->m_CurrentSorbDamagePercent_Yan;
      }
      if (0 < iVar8) {
                    /* Unresolved local var: int nOldDamge@[???] */
        iVar6 = iVar6 - (iVar8 * iVar6) / 1000;
      }
    }
    g_DebugLog(::::L_NPC_4,this->Name,this->m_CurrentManaShield);
    if (0 < this->m_CurrentManaShield) {
                    /* Unresolved local var: int nManaDamage@[???] */
      iVar8 = (this->m_CurrentManaShield * iVar6) / 100;
      iVar5 = this->m_CurrentMana - iVar8;
      this->m_CurrentMana = iVar5;
      if (iVar5 < 0) {
        this->m_CurrentMana = 0;
      }
      else {
        iVar6 = iVar6 - iVar8;
      }
    }
    if (1 < this->m_Kind - 1) {
      if (::::Npc[nAttacker].m_Kind == 1) {
        if (0 < ::::Npc[nAttacker].m_nPlayerIdx) {
          iVar8 = this->m_CurrentLife;
          if (0 < this->m_CurrentLife - iVar6) {
            iVar8 = iVar6;
          }
          KNpcDeathCalcExp::AddDamage(&this->m_cDeathCalcExp,::::Npc[nAttacker].m_nPlayerIdx,iVar8);
        }
      }
      else if (((::::Npc[nAttacker].m_Kind == 2) &&
               (pKVar1 = ::::Npc[nAttacker].m_pPartner, pKVar1 != (KPartner *)0x0)) &&
              ((pKVar1->m_eType == type_fightnpc && (pKVar1->m_pPlayer != (KPlayer *)0x0)))) {
        iVar8 = this->m_CurrentLife;
        if (0 < this->m_CurrentLife - iVar6) {
          iVar8 = iVar6;
        }
        KNpcDeathCalcExp::AddDamage(&this->m_cDeathCalcExp,pKVar1->m_pPlayer->m_nPlayerIndex,iVar8);
      }
    }
    if (nRealDamage != (int *)0x0) {
      *nRealDamage = iVar6;
    }
    this->m_CurrentLife = this->m_CurrentLife - iVar6;
    if (0 < iVar6) {
                    /* Unresolved local var: int nLessLife@[???] */
      iVar5 = (iVar6 * this->m_CurrentDamage2Mana) / 100 + this->m_CurrentMana;
      this->m_CurrentMana = iVar5;
      iVar8 = this->m_CurrentManaMax_Yin;
      if (this->m_CurrentManaMax_Yin < this->m_CurrentManaMax_Yan) {
        iVar8 = this->m_CurrentManaMax_Yan;
      }
      if (iVar8 < iVar5) {
        this->m_CurrentMana = iVar8;
      }
      else if (iVar5 < 0) {
        this->m_CurrentMana = 0;
      }
      iVar8 = this->m_CurrentLifeMax_Yin;
      if (this->m_CurrentLifeMax_Yin < this->m_CurrentLifeMax_Yan) {
        iVar8 = this->m_CurrentLifeMax_Yan;
      }
      iVar5 = this->m_CurrentLife;
      iVar8 = (int)(((uint)(iVar8 >> 0x1f) >> 0x1e) + iVar8) >> 2;
      if (((iVar5 < iVar8) && (0 < iVar5)) && (iVar8 <= iVar6 + iVar5)) {
        KSkillAutoCast::AutoCast(&this->m_cAutoRescueSkills,this->m_Index);
      }
      UVar3 = g_Random(100);
      if ((int)UVar3 < nDoHurt) {
        DoHurt(this,::::Npc[nAttacker].m_cAntiHitRecover.nCurrentData);
      }
    }
    if (this->m_CurrentLife < 1) {
      KilledByNpc(this,nAttacker);
      return 0;
    }
    iVar6 = this->m_CurrentLifeMax_Yin;
    if (this->m_CurrentLifeMax_Yin < this->m_CurrentLifeMax_Yan) {
      iVar6 = this->m_CurrentLifeMax_Yan;
    }
    if (iVar6 < this->m_CurrentLife) {
      this->m_CurrentLife = iVar6;
      return 1;
    }
  }
  return 1;
}

// ============================================================================
// KNpc::SetStateSkillEffect
// Address : 0x080a11b0  |  Size: 3099 bytes
// Symbol  : _ZN4KNpc19SetStateSkillEffectEiiiPK12KMagicAttribiiiiiii
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int SetStateSkillEffect(KNpc * this, int nLauncher, int nSkillID, int
   nLevel, KMagicAttrib * pData, int nDataNum, int nTime, BOOL bForce, int nStateType, int
   nTrueTime, BOOL bReturn, BOOL bNoClearOnDeath) */

int __thiscall
KNpc::SetStateSkillEffect
          (KNpc *this,int nLauncher,int nSkillID,int nLevel,KMagicAttrib *pData,int nDataNum,
          int nTime,BOOL bForce,int nStateType,int nTrueTime,BOOL bReturn,BOOL bNoClearOnDeath)

{
  ulong uVar1;
  int iVar2;
  KPlayer *this_00;
  int *piVar3;
  UINT UVar4;
  int iVar5;
  int iVar6;
  undefined1 *puVar7;
  KNode *pKVar8;
  KNode **ppKVar9;
  KSkill *pKVar10;
  KNode *pKVar11;
  KNode *pKVar12;
  undefined1 local_res0;
  KNode *local_198;
  KNode *local_194;
  KSkill *local_184;
  KSkill *local_180;
  int local_178;
  int local_174;
  undefined1 local_164;
  ushort local_163;
  DWORD local_161;
  int local_15d;
  int local_159;
  int local_155;
  undefined1 local_151;
  undefined4 local_150 [4];
  undefined1 local_140 [304];
  
                    /* Unresolved local var: KStateNode * pNode@[???]
                       Unresolved local var: KMagicAttrib * pTemp@[???]
                       Unresolved local var: KSkill * pOrdinSkill@[???] */
  if ((nLevel < 1) || (nSkillID < 1)) {
    return -1;
  }
  if (nDataNum < 0x14) {
    iVar6 = this->m_CurrentStatusImmunity;
  }
  else {
    nDataNum = 0x14;
    iVar6 = this->m_CurrentStatusImmunity;
  }
  if (((iVar6 != 0) && (this->m_Index != nLauncher)) &&
     (iVar6 = this->m_CurrentReturnSkillPercent, 0 < iVar6)) {
    UVar4 = g_Random(100);
    if ((int)UVar4 < iVar6) {
      g_120DBG(this->m_Index,nLauncher,&DAT_0824eb80,this->m_CurrentReturnSkillPercent);
      uVar1 = *::::g_AttribConstData[0xc0].super__Vector_base<int,std::allocator<int>_>._M_impl.
               _M_start;
      if (0 < (int)uVar1) {
                    /* Unresolved local var: KSkill * pSkill@[???] */
        if (0x7ce < uVar1 - 1) {
          return 0;
        }
        local_184 = ::::g_SkillManager.m_pOrdinSkill[uVar1 - 1][0];
        if ((local_184 == (KSkill *)0x0) &&
           (local_184 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar1,1),
           local_184 == (KSkill *)0x0)) {
          return 0;
        }
        iVar6 = ::::g_AttribConstData[0xc0].super__Vector_base<int,std::allocator<int>_>._M_impl.
                _M_start[1];
        iVar2 = local_184->m_nStateAttribsNum;
        iVar5 = (*(local_184->super_ISkill)._vptr_ISkill[2])(local_184);
        SetStateSkillEffect(this,this->m_Index,iVar5,1,local_184->m_StateAttribs,iVar2,iVar6,0,0,0,0
                            ,0);
      }
      SetStateSkillEffect(::::Npc + nLauncher,this->m_Index,nSkillID,nLevel,pData,nDataNum,nTime,
                          bForce,nStateType,nTrueTime,1,0);
    }
    else {
      g_120DBG(this->m_Index,nLauncher,&DAT_0824eb96,this->m_CurrentReturnSkillPercent);
    }
  }
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if (((0 < this->m_CurrentIgnoreNegativeStatePercent) && (nSkillID - 1U < 1999)) &&
     ((nLevel < 0x40 &&
      (((pKVar10 = *(KSkill **)
                    (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                    (nSkillID * 0x40 + nLevel) * 4 + 0xc), pKVar10 != (KSkill *)0x0 ||
        (pKVar10 = KSkillManager::InstanceSkill(&::::g_SkillManager,nSkillID,nLevel),
        pKVar10 != (KSkill *)0x0)) &&
       (iVar6 = (*(pKVar10->super_ISkill)._vptr_ISkill[0xb])(pKVar10), iVar6 != 0)))))) {
    iVar6 = this->m_CurrentIgnoreNegativeStatePercent;
    UVar4 = g_Random(100);
    if ((int)UVar4 < iVar6) {
      g_120DBG(nLauncher,this->m_Index,&LAB_0824f00c,this->m_CurrentIgnoreNegativeStatePercent);
      return 0;
    }
    g_120DBG(nLauncher,this->m_Index,&LAB_0824f02c,this->m_CurrentIgnoreNegativeStatePercent);
  }
  if ((::::g_bIgnoreSkills[nSkillID] != 0) && (iVar6 = this->m_CurrentIgnoreSkillPercent, 0 < iVar6)
     ) {
    UVar4 = g_Random(100);
    if ((int)UVar4 < iVar6) {
      g_120DBG(nLauncher,this->m_Index,&DAT_0824ebac,this->m_CurrentIgnoreSkillPercent);
      uVar1 = *::::g_AttribConstData[0xbf].super__Vector_base<int,std::allocator<int>_>._M_impl.
               _M_start;
      if ((int)uVar1 < 1) {
        return 0;
      }
                    /* Unresolved local var: KSkill * pSkill@[???] */
      if (0x7ce < uVar1 - 1) {
        return 0;
      }
      pKVar10 = ::::g_SkillManager.m_pOrdinSkill[uVar1 - 1][0];
      if ((pKVar10 == (KSkill *)0x0) &&
         (pKVar10 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar1,1),
         pKVar10 == (KSkill *)0x0)) {
        return 0;
      }
      iVar6 = ::::g_AttribConstData[0xbf].super__Vector_base<int,std::allocator<int>_>._M_impl.
              _M_start[1];
      iVar2 = pKVar10->m_nStateAttribsNum;
      iVar5 = (*(pKVar10->super_ISkill)._vptr_ISkill[2])(pKVar10);
      SetStateSkillEffect(this,this->m_Index,iVar5,1,pKVar10->m_StateAttribs,iVar2,iVar6,0,0,0,0,0);
      return 0;
    }
    g_120DBG(nLauncher,this->m_Index,&DAT_0824ebc2,this->m_CurrentIgnoreSkillPercent);
  }
  if (((::::g_bReturnSkills[nSkillID] != 0) && (bReturn == 0)) &&
     (iVar6 = this->m_CurrentReturnSkillPercent, 0 < iVar6)) {
    UVar4 = g_Random(100);
    if ((int)UVar4 < iVar6) {
      g_120DBG(this->m_Index,nLauncher,&DAT_0824eb80,this->m_CurrentReturnSkillPercent);
      uVar1 = *::::g_AttribConstData[0xc0].super__Vector_base<int,std::allocator<int>_>._M_impl.
               _M_start;
      if (0 < (int)uVar1) {
                    /* Unresolved local var: KSkill * pSkill@[???] */
        if (0x7ce < uVar1 - 1) {
          return 0;
        }
        local_180 = ::::g_SkillManager.m_pOrdinSkill[uVar1 - 1][0];
        if ((local_180 == (KSkill *)0x0) &&
           (local_180 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar1,1),
           local_180 == (KSkill *)0x0)) {
          return 0;
        }
        iVar6 = ::::g_AttribConstData[0xc0].super__Vector_base<int,std::allocator<int>_>._M_impl.
                _M_start[1];
        iVar2 = local_180->m_nStateAttribsNum;
        iVar5 = (*(local_180->super_ISkill)._vptr_ISkill[2])(local_180);
        SetStateSkillEffect(this,this->m_Index,iVar5,1,local_180->m_StateAttribs,iVar2,iVar6,0,0,0,0
                            ,0);
      }
      SetStateSkillEffect(::::Npc + nLauncher,this->m_Index,nSkillID,nLevel,pData,nDataNum,nTime,
                          bForce,nStateType,nTrueTime,1,0);
    }
    else {
      g_120DBG(this->m_Index,nLauncher,&DAT_0824eb96,this->m_CurrentReturnSkillPercent);
    }
  }
  this->m_nLastCollisionNpcIdx = nLauncher;
  if (((this->m_Kind == 1) || (this->m_Kind == 2)) &&
     ((pData != (KMagicAttrib *)0x0 && (-1 < nDataNum)))) {
    puVar7 = local_140;
    do {
                    /* Unresolved local var: STATE_EFFECT_SYNC Sync@[???] */
      *(undefined4 *)(puVar7 + -0x10) = 0;
      *(undefined4 *)(puVar7 + -4) = 0;
      *(undefined4 *)(puVar7 + -8) = 0;
      *(undefined4 *)(puVar7 + -0xc) = 0;
      puVar7 = puVar7 + 0x10;
    } while (puVar7 != &local_res0);
    local_164 = 0x87;
    local_161 = this->m_dwID;
    local_159 = nLevel;
    local_15d = nSkillID;
    local_151 = (undefined1)bNoClearOnDeath;
    local_155 = nTime;
    memcpy(local_150,pData,nDataNum << 4);
    local_163 = (0x14 - (short)nDataNum) * -0x10 + 0x153;
    if (this->m_Kind == 1) {
      KPlayer::SendData(::::Player + this->m_nPlayerIdx,&local_164,local_163 + 1);
    }
    else if (((this->m_Kind == 2) && (this->m_pPartner != (KPartner *)0x0)) &&
            (this_00 = this->m_pPartner->m_pPlayer, this_00 != (KPlayer *)0x0)) {
      KPlayer::SendData(this_00,&local_164,local_163 + 1);
    }
  }
  pKVar8 = (this->m_StateSkillList).m_pHead;
  while( true ) {
    if (pKVar8 == (KNode *)0x0) {
      if (nTime == 0) {
        return 0;
      }
      pKVar8 = operator_new(0x170);
      pKVar8->m_pNext = (KNode *)0x0;
      pKVar8->m_pPrev = (KNode *)0x0;
      pKVar8->m_pList = (KList *)0x0;
      pKVar8->_vptr_KNode = (_func_int_varargs **)&PTR__KStateNode_0824f1b8;
      ppKVar9 = &pKVar8[3].m_pNext;
      do {
        ppKVar9[-4] = (KNode *)0x0;
        ((KNode *)(ppKVar9 + -1))->_vptr_KNode = (_func_int_varargs **)0x0;
        ppKVar9[-2] = (KNode *)0x0;
        ppKVar9[-3] = (KNode *)0x0;
        ppKVar9 = ppKVar9 + 4;
      } while (ppKVar9 != &pKVar8[0x17].m_pNext);
      pKVar8[1].m_pPrev = (KNode *)0x0;
      pKVar8[1].m_pNext = (KNode *)0x0;
      pKVar8[1]._vptr_KNode = (_func_int_varargs **)0x0;
      pKVar8[0x16].m_pNext = (KNode *)0x0;
      *(undefined1 *)&pKVar8[1].m_pList = 0;
      pKVar8[2]._vptr_KNode = (_func_int_varargs **)0x0;
      memset(&pKVar8[2].m_pNext,0,0x140);
      pKVar8[1]._vptr_KNode = (_func_int_varargs **)nSkillID;
      pKVar8[1].m_pNext = (KNode *)nLevel;
      pKVar8[1].m_pPrev = (KNode *)nTime;
      *(undefined1 *)&pKVar8[1].m_pList = (undefined1)nStateType;
                    /* Unresolved local var: KSkill * pSkill@[???] */
      pKVar8[2]._vptr_KNode = (_func_int_varargs **)nTrueTime;
      pKVar8[0x16].m_pList = (KList *)bNoClearOnDeath;
      if (((nSkillID - 1U < 1999) && (nLevel < 0x40)) &&
         ((pKVar10 = *(KSkill **)
                      (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                      (nSkillID * 0x40 + nLevel) * 4 + 0xc), pKVar10 != (KSkill *)0x0 ||
          (pKVar10 = KSkillManager::InstanceSkill(&::::g_SkillManager,nSkillID,nLevel),
          pKVar10 != (KSkill *)0x0)))) {
        pKVar8[0x16].m_pNext = (KNode *)(pKVar10->super_SSkillTableData).m_nStateSpecialId;
        pKVar8[0x16].m_pPrev = (KNode *)(pKVar10->super_SSkillTableData).m_nStatePriority;
      }
      else {
        pKVar8[0x16].m_pNext = (KNode *)0x0;
      }
      AddStateInfo(this,(int)pKVar8[0x16].m_pNext,(int)pKVar8[0x16].m_pPrev);
                    /* Unresolved local var: int i@[???] */
      if (0 < nDataNum) {
        iVar6 = 0;
        pKVar11 = pKVar8;
        do {
          iVar6 = iVar6 + 1;
          ModifyAttrib(this,nLauncher,pData,0);
          pKVar11[2].m_pNext = (KNode *)pData->nAttribType;
          pKVar11[2].m_pPrev = (KNode *)-pData->nValue[0];
          pKVar11[2].m_pList = (KList *)-pData->nValue[1];
          piVar3 = pData->nValue;
          pData = pData + 1;
          pKVar11[3]._vptr_KNode = (_func_int_varargs **)-piVar3[2];
          pKVar11 = pKVar11 + 1;
        } while (iVar6 != nDataNum);
      }
      if (pKVar8->m_pList != (KList *)0x0) {
        KList::Remove(pKVar8->m_pList,pKVar8->m_pPrev,pKVar8->m_pNext,pKVar8);
      }
      KList::Insert(&this->m_StateSkillList,(this->m_StateSkillList).m_pTail,(KNode *)0x0,pKVar8);
      return 0;
    }
    if (pKVar8[1]._vptr_KNode == (_func_int_varargs **)nSkillID) break;
    pKVar8 = pKVar8->m_pNext;
  }
                    /* Unresolved local var: int nLastLeftTime@[???] */
  pKVar11 = pKVar8[1].m_pPrev;
  if (nTime == 0) {
    pKVar8[1].m_pPrev = (KNode *)0x0;
    return (int)pKVar11;
  }
  if ((bForce != 0) || (nStateType != 0)) {
                    /* Unresolved local var: int i@[???] */
    if (0 < nDataNum) {
      local_198 = pKVar8 + 2;
      local_178 = 0;
      pKVar12 = pKVar8;
      do {
        ModifyAttrib(this,nLauncher,(KMagicAttrib *)&local_198->m_pNext,1);
        ModifyAttrib(this,nLauncher,pData,0);
        local_178 = local_178 + 1;
        local_198 = local_198 + 1;
        pKVar12[2].m_pNext = (KNode *)pData->nAttribType;
        pKVar12[2].m_pPrev = (KNode *)-pData->nValue[0];
        pKVar12[2].m_pList = (KList *)-pData->nValue[1];
        piVar3 = pData->nValue;
        pData = pData + 1;
        pKVar12[3]._vptr_KNode = (_func_int_varargs **)-piVar3[2];
        pKVar12 = pKVar12 + 1;
      } while (local_178 != nDataNum);
    }
    pKVar8[1].m_pNext = (KNode *)nLevel;
    *(undefined1 *)&pKVar8[1].m_pList = (undefined1)nStateType;
    pKVar8[2]._vptr_KNode = (_func_int_varargs **)nTrueTime;
    pKVar8[0x16].m_pList = (KList *)bNoClearOnDeath;
    if (nStateType != 0) {
      pKVar8[1].m_pPrev = (KNode *)nTime;
      return (int)pKVar11;
    }
    return (int)pKVar11;
  }
  if (pKVar8[1].m_pNext == (KNode *)nLevel) {
    pKVar8[1].m_pPrev = (KNode *)nTime;
    return (int)pKVar11;
  }
  if (nLevel <= (int)pKVar8[1].m_pNext) {
    return (int)pKVar11;
  }
                    /* Unresolved local var: int i@[???] */
  if (0 < nDataNum) {
    local_194 = pKVar8 + 2;
    local_174 = 0;
    pKVar12 = pKVar8;
    do {
      ModifyAttrib(this,nLauncher,(KMagicAttrib *)&local_194->m_pNext,1);
      ModifyAttrib(this,nLauncher,pData,0);
      local_174 = local_174 + 1;
      local_194 = local_194 + 1;
      pKVar12[2].m_pNext = (KNode *)pData->nAttribType;
      pKVar12[2].m_pPrev = (KNode *)-pData->nValue[0];
      pKVar12[2].m_pList = (KList *)-pData->nValue[1];
      piVar3 = pData->nValue;
      pData = pData + 1;
      pKVar12[3]._vptr_KNode = (_func_int_varargs **)-piVar3[2];
      pKVar12 = pKVar12 + 1;
    } while (local_174 != nDataNum);
  }
  pKVar8[1].m_pNext = (KNode *)nLevel;
  return (int)pKVar11;
}

// ============================================================================
// KNpc::ReceiveDamage
// Address : 0x080a1dd0  |  Size: 4158 bytes
// Symbol  : _ZN4KNpc13ReceiveDamageEiiiPvii12NPC_RELATIONi
// ============================================================================
/* DWARF original prototype: BOOL ReceiveDamage(KNpc * this, int nLauncher, int nSeries, BOOL
   bIsMelee, void * pData, BOOL bUseAR, int nDoHurt, NPC_RELATION eRelation, int nSkillID) */

BOOL __thiscall
KNpc::ReceiveDamage(KNpc *this,int nLauncher,int nSeries,BOOL bIsMelee,void *pData,BOOL bUseAR,
                   int nDoHurt,NPC_RELATION eRelation,int nSkillID)

{
  double dVar1;
  KNpc *pKVar2;
  KNpc *pKVar3;
  anon_enum_dwarf_32eaf8 aVar4;
  BOOL BVar5;
  UINT UVar6;
  int iVar7;
  uint uVar8;
  KSkill *pKVar9;
  int iVar10;
  int iVar11;
  int iVar12;
  int *piVar13;
  void *pvVar14;
  int iVar15;
  KMagicAttrib *pAttrib;
  KMagicAttrib *pKVar16;
  int local_64;
  int local_60;
  int local_5c;
  int local_58;
  int local_54;
  int local_4c;
  int local_30;
  NPC_CALC_DAMAGE_PARAM local_1c;
  int local_18 [2];
  
                    /* Unresolved local var: int nEnhanceHit@[???]
                       Unresolved local var: int nDamageRate@[???]
                       Unresolved local var: int nNpcType@[???]
                       Unresolved local var: int nRealTotaltDamage@[???]
                       Unresolved local var: int nTempRealDamage@[???]
                       Unresolved local var: int nCastTotalMinDamge@[???]
                       Unresolved local var: int nCastTotalMaxDamge@[???]
                       Unresolved local var: KMagicAttrib * pTemp@[???]
                       Unresolved local var: int nTotalDamage@[???]
                       Unresolved local var: NPC_CALC_DAMAGE_PARAM CALC_DAMAGE_PARAM@[???]
                       Unresolved local var: int nSeriesConquarRes@[???]
                       Unresolved local var: int nLevelModify@[???]
                       Unresolved local var: int nAr@[???]
                       Unresolved local var: int nIgnoreAr@[???]
                       Unresolved local var: int nLife@[???]
                       Unresolved local var: BOOL bRet@[???]
                       Unresolved local var: int nRate@[???]
                       Unresolved local var: double nAttackPercent@[???]
                       Unresolved local var: int nMinLife@[???]
                       Unresolved local var: int nPhyDmg@[???]
                       Unresolved local var: int nPosionDamage@[???] */
  if (((((this->m_eDoing == do_death) || (this->m_eDoing == do_revive)) ||
       (this->m_bExchangeServer != 0)) ||
      ((::::Npc[nLauncher].m_Index == 0 || (pData == (void *)0x0)))) ||
     (this->m_bInvincibility != false)) {
    return 0;
  }
  local_60 = ::::Npc[nLauncher].m_CurrentDamageRate;
  aVar4 = GetNpcPowerType(this);
  if (aVar4 == NpcPowerType_Gold) {
    local_60 = local_60 + ::::Npc[nLauncher].m_dwAddBossDamagePrecent;
  }
  if ((eRelation & (relation_enemy|relation_ally)) == relation_enemy) {
    iVar15 = this->m_CurrentBlockRate;
    if ((0 < iVar15) && (UVar6 = g_Random(100), (int)UVar6 < iVar15)) {
                    /* Unresolved local var: ISkill * pSkill@[???] */
                    /* Unresolved local var: KSkill * pSkill@[???] */
      pKVar9 = ::::g_SkillManager.m_pOrdinSkill[0x3c2][0];
      if ((::::g_SkillManager.m_pOrdinSkill[0x3c2][0] == (KSkill *)0x0) &&
         (pKVar9 = KSkillManager::InstanceSkill(&::::g_SkillManager,0x3c3,1),
         pKVar9 == (KSkill *)0x0)) {
        return 0;
      }
                    /* Unresolved local var: int nStateAttribsNum@[???]
                       Unresolved local var: KMagicAttrib * pStateAttrib@[???] */
      iVar15 = pKVar9->m_nStateAttribsNum;
      iVar7 = (*(pKVar9->super_ISkill)._vptr_ISkill[2])(pKVar9);
      SetStateSkillEffect(this,this->m_Index,iVar7,1,pKVar9->m_StateAttribs,iVar15,1,0,0,0,0,0);
      return 0;
    }
    iVar15 = ::::Npc[nLauncher].m_CurrentEnhanceHitRate;
    if (iVar15 < 1) goto LAB_080a1e66;
    UVar6 = g_Random(100);
    local_64 = 200;
    if (iVar15 <= (int)UVar6) goto LAB_080a1e66;
  }
  else {
LAB_080a1e66:
    local_64 = 100;
  }
  local_18[0] = 0;
  local_58 = 0;
  this->m_nLastCollisionNpcIdx = nLauncher;
  iVar15 = 3;
  local_54 = 0;
  local_4c = 0;
  pvVar14 = pData;
  do {
    iVar11 = *(int *)((int)pvVar14 + 0x34);
    iVar7 = *(int *)((int)pvVar14 + 0x3c);
    if ((iVar15 != 7) && (0 < this->m_CurrentDynamicMagicShield)) {
      iVar10 = iVar7 + iVar11;
      local_4c = local_4c + (iVar10 / 2 & ~(iVar10 - (iVar10 >> 0x1f) >> 0x1f));
    }
    local_58 = local_58 + iVar11;
    if (*(int *)((int)pvVar14 + 0x30) == 0x3f) {
      iVar7 = iVar11;
    }
    local_54 = local_54 + iVar7;
    iVar15 = iVar15 + 1;
    pvVar14 = (void *)((int)pvVar14 + 0x10);
  } while (iVar15 != 8);
  local_30 = 0;
  local_1c.nTotalDamage = local_4c;
  if ((uint)nSeries < 5) {
    local_30 = *(int *)((int)pData + 4);
    iVar15 = *(int *)((int)pData + 0xc);
    BVar5 = g_InternalIsAccrueConquer(::::g_nConquerSeries,nSeries,this->m_Series);
    if (BVar5 == 0) {
      BVar5 = g_InternalIsAccrueConquer(::::g_nConquerSeries,this->m_Series,nSeries);
      if (BVar5 == 0) goto LAB_080a2a04;
    }
    else {
      local_30 = local_30 - this->m_CurrentSeriesResist;
                    /* Unresolved local var: int nLevelDelta@[???] */
      if ((((::::Npc[nLauncher].m_Kind == 1) || (::::Npc[nLauncher].m_Kind == 2)) &&
          ((this->m_Kind == 1 || (this->m_Kind == 2)))) &&
         (iVar7 = (this->m_Level - ::::Npc[nLauncher].m_Level) + -10, 0 < iVar7)) {
        local_30 = local_30 - iVar7 * iVar15;
      }
      if (local_30 < 1) {
LAB_080a2a04:
        local_30 = 0;
      }
      else {
        local_30 = -local_30;
      }
    }
    this->m_CurrentPhysicsResist_Yin = this->m_CurrentPhysicsResist_Yin + local_30;
    this->m_CurrentColdResist_Yin = this->m_CurrentColdResist_Yin + local_30;
    this->m_CurrentLightResist_Yin = this->m_CurrentLightResist_Yin + local_30;
    this->m_CurrentPoisonResist_Yin = this->m_CurrentPoisonResist_Yin + local_30;
    this->m_CurrentFireResist_Yin = this->m_CurrentFireResist_Yin + local_30;
    if (local_30 < 0) {
      ModifyAllMaxRes(this,::::Npc[nLauncher].m_CurrentFiveElementsEnhance,local_30);
    }
  }
  if ((bUseAR != 0) &&
     (BVar5 = CheckHitTarget(this,*(int *)((int)pData + 0x14),this->m_CurrentDefend,
                             *(int *)((int)pData + 0x24)), BVar5 == 0)) {
    iVar15 = -local_30;
    this->m_CurrentPhysicsResist_Yin = this->m_CurrentPhysicsResist_Yin + iVar15;
    this->m_CurrentColdResist_Yin = this->m_CurrentColdResist_Yin + iVar15;
    this->m_CurrentLightResist_Yin = this->m_CurrentLightResist_Yin + iVar15;
    this->m_CurrentPoisonResist_Yin = this->m_CurrentPoisonResist_Yin + iVar15;
    this->m_CurrentFireResist_Yin = this->m_CurrentFireResist_Yin + iVar15;
    if (local_30 < 0) {
      ModifyAllMaxRes(this,::::Npc[nLauncher].m_CurrentFiveElementsEnhance,iVar15);
    }
    g_DebugLog(::::L_NPC_5,this->Name);
    return 0;
  }
  iVar15 = *(int *)((int)pData + 0xd4);
  iVar7 = this->m_CurrentLife;
  local_18[0] = 0;
  dVar1 = ((double)local_64 * (double)local_60) / 10000.0;
  if ((iVar15 == 0) || (UVar6 = g_Random(100), iVar15 <= (int)UVar6)) {
    BVar5 = CalcDamage(this,nLauncher,(int)ROUND((double)*(int *)((int)pData + 0x34) * dVar1),
                       (int)ROUND((double)*(int *)((int)pData + 0x3c) * dVar1),damage_physics,
                       bIsMelee,&local_1c,local_18,nDoHurt,0);
  }
  else {
    BVar5 = CalcDamage(this,nLauncher,(int)ROUND((double)(*(int *)((int)pData + 0x34) * 2) * dVar1),
                       (int)ROUND((double)(*(int *)((int)pData + 0x3c) * 2) * dVar1),damage_physics,
                       bIsMelee,&local_1c,local_18,nDoHurt,0);
  }
  local_5c = local_18[0];
  local_18[0] = 0;
  iVar11 = iVar7 - (~(this->m_CurrentLife >> 0x1f) & this->m_CurrentLife);
  iVar15 = 0;
  if (BVar5 != 0) {
    iVar15 = CalcDamage(this,nLauncher,(int)ROUND((double)*(int *)((int)pData + 0x44) * dVar1),
                        (int)ROUND((double)*(int *)((int)pData + 0x4c) * dVar1),damage_cold,bIsMelee
                        ,&local_1c,local_18,nDoHurt,0);
  }
  local_5c = local_5c + local_18[0];
  if (((this->m_FreezeState).nTime < 1) && (0 < *(int *)((int)pData + 0x48))) {
                    /* Unresolved local var: int nReducePercent@[???] */
    piVar13 = &this->m_CurrentFreezeTimeReducePercent;
    if (::::g_GlobalSetting.m_nFreezeTimeReduceMax < this->m_CurrentFreezeTimeReducePercent) {
      piVar13 = &::::g_GlobalSetting.m_nFreezeTimeReduceMax;
    }
    iVar10 = this->m_CurrentIgnoreNegativeStatePercent;
    (this->m_FreezeState).nTime = ((100 - *piVar13) * *(int *)((int)pData + 0x48)) / 100;
    if (0 < iVar10) {
      UVar6 = g_Random(100);
      if ((int)UVar6 < iVar10) {
        g_120DBG(nLauncher,this->m_Index,"IgnoreNegState(Freeze):%d%%, Ignore!",
                 this->m_CurrentIgnoreNegativeStatePercent);
        (this->m_FreezeState).nTime = 0;
      }
      else {
        g_120DBG(nLauncher,this->m_Index,"IgnoreNegState(Freeze):%d%%, Hit!",
                 this->m_CurrentIgnoreNegativeStatePercent);
      }
    }
  }
  local_18[0] = 0;
  if (iVar15 != 0) {
    BVar5 = CalcDamage(this,nLauncher,(int)ROUND((double)*(int *)((int)pData + 0x54) * dVar1),
                       (int)ROUND((double)*(int *)((int)pData + 0x5c) * dVar1),damage_fire,bIsMelee,
                       &local_1c,local_18,nDoHurt,0);
    local_5c = local_5c + local_18[0];
    local_18[0] = 0;
    if (BVar5 == 0) {
      local_18[0] = 0;
      goto LAB_080a2039;
    }
    BVar5 = CalcDamage(this,nLauncher,(int)ROUND((double)*(int *)((int)pData + 100) * dVar1),
                       (int)ROUND((double)*(int *)((int)pData + 0x6c) * dVar1),damage_light,bIsMelee
                       ,&local_1c,local_18,nDoHurt,0);
    local_5c = local_5c + local_18[0];
    local_18[0] = 0;
    if (BVar5 != 0) {
      iVar15 = (int)ROUND((double)*(int *)((int)pData + 0x74) * dVar1);
      BVar5 = CalcDamage(this,nLauncher,iVar15,iVar15,damage_poison,bIsMelee,
                         (NPC_CALC_DAMAGE_PARAM *)0x0,local_18,nDoHurt,0);
      local_5c = local_5c + local_18[0];
      if ((BVar5 != 0) && (iVar15 != 0)) {
                    /* Unresolved local var: int nMisslePosionTime@[???] */
        if (this->m_CurrentPoisonTimeReducePercent < 0x4b) {
          iVar10 = ((100 - this->m_CurrentPoisonTimeReducePercent) * *(int *)((int)pData + 0x78)) /
                   100;
        }
        else {
          iVar10 = (int)(((uint)(*(int *)((int)pData + 0x78) >> 0x1f) >> 0x1e) +
                        *(int *)((int)pData + 0x78)) >> 2;
        }
        if (local_30 != 0) {
          iVar15 = (iVar15 * (100 - local_30)) / 100;
        }
        AddPoisonState(this,nLauncher,iVar15,iVar10,*(int *)((int)pData + 0x7c));
      }
      local_18[0] = 0;
      if (BVar5 != 0) {
        CalcDamage(this,nLauncher,(int)ROUND((double)*(int *)((int)pData + 0x84) * dVar1),
                   (int)ROUND((double)*(int *)((int)pData + 0x8c) * dVar1),damage_magic,bIsMelee,
                   &local_1c,local_18,nDoHurt,0);
      }
      goto LAB_080a2039;
    }
  }
  local_18[0] = 0;
LAB_080a2039:
  iVar15 = local_18[0];
  pKVar3 = ::::Npc;
  if ((*(int *)((int)pData + 0x94) != 0) && (::::Npc[nLauncher].m_Index != 0)) {
    pKVar2 = ::::Npc + nLauncher;
    ::::Npc[nLauncher].m_CurrentLife =
         ::::Npc[nLauncher].m_CurrentLife + (iVar11 * *(int *)((int)pData + 0x94)) / 100;
    iVar10 = pKVar2->m_CurrentLifeMax_Yin;
    if (pKVar2->m_CurrentLifeMax_Yin < pKVar3[nLauncher].m_CurrentLifeMax_Yan) {
      iVar10 = pKVar3[nLauncher].m_CurrentLifeMax_Yan;
    }
    if (iVar10 < pKVar3[nLauncher].m_CurrentLife) {
      pKVar3[nLauncher].m_CurrentLife = iVar10;
    }
  }
  pKVar3 = ::::Npc;
  if ((*(int *)((int)pData + 0xa4) != 0) && (::::Npc[nLauncher].m_Index != 0)) {
    pKVar2 = ::::Npc + nLauncher;
    ::::Npc[nLauncher].m_CurrentMana =
         ::::Npc[nLauncher].m_CurrentMana + (iVar11 * *(int *)((int)pData + 0xa4)) / 100;
    iVar10 = pKVar2->m_CurrentManaMax_Yin;
    if (pKVar2->m_CurrentManaMax_Yin < pKVar3[nLauncher].m_CurrentManaMax_Yan) {
      iVar10 = pKVar3[nLauncher].m_CurrentManaMax_Yan;
    }
    if (iVar10 < pKVar3[nLauncher].m_CurrentMana) {
      pKVar3[nLauncher].m_CurrentMana = iVar10;
    }
  }
  pKVar3 = ::::Npc;
  if ((*(int *)((int)pData + 0xb4) != 0) && (::::Npc[nLauncher].m_Index != 0)) {
    pKVar2 = ::::Npc + nLauncher;
    ::::Npc[nLauncher].m_CurrentStamina =
         ::::Npc[nLauncher].m_CurrentStamina + (iVar11 * *(int *)((int)pData + 0xb4)) / 100;
    if (pKVar2->m_CurrentStaminaMax < pKVar3[nLauncher].m_CurrentStamina) {
      pKVar3[nLauncher].m_CurrentStamina = pKVar2->m_CurrentStaminaMax;
    }
  }
  iVar11 = *(int *)((int)pData + 0xc4);
  if (0 < iVar11) {
    UVar6 = g_Random(100);
    if ((int)UVar6 < iVar11) {
      g_120DBG(nLauncher,this->m_Index,"KnockBack: %d%%, Hit! Time:%d, Distance:%d",
               *(undefined4 *)((int)pData + 0xc4),*(undefined4 *)((int)pData + 200),
               *(undefined4 *)((int)pData + 0xcc));
      DoKnockBack(this,nLauncher,*(int *)((int)pData + 200),*(int *)((int)pData + 0xcc));
    }
    else {
      g_120DBG(nLauncher,this->m_Index,"KnockBack: %d%%, Miss!",*(undefined4 *)((int)pData + 0xc4));
    }
  }
  iVar11 = *(int *)((int)pData + 0xe4);
  if ((iVar11 != 0) && (UVar6 = g_Random(100), (int)UVar6 < iVar11)) {
                    /* Unresolved local var: int nDamage@[???]
                       Unresolved local var: int nRes@[???]
                       Unresolved local var: int nLessLife@[???] */
    uVar8 = 100 - this->m_CurrentFatallyStrikeRes;
    iVar11 = this->m_CurrentLife;
    iVar10 = (int)((~((int)uVar8 >> 0x1f) & uVar8) *
                  ((int)(((uint)(iVar11 >> 0x1f) >> 0x1e) + iVar11) >> 2)) / 100;
    if ((this->m_Kind != 1) &&
       ((::::Npc[nLauncher].m_Kind == 1 && (0 < ::::Npc[nLauncher].m_nPlayerIdx)))) {
      KNpcDeathCalcExp::AddDamage(&this->m_cDeathCalcExp,::::Npc[nLauncher].m_nPlayerIdx,iVar10);
      iVar11 = this->m_CurrentLife;
    }
    iVar11 = iVar11 - iVar10;
    this->m_CurrentLife = iVar11;
    iVar12 = this->m_CurrentLifeMax_Yin;
    if (this->m_CurrentLifeMax_Yin < this->m_CurrentLifeMax_Yan) {
      iVar12 = this->m_CurrentLifeMax_Yan;
    }
    iVar12 = (int)(((uint)(iVar12 >> 0x1f) >> 0x1e) + iVar12) >> 2;
    if (((iVar11 < iVar12) && (0 < iVar11)) && (iVar12 <= iVar11 + iVar10)) {
      KSkillAutoCast::AutoCast(&this->m_cAutoRescueSkills,this->m_Index);
    }
  }
  pKVar16 = (KMagicAttrib *)((int)pData + 0xf0);
  iVar11 = *(int *)((int)pData + 0xf4);
  if (0 < iVar11) {
    iVar10 = this->m_CurrentIgnoreNegativeStatePercent;
    iVar12 = iVar11;
    if (0 < iVar10) {
      iVar12 = ((100 - iVar10) * iVar11) / 100;
      g_120DBG(nLauncher,this->m_Index,"IgnoreNegState(Stun): %d%% * (100%% - %d%%) = %d%%",iVar11,
               iVar10,iVar12);
    }
    UVar6 = g_Random(100);
    if (((int)UVar6 < iVar12) && ((this->m_StunState).nTime < 1)) {
                    /* Unresolved local var: int nAntiStunTimer@[???] */
      iVar11 = 0;
      if (0 < ::::Npc[nLauncher].m_Index) {
        iVar11 = ::::Npc[nLauncher].m_cAntiStunTimer.nCurrentData;
      }
      iVar10 = this->m_CurrentStunTimeReducePercent;
      if (iVar10 - iVar11 < 0x4b) {
        (this->m_StunState).nTime =
             (((local_64 * *(int *)((int)pData + 0xf8)) / 100) * ((100 - iVar10) + iVar11)) / 100;
      }
      else {
        (this->m_StunState).nTime = (local_64 * *(int *)((int)pData + 0xf8)) / 400;
      }
      g_120DBG(this->m_Index,
               "m_CurrentStunTimeReducePercent:%d - nAntiStunTimerPercent:%d = %d, resulttime=%d ",
               iVar10,iVar11,iVar10 - iVar11,(this->m_StunState).nTime);
    }
  }
  if (((this->m_Kind == 1) && (this->m_CurrentLife - iVar7 < 0)) && (0 < this->m_nPlayerIdx)) {
    KItemList::Abrade(&::::Player[this->m_nPlayerIdx].m_ItemList,1);
  }
  if ((this->m_CurrentLife == iVar7) && (UVar6 = g_Random(100), (int)UVar6 < nDoHurt)) {
    DoHurt(this,::::Npc[nLauncher].m_cAntiHitRecover.nCurrentData);
  }
  if (((this->m_CurrentLife < iVar7) && (this->m_Kind == 1)) && (nSkillID != 0xcb)) {
    KPlayer::RegisterProcessEvent(::::Player + this->m_nPlayerIdx,10);
  }
  do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nAddSkillExpNpc@[???]
                       Unresolved local var: int nSkillId@[???] */
    pAttrib = pKVar16 + 1;
    if ((0 < pKVar16[1].nValue[0]) && (UVar6 = g_Random(100), (int)UVar6 < 0x3c)) {
      if ((pKVar16[1].nValue[2] & 2) == 0) {
        if ((::::Npc[nLauncher].m_Kind == 1) || (::::Npc[nLauncher].m_Kind == 2)) {
          iVar7 = nLauncher;
          goto LAB_080a2308;
        }
      }
      else if ((this->m_Kind == 1) || (::::Npc[nLauncher].m_Kind == 2)) {
        iVar7 = this->m_Index;
LAB_080a2308:
        if (0 < iVar7) {
          KSkillList::AddSkillExp(&::::Npc[iVar7].m_SkillList,pAttrib,0);
        }
      }
    }
    pKVar16 = pAttrib;
    if (pAttrib == (KMagicAttrib *)((int)pData + 0x110)) {
      iVar7 = -local_30;
      this->m_CurrentPhysicsResist_Yin = this->m_CurrentPhysicsResist_Yin + iVar7;
      this->m_CurrentColdResist_Yin = this->m_CurrentColdResist_Yin + iVar7;
      this->m_CurrentLightResist_Yin = this->m_CurrentLightResist_Yin + iVar7;
      this->m_CurrentPoisonResist_Yin = this->m_CurrentPoisonResist_Yin + iVar7;
      this->m_CurrentFireResist_Yin = this->m_CurrentFireResist_Yin + iVar7;
      if (local_30 < 0) {
        ModifyAllMaxRes(this,::::Npc[nLauncher].m_CurrentFiveElementsEnhance,iVar7);
      }
      if (((eRelation & (relation_enemy|relation_ally)) == relation_enemy) &&
         (KSkillAutoCast::AutoCast(&this->m_cAutoReplySkills,this->m_Index),
         ::::g_bNoAutoAttackSkills[nSkillID] == 0)) {
        KSkillAutoCast::AutoCast(&::::Npc[nLauncher].m_cAutoAttackSkills,this->m_Index);
      }
      g_MagicAttrib_DebugOut
                (nLauncher,"<color=yellow>Cast Damage (<color=green>%d, %d)",local_58,local_54);
      g_MagicAttrib_DebugOut(nLauncher,"<color=yellow>Hit Damage <color=green>%d",local_5c + iVar15)
      ;
      return 1;
    }
  } while( true );
}

// ============================================================================
// KNpc::Activate
// Address : 0x080a3120  |  Size: 386 bytes
// Symbol  : _ZN4KNpc8ActivateEv
// ============================================================================
/* DWARF original prototype: void Activate(KNpc * this) */

void __thiscall KNpc::Activate(KNpc *this)

{
  KPartner *pKVar1;
  int iVar2;
  BOOL BVar3;
  
  if ((this->m_Index != 0) && (this->m_bExchangeServer == 0)) {
    if (this->m_bActivateFlag == 0) {
      this->m_LoopFrames = this->m_LoopFrames + 1;
      if ((this->m_ProcessState == 0) || (BVar3 = ProcessState(this), BVar3 == 0)) {
        if ((this->m_ProcessAI != 0) && ((this->m_Kind != 3 && (this->m_Kind != 6)))) {
          KNpcAI::Activate(&::::NpcAI,this->m_Index);
        }
        ProcCommand(this,this->m_ProcessAI);
        ProcStatus(this);
        CheckTrap(this);
        if (this->m_Kind == 1) {
          CmdListActive(this);
        }
        KNpcDeathCalcExp::Active(&this->m_cDeathCalcExp);
        if (1 < this->m_nStateChanged) {
          UpdateNpcStateInfo(this);
        }
        if (this->m_nStateChanged != 0) {
          BroadCastState(this);
        }
        if ((this->m_Kind == 2) && (pKVar1 = this->m_pPartner, pKVar1 != (KPartner *)0x0)) {
          (*pKVar1->_vptr_KPartner[4])(pKVar1);
        }
                    /* Unresolved local var: int nTimeOut@[???] */
        if ((this->m_nTimer != 0) &&
           (iVar2 = ::::g_SubWorldSet.m_nLoopRate - this->m_nTimer, -1 < iVar2)) {
          this->m_nTimer = 0;
          ExecuteScript(this,this->m_ActionScriptID,"OnTimer",0,"dd",this->m_Index,iVar2);
          return;
        }
      }
    }
    else {
      this->m_bActivateFlag = 0;
    }
  }
  return;
}
