/*
 * KPlayer (Save/Load/Revive)
 * Luu/tai nhan vat, skill list, hoi sinh (17 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_20825d9a98e55305ab8eeaa4360300a1b779be13d66ce86aed14d73de4ec4d28)
 * Functions: 17/17 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080c48c0  ( 296 bytes)  KPlayer::SetRevivalPos  [ok]
// 0x080c5140  ( 131 bytes)  KPlayer::Save  [ok]
// 0x080c7890  ( 629 bytes)  KPlayer::Revive  [ok]
// 0x080d5770  (  25 bytes)  KPlayer::SavePlayerLifeSkilllList  [ok]
// 0x080d57e0  ( 409 bytes)  KPlayer::SavePlayerTaskList  [ok]
// 0x080d5980  ( 160 bytes)  KPlayer::SavePlayerFightSkillList  [ok]
// 0x080d5a20  ( 285 bytes)  KPlayer::LoadPlayerLifeSkilllList  [ok]
// 0x080d5b40  ( 309 bytes)  KPlayer::LoadPlayerFightSkillList  [ok]
// 0x080d5cd0  (4554 bytes)  KPlayer::LoadPlayerItemList  [ok]
// 0x080d6ea0  (1613 bytes)  KPlayer::SavePlayerItemList  [ok]
// 0x080d74f0  ( 446 bytes)  KPlayer::LoadPlayerTaskList  [ok]
// 0x080d7770  (1001 bytes)  KPlayer::LoadPlayerStateList  [ok]
// 0x080d7b60  (1621 bytes)  KPlayer::SavePlayerBaseInfo  [ok]
// 0x080d81c0  ( 974 bytes)  KPlayer::SavePlayerStateList  [ok]
// 0x080d8a90  (2823 bytes)  KPlayer::Load  [ok]
// 0x080d95a0  (  96 bytes)  KPlayer::LoadPlayerBaseInfo  [ok]
// 0x080d9600  ( 940 bytes)  KPlayer::LoadDBPlayerInfo  [ok]

// ============================================================================
// KPlayer::SetRevivalPos
// Address : 0x080c48c0  |  Size: 296 bytes
// Symbol  : _ZN7KPlayer13SetRevivalPosEii
// ============================================================================
/* DWARF original prototype: void SetRevivalPos(KPlayer * this, int nSubWorld, int nReviveId) */

void __thiscall KPlayer::SetRevivalPos(KPlayer *this,int nSubWorld,int nReviveId)

{
  int iVar1;
  BOOL BVar2;
  FILE *__s;
  size_t __n;
  char local_117 [255];
  POINT local_18;
  
                    /* Unresolved local var: int nOldSubWorld@[???]
                       Unresolved local var: POINT Pos@[???] */
  iVar1 = (this->m_sLoginRevivalPos).m_nSubWorldID;
  if (nSubWorld < 0) {
    nSubWorld = ::::SubWorld[::::Npc[this->m_nIndex].m_SubWorldIndex].m_SubWorldID;
  }
  (this->m_sLoginRevivalPos).m_nSubWorldID = nSubWorld;
  BVar2 = KSubWorldSet::GetRevivalPosFromId
                    (&::::g_SubWorldSet,(this->m_sLoginRevivalPos).m_nSubWorldID,nReviveId,&local_18
                    );
  if (BVar2 == 0) {
                    /* Unresolved local var: FILE * fLog@[???] */
    (this->m_sLoginRevivalPos).m_nSubWorldID = iVar1;
    __s = fopen("revive_error","a+b");
    if (__s != (FILE *)0x0) {
                    /* Unresolved local var: char[255] buffer@[???] */
      sprintf(local_117,::::L_PLAYER_11,this->m_PlayerName,(this->m_sLoginRevivalPos).m_nSubWorldID,
              nReviveId,local_18.x,local_18.y);
      __n = strlen(local_117);
      fwrite(local_117,1,__n,__s);
      fclose(__s);
    }
  }
  else {
    (this->m_sLoginRevivalPos).m_ReviveID = nReviveId;
    (this->m_sLoginRevivalPos).m_nMpsX = local_18.x;
    (this->m_sLoginRevivalPos).m_nMpsY = local_18.y;
    (this->m_sDeathRevivalPos).m_nSubWorldID = (this->m_sLoginRevivalPos).m_nSubWorldID;
    (this->m_sDeathRevivalPos).m_ReviveID = nReviveId;
    (this->m_sDeathRevivalPos).m_nMpsX = local_18.x;
    (this->m_sDeathRevivalPos).m_nMpsY = local_18.y;
  }
  return;
}

// ============================================================================
// KPlayer::Save
// Address : 0x080c5140  |  Size: 131 bytes
// Symbol  : _ZN7KPlayer4SaveEi
// ============================================================================
/* DWARF original prototype: BOOL Save(KPlayer * this, BOOL bQuitSave) */

BOOL __thiscall KPlayer::Save(KPlayer *this,BOOL bQuitSave)

{
  int iVar1;
  
                    /* Unresolved local var: TRoleData * pData@[???] */
  if ((0 < this->m_nIndex) || (this->m_dwID != 0)) {
    KPlayerTong::SaveToTongData(&this->m_cTong,1);
    iVar1 = UpdateDBPlayerInfo(this,this->m_SaveBuffer,bQuitSave);
    if ((iVar1 != -1) && (0 < *(int *)(this->m_SaveBuffer + 0x193))) {
      this->m_ulLastSaveTime = ::::g_SubWorldSet.m_nLoopRate;
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KPlayer::Revive
// Address : 0x080c7890  |  Size: 629 bytes
// Symbol  : _ZN7KPlayer6ReviveEii
// ============================================================================
/* DWARF original prototype: void Revive(KPlayer * this, int nType, BOOL bAutoRevive) */

void __thiscall KPlayer::Revive(KPlayer *this,int nType,BOOL bAutoRevive)

{
  int iVar1;
  int iVar2;
  undefined1 local_1e;
  DWORD local_1d;
  undefined1 local_19;
  int nMpsY;
  int nMpsX;
  int nSubWorldID;
  
                    /* Unresolved local var: NPC_REVIVE_SYNC Sync@[???] */
  if (bAutoRevive == 0) {
    iVar2 = this->m_nIndex;
    if ((::::Npc[iVar2].m_eDoing != do_death) && (::::Npc[iVar2].m_eDoing != do_revive)) {
      puts("Client Want to Revive But he is no deaded!");
      KNpc::SendCommand(::::Npc + this->m_nIndex,do_stand,0,0,0);
      return;
    }
  }
  else {
    iVar2 = this->m_nIndex;
  }
  local_1e = 0x89;
  nSubWorldID = 0;
  nMpsX = 0;
  local_1d = ::::Npc[iVar2].m_dwID;
  nMpsY = 0;
  local_19 = (undefined1)nType;
  SendData(this,&local_1e,6);
  KNpc::BroadCastRevive(::::Npc + this->m_nIndex,nType);
  if (nType == 1) {
    KNpc::SetFightMode(::::Npc + this->m_nIndex,1);
  }
  else {
    if (nType != 2) {
      if (nType != 0) goto LAB_080c7996;
      GetDeathRevivalPos(this,&nSubWorldID,&nMpsX,&nMpsY);
      KNpc::ChangeWorld(::::Npc + this->m_nIndex,nSubWorldID,nMpsX,nMpsY);
    }
    KNpc::SetFightMode(::::Npc + this->m_nIndex,0);
  }
LAB_080c7996:
  iVar2 = this->m_nIndex;
  iVar1 = ::::Npc[iVar2].m_CurrentLifeMax_Yin;
  if (::::Npc[iVar2].m_CurrentLifeMax_Yin < ::::Npc[iVar2].m_CurrentLifeMax_Yan) {
    iVar1 = ::::Npc[iVar2].m_CurrentLifeMax_Yan;
  }
  ::::Npc[iVar2].m_CurrentLife = iVar1;
  iVar2 = this->m_nIndex;
  iVar1 = ::::Npc[iVar2].m_CurrentManaMax_Yin;
  if (::::Npc[iVar2].m_CurrentManaMax_Yin < ::::Npc[iVar2].m_CurrentManaMax_Yan) {
    iVar1 = ::::Npc[iVar2].m_CurrentManaMax_Yan;
  }
  ::::Npc[iVar2].m_CurrentMana = iVar1;
  ::::Npc[this->m_nIndex].m_CurrentStamina = ::::Npc[this->m_nIndex].m_CurrentStaminaMax;
  KNpc::SendCommand(::::Npc + this->m_nIndex,do_revive,0,0,0);
  ExecuteScript(this,"\\script\\global\\revive.lua","main",0,"d",nType);
  return;
}

// ============================================================================
// KPlayer::SavePlayerLifeSkilllList
// Address : 0x080d5770  |  Size: 25 bytes
// Symbol  : _ZN7KPlayer24SavePlayerLifeSkilllListEPh
// ============================================================================
/* DWARF original prototype: int SavePlayerLifeSkilllList(KPlayer * this, BYTE * pRoleBuffer) */

int __thiscall KPlayer::SavePlayerLifeSkilllList(KPlayer *this,BYTE *pRoleBuffer)

{
                    /* Unresolved local var: TRoleData * pRoleData@[???]
                       Unresolved local var: TDBSkillData * pSkillData@[???] */
  *(undefined4 *)(pRoleBuffer + 0x17f) = *(undefined4 *)(pRoleBuffer + 0x183);
  return 1;
}

// ============================================================================
// KPlayer::SavePlayerTaskList
// Address : 0x080d57e0  |  Size: 409 bytes
// Symbol  : _ZN7KPlayer18SavePlayerTaskListEPh
// ============================================================================
/* DWARF original prototype: int SavePlayerTaskList(KPlayer * this, BYTE * pRoleBuffer) */

int __thiscall KPlayer::SavePlayerTaskList(KPlayer *this,BYTE *pRoleBuffer)

{
  char cVar1;
  KPlayerTask *this_00;
  DWORD DVar2;
  KNode *pKVar3;
  _func_int_varargs **dwValue;
  int iVar4;
  int iVar5;
  
                    /* Unresolved local var: TRoleData * pRoleData@[???]
                       Unresolved local var: int nTaskId@[???]
                       Unresolved local var: int nTaskDegee@[???]
                       Unresolved local var: int n@[???]
                       Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: TDBTaskData * pTaskData@[???]
                       Unresolved local var: int nTaskCount@[???] */
  iVar5 = 0;
  this_00 = &this->m_cTask;
  KPlayerTask::ClearSaveVal(this_00,0xd2,10);
  KPlayerTask::ClearSaveVal(this_00,0xc9,3);
  pKVar3 = (this->m_PlayerStationList).m_pHead;
  if (pKVar3 != (KNode *)0x0) {
    do {
      iVar4 = iVar5 / 2 + 0xd2;
      DVar2 = KPlayerTask::GetSaveVal(this_00,iVar4);
      cVar1 = (char)(iVar5 >> 0x1f);
      KPlayerTask::SetSaveVal
                (this_00,iVar4,
                 (int)pKVar3[1]._vptr_KNode <<
                 ((((char)iVar5 - cVar1 & 1U) + cVar1) * '\x10' & 0x1f) | DVar2);
      pKVar3 = pKVar3->m_pNext;
      if (pKVar3 == (KNode *)0x0) break;
                    /* Unresolved local var: int nTaskNo@[???]
                       Unresolved local var: DWORD dwValue@[???]
                       Unresolved local var: DWORD OrValue@[???] */
      iVar5 = iVar5 + 1;
    } while (iVar5 != 0x14);
  }
  iVar5 = 0xc9;
  pKVar3 = (this->m_PlayerWayPointList).m_pHead;
  if (pKVar3 != (KNode *)0x0) {
    dwValue = pKVar3[1]._vptr_KNode;
    if (dwValue != (_func_int_varargs **)0x0) goto LAB_080d58cf;
    while (pKVar3 = pKVar3->m_pNext, pKVar3 != (KNode *)0x0) {
      while( true ) {
        iVar5 = iVar5 + 1;
        if (iVar5 == 0xcc) goto LAB_080d58f0;
        dwValue = pKVar3[1]._vptr_KNode;
        if (dwValue == (_func_int_varargs **)0x0) break;
LAB_080d58cf:
        KPlayerTask::SetSaveVal(this_00,iVar5,(DWORD)dwValue);
        pKVar3 = pKVar3->m_pNext;
        if (pKVar3 == (KNode *)0x0) goto LAB_080d58f0;
      }
    }
  }
LAB_080d58f0:
  KTimerTaskFun::SaveTask(&this->m_TimerTask,this);
  KPlayerLimitTime::OnSave(&this->m_PlayerLimitTime);
  KTaskTimerList::Save(&this->m_listTaskTimer,this,::::g_SubWorldSet.m_nLoopRate);
  pRoleBuffer[0x17a] = '\0';
  iVar5 = *(int *)(pRoleBuffer + 0x17f);
  iVar4 = KPlayerTask::Save(this_00,(TDBTaskData *)(pRoleBuffer + iVar5),6000);
  *(int *)(pRoleBuffer + 0x18b) = (int)(pRoleBuffer + iVar5) + (iVar4 * 8 - (int)pRoleBuffer);
  return 1;
}

// ============================================================================
// KPlayer::SavePlayerFightSkillList
// Address : 0x080d5980  |  Size: 160 bytes
// Symbol  : _ZN7KPlayer24SavePlayerFightSkillListEPh
// ============================================================================
/* DWARF original prototype: int SavePlayerFightSkillList(KPlayer * this, BYTE * pRoleBuffer) */

int __thiscall KPlayer::SavePlayerFightSkillList(KPlayer *this,BYTE *pRoleBuffer)

{
  int iVar1;
  BYTE *pSkillBuffer;
  
                    /* Unresolved local var: TRoleData * pRoleData@[???]
                       Unresolved local var: TDBSkillData * pSkillData@[???]
                       Unresolved local var: int nCount@[???] */
  if ((pRoleBuffer == (BYTE *)0x0) || (this->m_nIndex < 1)) {
    return 0;
  }
  pSkillBuffer = pRoleBuffer + *(int *)(pRoleBuffer + 0x187);
  iVar1 = KSkillList::UpdateDBSkillList(&::::Npc[this->m_nIndex].m_SkillList,pSkillBuffer);
  if (iVar1 < 1) {
    pRoleBuffer[0x176] = '\0';
    pRoleBuffer[0x177] = '\0';
    *(int *)(pRoleBuffer + 0x183) = (int)pSkillBuffer - (int)pRoleBuffer;
    return 1;
  }
  *(short *)(pRoleBuffer + 0x176) = (short)iVar1;
  *(BYTE **)(pRoleBuffer + 0x183) = pSkillBuffer + (iVar1 * 8 - (int)pRoleBuffer);
  return 1;
}

// ============================================================================
// KPlayer::LoadPlayerLifeSkilllList
// Address : 0x080d5a20  |  Size: 285 bytes
// Symbol  : _ZN7KPlayer24LoadPlayerLifeSkilllListEPhRS0_Rj
// ============================================================================
/* DWARF original prototype: int LoadPlayerLifeSkilllList(KPlayer * this, BYTE * pRoleBuffer, BYTE *
   * pFriendBuffer, uint * nParam) */

int __thiscall
KPlayer::LoadPlayerLifeSkilllList(KPlayer *this,BYTE *pRoleBuffer,BYTE **pFriendBuffer,uint *nParam)

{
  ulong *puVar1;
  short *psVar2;
  short sVar3;
  uint uVar4;
  uint uVar5;
  short *psVar6;
  uint uVar7;
  uint local_14;
  
                    /* Unresolved local var: int _nOffset@[???]
                       Unresolved local var: int nSkillCount@[???]
                       Unresolved local var: int nBegin@[???]
                       Unresolved local var: int nEnd@[???]
                       Unresolved local var: TDBSkillData * pSkillData@[???] */
  psVar6 = (short *)*pFriendBuffer;
  uVar7 = *nParam;
  if ((int)psVar6 - (int)pRoleBuffer == *(int *)(pRoleBuffer + 0x183) + uVar7 * 8) {
    uVar4 = 1;
    uVar5 = (uint)(*(int *)(pRoleBuffer + 0x17f) - *(int *)(pRoleBuffer + 0x183)) >> 3;
    if ((uVar5 != 0) && (uVar4 = 0xffffffff, uVar7 < uVar5)) {
      local_14 = uVar7 + 10;
      if ((int)uVar5 < (int)(uVar7 + 10)) {
        local_14 = uVar5;
      }
                    /* Unresolved local var: int i@[???] */
      *nParam = local_14;
      for (; (int)uVar7 < (int)local_14; uVar7 = uVar7 + 1) {
        puVar1 = (ulong *)(psVar6 + 2);
        psVar2 = psVar6 + 1;
        sVar3 = *psVar6;
        psVar6 = psVar6 + 4;
        KSkillList::Add(&::::Npc[this->m_nIndex].m_SkillList,(int)sVar3,(int)*psVar2,*puVar1,0,0,0);
                    /* Unresolved local var: int nSkillId@[???]
                       Unresolved local var: int nSkillLevel@[???] */
      }
      *pFriendBuffer = (BYTE *)psVar6;
      uVar4 = (uint)(uVar5 <= *nParam);
    }
  }
  else {
    KSG_LogFile::printf_t
              (&::::g_SysAlarmLogFile,"(ERR)\t[PLAYER]\tLoad %s MisMatch! CurPlayer(%s, %s)\r\n",
               "DBSkillData",this->m_AccountName,this->m_PlayerName);
    uVar4 = 0xffffffff;
  }
  return uVar4;
}

// ============================================================================
// KPlayer::LoadPlayerFightSkillList
// Address : 0x080d5b40  |  Size: 309 bytes
// Symbol  : _ZN7KPlayer24LoadPlayerFightSkillListEPhRS0_Rj
// ============================================================================
/* DWARF original prototype: int LoadPlayerFightSkillList(KPlayer * this, BYTE * pRoleBuffer, BYTE *
   * pFightBuffer, uint * nParam) */

int __thiscall
KPlayer::LoadPlayerFightSkillList(KPlayer *this,BYTE *pRoleBuffer,BYTE **pFightBuffer,uint *nParam)

{
  uint uVar1;
  uint uVar2;
  uint uVar3;
  short *local_18;
  uint local_14;
  
                    /* Unresolved local var: int _nOffset@[???]
                       Unresolved local var: int nSkillCount@[???]
                       Unresolved local var: int nBegin@[???]
                       Unresolved local var: int nEnd@[???]
                       Unresolved local var: TDBSkillData * pSkillData@[???] */
  uVar3 = *nParam;
  local_18 = (short *)*pFightBuffer;
  if ((int)local_18 - (int)pRoleBuffer == *(int *)(pRoleBuffer + 0x187) + uVar3 * 8) {
    uVar1 = 1;
    uVar2 = (uint)(*(int *)(pRoleBuffer + 0x183) - *(int *)(pRoleBuffer + 0x187)) >> 3;
    if ((uVar2 != 0) && (uVar1 = 0xffffffff, uVar3 < uVar2)) {
      local_14 = uVar3 + 10;
      if ((int)uVar2 < (int)(uVar3 + 10)) {
        local_14 = uVar2;
      }
      *nParam = local_14;
      if (uVar3 == 0) {
        local_18 = (short *)(pRoleBuffer + *(int *)(pRoleBuffer + 0x187));
      }
      for (; (int)uVar3 < (int)local_14; uVar3 = uVar3 + 1) {
        KSkillList::Add(&::::Npc[this->m_nIndex].m_SkillList,(int)*local_18,(int)local_18[1],
                        *(ulong *)(local_18 + 2),0,0,0);
        local_18 = local_18 + 4;
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nSkillId@[???]
                       Unresolved local var: int nSkillLevel@[???] */
      }
      *pFightBuffer = (BYTE *)local_18;
      uVar1 = (uint)(uVar2 <= *nParam);
    }
  }
  else {
    KSG_LogFile::printf_t
              (&::::g_SysAlarmLogFile,"(ERR)\t[PLAYER]\tLoad %s MisMatch! CurPlayer(%s, %s)\r\n",
               "DBSkillData",this->m_AccountName,this->m_PlayerName);
    uVar1 = 0xffffffff;
  }
  return uVar1;
}

// ============================================================================
// KPlayer::LoadPlayerItemList
// Address : 0x080d5cd0  |  Size: 4554 bytes
// Symbol  : _ZN7KPlayer18LoadPlayerItemListEPhRS0_Rj
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* WARNING: Enum "MARK_FLAG": Some values do not have unique names */
/* WARNING: Enum "anon_enum.dwarf_bd5b50": Some values do not have unique names */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* DWARF original prototype: int LoadPlayerItemList(KPlayer * this, BYTE * pRoleBuffer, BYTE * *
   pItemBuffer, uint * nParam) */

int __thiscall
KPlayer::LoadPlayerItemList(KPlayer *this,BYTE *pRoleBuffer,BYTE **pItemBuffer,uint *nParam)

{
  bool bVar1;
  int iVar2;
  _Rb_tree_node_base *p_Var3;
  BOOL BVar4;
  undefined1 *nItemIdx;
  FILE *pFVar5;
  size_t sVar6;
  uint uVar7;
  int iVar8;
  uint *puVar9;
  uint *puVar10;
  uint uVar11;
  byte *pbVar12;
  uint param11;
  byte *pbVar13;
  uint param12;
  undefined1 *pData;
  KItem *pItem;
  char *__in_chrg;
  uint local_780;
  uint local_77c;
  int local_778;
  int local_774;
  int local_770;
  int local_76c;
  int local_768;
  int local_764;
  int local_760;
  UINT local_75c;
  int local_758;
  int local_754;
  uint local_750;
  int local_74c;
  int local_748;
  DWORD local_744;
  uint local_740;
  uint local_73c;
  uint local_738;
  uint local_734;
  uint local_730;
  uint local_72c;
  ulong local_728;
  ulong local_724;
  byte *local_71c;
  uint local_718;
  byte *local_714;
  uint local_710 [255];
  undefined1 local_311;
  KItem local_310;
  undefined1 local_98;
  undefined2 local_97;
  undefined1 local_95;
  DWORD local_94;
  int local_90;
  int local_8c;
  anon_enum_dwarf_261459 local_14;
  
                    /* Unresolved local var: int nItemCount@[???]
                       Unresolved local var: TRoleData * pRoleData@[???]
                       Unresolved local var: DWORD dwRoleVersion@[???]
                       Unresolved local var: KDBItemData_AutoPtr pItemData@[???]
                       Unresolved local var: int nItemClass@[???]
                       Unresolved local var: int dwItemID@[???]
                       Unresolved local var: int nDetailType@[???]
                       Unresolved local var: int nParticularType@[???]
                       Unresolved local var: int nSeries@[???]
                       Unresolved local var: int nLevel@[???]
                       Unresolved local var: int nLocal@[???]
                       Unresolved local var: int nItemX@[???]
                       Unresolved local var: int nItemY@[???]
                       Unresolved local var: int nLucky@[???]
                       Unresolved local var: int nBegin@[???]
                       Unresolved local var: int nEnd@[???] */
  if (*(int *)pRoleBuffer == 1) {
    local_71c = (byte *)0x0;
    pbVar13 = *pItemBuffer;
    local_73c = (uint)(*(int *)(pRoleBuffer + 399) - *(int *)(pRoleBuffer + 0x18b)) / 0x54;
  }
  else {
                    /* Unresolved local var: BOOL bOK@[???] */
    pbVar13 = (byte *)0x0;
    local_71c = *pItemBuffer;
    local_73c = (uint)(*(int *)(pRoleBuffer + 399) - *(int *)(pRoleBuffer + 0x18b)) / 0x6c;
  }
  iVar2 = 1;
  if (local_73c != 0) {
    local_72c = *nParam;
    if (local_72c == 0) {
                    /* try { // try from 080d5d49 to 080d5db3 has its CatchHandler @ 080d6e96 */
      std::
      _Rb_tree<DupedDef::tagDUPEDITEM_KEY,std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>,std::_Select1st<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>,std::less<DupedDef::tagDUPEDITEM_KEY>,std::allocator<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>_>
      ::_M_erase((_Rb_tree<DupedDef::tagDUPEDITEM_KEY,std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>,std::_Select1st<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>,std::less<DupedDef::tagDUPEDITEM_KEY>,std::allocator<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_>_>
                  *)&this->m_dupedItemDeal,
                 (_Rb_tree_node<std::pair<const_DupedDef::tagDUPEDITEM_KEY,_int>_> *)
                 (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_parent);
      (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_node_count = 0;
      (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_parent =
           (_Rb_tree_node_base *)0x0;
      local_72c = *nParam;
      p_Var3 = &(this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header;
      (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_left = p_Var3;
      (this->m_dupedItemDeal).m_mapItemDuped._M_t._M_impl._M_header._M_right = p_Var3;
      (this->m_dupedItemDeal).m_markFlag = mark_dupe_limit;
    }
    else if (local_73c <= local_72c) {
      return -1;
    }
    local_718 = local_73c;
    if ((int)(local_72c + 10) < (int)local_73c) {
      local_718 = local_72c + 10;
    }
                    /* Unresolved local var: int i@[???] */
    *nParam = local_718;
    if ((int)local_72c < (int)local_718) {
      do {
                    /* Unresolved local var: KItem NewItem@[???]
                       Unresolved local var: TDBItemDataEx * pDataEx@[???]
                       Unresolved local var: BYTE * pbFeature@[???]
                       Unresolved local var: DWORD dwDurability@[???]
                       Unresolved local var: DWORD dwLeftUsageTime@[???]
                       Unresolved local var: BOOL bGetEquiptResult@[???]
                       Unresolved local var: int nItemGenre@[???]
                       Unresolved local var: int nItemQuality@[???]
                       Unresolved local var: KItemGenerator * curItemGen@[???]
                       Unresolved local var: int nBindState@[???]
                       Unresolved local var: BOOL bSyncMack@[???]
                       Unresolved local var: int nIndex@[???]
                       Unresolved local var: anon_enum.dwarf_4f64a4 op_ret@[???] */
        KItem::KItem(&local_310);
        if (pbVar13 == (byte *)0x0) {
          if (local_71c == (byte *)0x0) {
            local_310.m_arybtExParam[0] = DAT_00000000;
            local_310.m_arybtExParam[1] = DAT_00000001;
            local_310.m_wExParam = _DAT_00000002;
            local_310.m_CommonAttrib.nDetailType = _DAT_00000018;
            local_310.m_CommonAttrib.nParticularType = _DAT_0000001c;
            local_310.m_CommonAttrib.nLevel = (int)DAT_00000020;
            local_310.m_CommonAttrib.nSeries = _DAT_00000024;
            local_734 = (uint)DAT_0000000c;
            local_730 = (uint)DAT_00000010;
            local_738 = (uint)DAT_00000008;
            pbVar12 = (byte *)0x0;
            local_310.m_GeneratorParam.nGeneratorLevel[0] = _DAT_00000044;
            local_310.m_GeneratorParam.nGeneratorLevel[1] = _DAT_00000030;
            local_310.m_GeneratorParam.nGeneratorLevel[2] = _DAT_00000034;
            local_310.m_GeneratorParam.nGeneratorLevel[3] = _DAT_0000003c;
            local_310.m_GeneratorParam.nGeneratorLevel[4] = _DAT_00000038;
            local_310.m_GeneratorParam.nGeneratorLevel[5] = _DAT_00000040;
            local_310.m_GeneratorParam.nVersion = _DAT_00000028;
            local_310.m_GeneratorParam.uRandomSeed = _DAT_0000002c;
            local_310.m_GeneratorParam.nLuck = _DAT_00000048;
            local_310.m_wPlatinaMagicIdx[0] = _DAT_0000000a;
            local_310.m_wPlatinaMagicIdx[1] = _DAT_0000000e;
            local_310.m_dwNewFeatureNo._0_1_ = DAT_0000000d;
            local_310.m_dwNewFeatureNo._1_1_ = DAT_00000011;
            local_310.m_dwNewFeatureNo._2_1_ = DAT_00000012;
            local_310.m_dwNewFeatureNo._3_1_ = DAT_00000013;
            uVar7 = _DAT_00000050;
            uVar11 = _DAT_00000004;
          }
          else {
            local_310.m_arybtExParam[0] = *local_71c;
            local_310.m_arybtExParam[1] = local_71c[1];
            local_310.m_wExParam = *(WORD *)(local_71c + 2);
            local_310.m_CommonAttrib.nDetailType = *(int *)(local_71c + 0x18);
            local_310.m_CommonAttrib.nParticularType = *(int *)(local_71c + 0x1c);
            local_310.m_CommonAttrib.nLevel = (int)local_71c[0x20];
            local_310.m_CommonAttrib.nSeries = *(int *)(local_71c + 0x24);
            local_734 = (uint)local_71c[0xc];
            local_730 = (uint)local_71c[0x10];
            local_310.m_GeneratorParam.nGeneratorLevel[0] = *(int *)(local_71c + 0x44);
            local_738 = (uint)local_71c[8];
            local_310.m_GeneratorParam.nGeneratorLevel[1] = *(int *)(local_71c + 0x30);
            local_310.m_GeneratorParam.nGeneratorLevel[2] = *(int *)(local_71c + 0x34);
            local_310.m_GeneratorParam.nGeneratorLevel[3] = *(int *)(local_71c + 0x3c);
            local_310.m_GeneratorParam.nGeneratorLevel[4] = *(int *)(local_71c + 0x38);
            local_310.m_GeneratorParam.nGeneratorLevel[5] = *(int *)(local_71c + 0x40);
            local_310.m_GeneratorParam.nVersion = *(int *)(local_71c + 0x28);
            local_310.m_GeneratorParam.uRandomSeed = *(UINT *)(local_71c + 0x2c);
            local_310.m_GeneratorParam.nLuck = *(int *)(local_71c + 0x48);
            local_310.m_wPlatinaMagicIdx[0] = *(WORD *)(local_71c + 10);
            local_310.m_wPlatinaMagicIdx[1] = *(WORD *)(local_71c + 0xe);
            local_310.m_dwNewFeatureNo._0_1_ = local_71c[0xd];
            local_310.m_dwNewFeatureNo._1_1_ = local_71c[0x11];
            local_310.m_dwNewFeatureNo._2_1_ = local_71c[0x12];
            local_310.m_dwNewFeatureNo._3_1_ = local_71c[0x13];
            local_310.m_wComeFromPlace = *(WORD *)(local_71c + 0x5a);
            local_310.m_dwExpiredTime = *(DWORD *)(local_71c + 0x54);
            local_310.m_wCurrencyType = *(WORD *)(local_71c + 0x58);
            pbVar12 = local_71c;
            uVar7 = *(uint *)(local_71c + 0x50);
            uVar11 = *(uint *)(local_71c + 4);
          }
        }
        else {
                    /* Unresolved local var: BYTE btOldValue@[???] */
          local_310.m_arybtExParam[0] = *pbVar13;
                    /* Unresolved local var: BYTE btOldValue@[???] */
          local_310.m_arybtExParam[1] = pbVar13[1];
                    /* Unresolved local var: WORD wOldValue@[???] */
          local_310.m_wExParam = *(WORD *)(pbVar13 + 2);
          local_310.m_CommonAttrib.nDetailType = *(int *)(pbVar13 + 0x18);
          local_310.m_CommonAttrib.nParticularType = *(int *)(pbVar13 + 0x1c);
          local_310.m_CommonAttrib.nLevel = (int)pbVar13[0x20];
          local_310.m_CommonAttrib.nSeries = *(int *)(pbVar13 + 0x24);
          local_734 = (uint)pbVar13[0xc];
          local_730 = (uint)pbVar13[0x10];
          local_310.m_GeneratorParam.nGeneratorLevel[0] = *(int *)(pbVar13 + 0x44);
          local_738 = (uint)pbVar13[8];
          local_310.m_GeneratorParam.nGeneratorLevel[1] = *(int *)(pbVar13 + 0x30);
          local_310.m_GeneratorParam.nGeneratorLevel[2] = *(int *)(pbVar13 + 0x34);
          local_310.m_GeneratorParam.nGeneratorLevel[3] = *(int *)(pbVar13 + 0x3c);
          local_310.m_GeneratorParam.nGeneratorLevel[4] = *(int *)(pbVar13 + 0x38);
          local_310.m_GeneratorParam.nGeneratorLevel[5] = *(int *)(pbVar13 + 0x40);
          local_310.m_GeneratorParam.nVersion = *(int *)(pbVar13 + 0x28);
          local_310.m_GeneratorParam.uRandomSeed = *(UINT *)(pbVar13 + 0x2c);
          local_310.m_GeneratorParam.nLuck = *(int *)(pbVar13 + 0x48);
          local_310.m_wPlatinaMagicIdx[0] = *(WORD *)(pbVar13 + 10);
          local_310.m_wPlatinaMagicIdx[1] = *(WORD *)(pbVar13 + 0xe);
          local_310.m_dwNewFeatureNo._0_1_ = pbVar13[0xd];
          local_310.m_dwNewFeatureNo._1_1_ = pbVar13[0x11];
          local_310.m_dwNewFeatureNo._2_1_ = pbVar13[0x12];
          local_310.m_dwNewFeatureNo._3_1_ = pbVar13[0x13];
          if (local_71c != (byte *)0x0) {
            local_310.m_dwExpiredTime = *(DWORD *)(local_71c + 0x54);
            local_310.m_wComeFromPlace = *(WORD *)(local_71c + 0x5a);
            local_310.m_wCurrencyType = *(WORD *)(local_71c + 0x58);
          }
          pbVar12 = pbVar13;
          uVar7 = *(uint *)(pbVar13 + 0x50);
          uVar11 = *(uint *)(pbVar13 + 4);
        }
        local_310.m_CommonAttrib.nRecordIndex = -1;
        local_728 = 0xffffffff;
        if (-1 < (int)uVar7) {
          local_728 = uVar7 & 0xff | (uint)pbVar12[0x4e] << 8;
        }
        local_724 = 0xffffffff;
        if ((uVar7 & 0x60000000) == 0x40000000) {
          local_724 = (uVar7 & 0x1fffff00) >> 8;
        }
        if ((local_310.m_GeneratorParam.nVersion < 0) ||
           (::::g_SubWorldSet.m_nGameVersion < local_310.m_GeneratorParam.nVersion)) {
                    /* Unresolved local var: FILE * fLog@[???] */
          pItem = (KItem *)&DAT_0824900f;
                    /* try { // try from 080d63a7 to 080d65f9 has its CatchHandler @ 080d6e7e */
          pFVar5 = fopen("itemversion_log2","a+b");
          if (pFVar5 != (FILE *)0x0) {
                    /* Unresolved local var: char[1024] szMsg@[???] */
            if (pbVar13 == (byte *)0x0) {
              if (local_71c == (byte *)0x0) {
                local_77c = (uint)_DAT_0000004c;
                local_778 = _DAT_00000048;
                local_774 = _DAT_00000044;
                local_770 = _DAT_00000040;
                local_76c = _DAT_0000003c;
                local_768 = _DAT_00000038;
                local_764 = _DAT_00000034;
                local_760 = _DAT_00000030;
                local_75c = _DAT_0000002c;
                local_758 = _DAT_00000028;
                local_754 = _DAT_00000024;
                local_750 = (uint)DAT_00000020;
                local_74c = _DAT_0000001c;
                local_748 = _DAT_00000018;
                local_744 = _DAT_00000014;
                local_740 = (uint)DAT_00000010;
                uVar11 = (uint)_DAT_00000002;
                param12 = (uint)DAT_0000000c;
                param11 = (uint)DAT_00000008;
                local_780 = (uint)DAT_00000001;
                local_714 = (byte *)0x0;
                uVar7 = _DAT_00000004;
              }
              else {
                local_77c = (uint)*(ushort *)(local_71c + 0x4c);
                local_778 = *(int *)(local_71c + 0x48);
                local_714 = local_71c;
                local_774 = *(int *)(local_71c + 0x44);
                local_770 = *(int *)(local_71c + 0x40);
                local_76c = *(int *)(local_71c + 0x3c);
                local_768 = *(int *)(local_71c + 0x38);
                local_764 = *(int *)(local_71c + 0x34);
                local_760 = *(int *)(local_71c + 0x30);
                local_75c = *(UINT *)(local_71c + 0x2c);
                local_758 = *(int *)(local_71c + 0x28);
                local_754 = *(int *)(local_71c + 0x24);
                local_750 = (uint)local_71c[0x20];
                local_74c = *(int *)(local_71c + 0x1c);
                local_748 = *(int *)(local_71c + 0x18);
                local_744 = *(DWORD *)(local_71c + 0x14);
                local_740 = (uint)local_71c[0x10];
                uVar11 = (uint)*(ushort *)(local_71c + 2);
                param12 = (uint)local_71c[0xc];
                param11 = (uint)local_71c[8];
                local_780 = (uint)local_71c[1];
                uVar7 = *(uint *)(local_71c + 4);
              }
            }
            else {
              local_77c = (uint)*(ushort *)(pbVar13 + 0x4c);
              local_778 = *(int *)(pbVar13 + 0x48);
              local_774 = *(int *)(pbVar13 + 0x44);
              local_770 = *(int *)(pbVar13 + 0x40);
              local_76c = *(int *)(pbVar13 + 0x3c);
              local_768 = *(int *)(pbVar13 + 0x38);
              local_764 = *(int *)(pbVar13 + 0x34);
              local_760 = *(int *)(pbVar13 + 0x30);
              local_75c = *(UINT *)(pbVar13 + 0x2c);
              local_758 = *(int *)(pbVar13 + 0x28);
              local_754 = *(int *)(pbVar13 + 0x24);
              local_74c = *(int *)(pbVar13 + 0x1c);
              local_750 = (uint)pbVar13[0x20];
              local_748 = *(int *)(pbVar13 + 0x18);
              local_744 = *(DWORD *)(pbVar13 + 0x14);
              local_740 = (uint)pbVar13[0x10];
              local_780 = (uint)pbVar13[1];
              param12 = (uint)pbVar13[0xc];
              param11 = (uint)pbVar13[8];
              uVar11 = (uint)*(ushort *)(pbVar13 + 2);
              uVar7 = *(uint *)(pbVar13 + 4);
              local_714 = pbVar13;
            }
            snprintf((char *)local_710,0x3ff,
                     "[%s(%s)] Item(%d,%d) (%d,%d,%d) code(%d) local(%d,%d,%d), gentime(%d) de-partype(%d,%d) lv-ser(%d,%d) ver(%d), seed(%d), param(%d,%d,%d,%d,%d,%d) luck(%d) dur(%d,%lu) leftusagetime(%lu)\r\n"
                     ,this->m_AccountName,this->m_PlayerName,local_73c,local_72c,(uint)*local_714,
                     local_780,uVar11,uVar7,param11,param12,local_740,local_744,local_748,local_74c,
                     local_750,local_754,local_758,local_75c,local_760,local_764,local_768,local_76c
                     ,local_770,local_774,local_778,local_77c,local_728,local_724);
            local_311 = 0;
            puVar10 = local_710;
            do {
              puVar9 = puVar10;
              puVar10 = puVar9 + 1;
              uVar7 = *puVar9 + 0xfefefeff & ~*puVar9;
              uVar11 = uVar7 & 0x80808080;
            } while (uVar11 == 0);
            if ((uVar7 & 0x8080) == 0) {
              uVar11 = uVar11 >> 0x10;
              puVar10 = (uint *)((int)puVar9 + 6);
            }
            pItem = (KItem *)&DAT_00000001;
            fwrite(local_710,1,
                   (size_t)((int)puVar10 +
                           ((-3 - (uint)CARRY1((byte)uVar11,(byte)uVar11)) - (int)local_710)),pFVar5
                  );
            fclose(pFVar5);
          }
LAB_080d65fa:
                    /* Unresolved local var: FILE * fLog@[???] */
          if (pbVar13 == (byte *)0x0) {
LAB_080d67e6:
            if (local_71c != (byte *)0x0) {
              local_71c = local_71c + 0x6c;
                    /* try { // try from 080d6804 to 080d6ce1 has its CatchHandler @ 080d6e96 */
              KItem::~KItem(&local_310,(int)pItem);
              goto LAB_080d61f6;
            }
          }
          else {
LAB_080d6602:
            pbVar13 = pbVar13 + 0x54;
          }
LAB_080d6605:
                    /* try { // try from 080d660e to 080d6612 has its CatchHandler @ 080d6e96 */
          KItem::~KItem(&local_310,(int)pItem);
        }
        else {
          iVar2 = (int)(uVar11 & 0xf0) >> 4;
          if (iVar2 == 3) {
            pItem = (KItem *)&DAT_0824900f;
                    /* try { // try from 080d6777 to 080d67dd has its CatchHandler @ 080d6e7e */
            pFVar5 = fopen("itemtemporary_log","a+b");
            if (pFVar5 == (FILE *)0x0) goto LAB_080d65fa;
            sVar6 = strlen(this->m_PlayerName);
            fwrite(this->m_PlayerName,1,sVar6,pFVar5);
            sVar6 = 0x54;
            pbVar12 = pbVar13;
            if (pbVar13 == (byte *)0x0) {
              sVar6 = 0;
              pbVar12 = (byte *)0x0;
              if (local_71c != (byte *)0x0) {
                sVar6 = 0x6c;
                pbVar12 = local_71c;
              }
            }
            pItem = (KItem *)&DAT_00000001;
            fwrite(pbVar12,1,sVar6,pFVar5);
            fclose(pFVar5);
            if (pbVar13 != (byte *)0x0) goto LAB_080d6602;
            goto LAB_080d67e6;
          }
                    /* try { // try from 080d5fc2 to 080d61e7 has its CatchHandler @ 080d6e7e */
          BVar4 = KItemGenerator::Gen_Item
                            (::::g_pItemGen + local_310.m_GeneratorParam.nVersion,&local_310,
                             uVar11 & 0xf,iVar2,local_310.m_CommonAttrib.nDetailType,
                             local_310.m_CommonAttrib.nParticularType,
                             local_310.m_CommonAttrib.nSeries,local_310.m_CommonAttrib.nLevel,
                             local_310.m_GeneratorParam.nGeneratorLevel,
                             local_310.m_GeneratorParam.nLuck,0);
          if (BVar4 == 0) {
            if (pbVar13 == (byte *)0x0) {
              if (local_71c == (byte *)0x0) {
                uVar7 = (uint)DAT_00000020;
                iVar8 = _DAT_0000001c;
              }
              else {
                uVar7 = (uint)local_71c[0x20];
                iVar8 = *(int *)(local_71c + 0x1c);
                pbVar13 = local_71c;
              }
            }
            else {
              uVar7 = (uint)pbVar13[0x20];
              iVar8 = *(int *)(pbVar13 + 0x1c);
            }
            __in_chrg = 
            "DBLoading: Generating Item Failed!,Quality:%d, G:%d, D:%d, P:%d, Level:%d\n";
                    /* try { // try from 080d6d50 to 080d6d54 has its CatchHandler @ 080d6e7e */
            KSG_LogFile::printf_t
                      (&::::g_SysAlarmLogFile,
                       "DBLoading: Generating Item Failed!,Quality:%d, G:%d, D:%d, P:%d, Level:%d\n"
                       ,iVar2,uVar11 & 0xf,*(undefined4 *)(pbVar13 + 0x18),iVar8,uVar7);
            goto LAB_080d6d55;
          }
          if ((pbVar13 == (byte *)0x0) && (local_71c != (byte *)0x0)) {
            if (-1 < (char)local_71c[0x21]) goto LAB_080d5fe6;
LAB_080d6254:
            if ((pbVar13 != (byte *)0x0) || (pbVar12 = local_71c, local_71c == (byte *)0x0)) {
              pbVar12 = pbVar13;
            }
            local_310.m_nBindState = (pbVar12[0x21] == 0x80) - 2;
            if (local_310.m_CommonAttrib.bStack == 0) goto LAB_080d6011;
LAB_080d6280:
            if (0 < (int)local_728) {
                    /* Unresolved local var: int nMaxCount@[???] */
              uVar7 = local_310.m_nMaxDurability;
              if (local_310.m_nMaxDurability < 1) {
                uVar7 = 1;
              }
              if ((int)local_728 <= (int)uVar7) {
                if (0xffff < (int)local_728) {
                  local_728 = 0xffff;
                }
                local_310.m_nCurrentDur = local_728;
              }
            }
          }
          else {
            if ((char)pbVar13[0x21] < '\0') goto LAB_080d6254;
LAB_080d5fe6:
            if (pbVar13 == (byte *)0x0) {
              if (local_71c == (byte *)0x0) {
                pbVar12 = (byte *)0x0;
                local_310.m_nBindState = (uint)DAT_00000021 << 0x10;
              }
              else {
                local_310.m_nBindState = (uint)local_71c[0x21] << 0x10;
                pbVar12 = local_71c;
              }
            }
            else {
              local_310.m_nBindState = (uint)pbVar13[0x21] << 0x10;
              pbVar12 = pbVar13;
            }
            local_310.m_nBindState = local_310.m_nBindState | (uint)*(ushort *)(pbVar12 + 0x22);
            if (local_310.m_CommonAttrib.bStack != 0) goto LAB_080d6280;
LAB_080d6011:
            if (local_310.m_nMaxDurability != 0xffffffff) {
              if ((pbVar13 != (byte *)0x0) || (pbVar12 = local_71c, local_71c == (byte *)0x0)) {
                pbVar12 = pbVar13;
              }
              if (*(short *)(pbVar12 + 0x4c) != 0) {
                if ((pbVar13 != (byte *)0x0) || (pbVar12 = local_71c, local_71c == (byte *)0x0)) {
                  pbVar12 = pbVar13;
                }
                local_310.m_nMaxDurability = (int)*(ushort *)(pbVar12 + 0x4c);
              }
            }
            if (((local_310.m_nCurrentDur != 0xffffffff) && (local_728 != 0)) &&
               (local_310.m_nCurrentDur = local_728, 0xffff < (int)local_728)) {
              local_310.m_nCurrentDur = 0xffff;
            }
            if (((::::g_GlobalSetting.m_bRemoveForItemAbradeToZero == 0) &&
                (local_310.m_nCurrentDur != 0xffffffff)) && (local_728 == 0)) {
              if ((pbVar13 != (byte *)0x0) || (pbVar12 = local_71c, local_71c == (byte *)0x0)) {
                pbVar12 = pbVar13;
              }
              if (*(short *)(pbVar12 + 0x4c) != 0) {
                local_310.m_nCurrentDur = 0;
              }
            }
          }
          if (local_724 != 0) {
            local_310.m_dwLeftUsageTime = local_724;
          }
          if (pbVar13 == (byte *)0x0) {
            if (local_71c == (byte *)0x0) {
              pbVar12 = (byte *)0x0;
              local_310.m_dwGenTime = _DAT_00000014;
              local_310.m_GeneratorParam.uRandomSeed = _DAT_0000002c;
            }
            else {
              local_310.m_dwGenTime = *(DWORD *)(local_71c + 0x14);
              local_310.m_GeneratorParam.uRandomSeed = *(UINT *)(local_71c + 0x2c);
              pbVar12 = local_71c;
            }
          }
          else {
            local_310.m_dwGenTime = *(DWORD *)(pbVar13 + 0x14);
            local_310.m_GeneratorParam.uRandomSeed = *(UINT *)(pbVar13 + 0x2c);
            pbVar12 = pbVar13;
          }
          if (*(int *)(pbVar12 + 0x18) == 0xb) {
            if ((pbVar13 != (byte *)0x0) || (pbVar12 = local_71c, local_71c == (byte *)0x0)) {
              pbVar12 = pbVar13;
            }
            if (*(int *)(pbVar12 + 0x44) == 0) goto LAB_080d60e0;
            if (pbVar13 == (byte *)0x0) {
              if (local_71c == (byte *)0x0) {
                pbVar12 = (byte *)0x0;
                local_310.m_aryBaseAttrib[0].nValue[1] = _DAT_00000030;
              }
              else {
                local_310.m_aryBaseAttrib[0].nValue[1] = *(int *)(local_71c + 0x30);
                pbVar12 = local_71c;
              }
            }
            else {
              local_310.m_aryBaseAttrib[0].nValue[1] = *(int *)(pbVar13 + 0x30);
              pbVar12 = pbVar13;
            }
            if ((*(int *)(pbVar12 + 0x44) == 2) &&
               (local_310.m_aryBaseAttrib[6].nAttribType == 0xbb)) {
              if (pbVar13 == (byte *)0x0) {
                if (local_71c == (byte *)0x0) {
                  pbVar12 = (byte *)0x0;
                  local_310.m_aryBaseAttrib[0].nValue[0] = _DAT_00000030;
                }
                else {
                  local_310.m_aryBaseAttrib[0].nValue[0] = *(int *)(local_71c + 0x30);
                  pbVar12 = local_71c;
                }
              }
              else {
                local_310.m_aryBaseAttrib[0].nValue[0] = *(int *)(pbVar13 + 0x30);
                pbVar12 = pbVar13;
              }
              local_310.m_aryBaseAttrib[6].nValue[0] = *(int *)(pbVar12 + 0x34);
              bVar1 = true;
              goto LAB_080d60e2;
            }
            if ((pbVar13 != (byte *)0x0) || (pbVar12 = local_71c, local_71c == (byte *)0x0)) {
              pbVar12 = pbVar13;
            }
            bVar1 = true;
            if (*(int *)(pbVar12 + 0x44) != 1) goto LAB_080d60e2;
            if ((pbVar13 != (byte *)0x0) || (pbVar12 = local_71c, local_71c == (byte *)0x0)) {
              pbVar12 = pbVar13;
            }
            local_310.m_aryBaseAttrib[0].nValue[0] = *(int *)(pbVar12 + 0x30);
            bVar1 = true;
            if (pbVar13 != (byte *)0x0) goto LAB_080d60ea;
LAB_080d6330:
            if (local_71c != (byte *)0x0) {
              local_71c = local_71c + 0x6c;
            }
          }
          else {
LAB_080d60e0:
            bVar1 = false;
LAB_080d60e2:
            if (pbVar13 == (byte *)0x0) goto LAB_080d6330;
LAB_080d60ea:
            pbVar13 = pbVar13 + 0x54;
          }
          local_14 = ret_normal;
          pItem = &local_310;
          nItemIdx = (undefined1 *)
                     KItemSet::Add(&::::ItemSet,pItem,this->m_nPlayerIndex,
                                   ::::g_dupedItemSetting.m_OpLevel,&local_14,(IItemEnv *)0x0);
          if ((uint)(local_14 + ~ret_mark_exist) < 2) goto LAB_080d6605;
          if ((int)nItemIdx < 1) {
                    /* try { // try from 080d6d82 to 080d6dfa has its CatchHandler @ 080d6e7e */
            iVar2 = KItemSet::GetItemCount(&::::ItemSet,-1);
            __in_chrg = "DBLoading: Add Item to ItemSet Failed! Count:%d\n";
            KSG_LogFile::printf_t
                      (&::::g_SysAlarmLogFile,"DBLoading: Add Item to ItemSet Failed! Count:%d\n",
                       iVar2);
LAB_080d6d55:
                    /* try { // try from 080d6d5e to 080d6d62 has its CatchHandler @ 080d6e96 */
            KItem::~KItem(&local_310,(int)__in_chrg);
            return -1;
          }
          pData = nItemIdx;
          BVar4 = _AddItemToList(this,(int)nItemIdx,local_738,local_734,local_730);
          if (BVar4 == 0) {
            KItemSet::Remove(&::::ItemSet,(int)nItemIdx,0,enumItemCMode_Normal,1);
            __in_chrg = "DBLoading: Add Item to Player Failed! Place:%d, X:%d, Y:%d\n";
            KSG_LogFile::printf_t
                      (&::::g_SysAlarmLogFile,
                       "DBLoading: Add Item to Player Failed! Place:%d, X:%d, Y:%d\n",local_738,
                       local_734,local_730);
            goto LAB_080d6d55;
          }
          if (bVar1) {
                    /* Unresolved local var: MIX_PROTOCOL data@[???] */
            local_98 = 0xc4;
            local_95 = 2;
            local_97 = 0xf;
            local_94 = ::::Item[(int)nItemIdx].m_dwID;
            local_90 = ::::Item[(int)nItemIdx].m_aryBaseAttrib[0].nValue[0];
            local_8c = ::::Item[(int)nItemIdx].m_aryBaseAttrib[6].nValue[0];
            pData = &local_98;
            SendData(this,pData,0x10);
          }
                    /* try { // try from 080d61f1 to 080d61f5 has its CatchHandler @ 080d6e96 */
          KItem::~KItem(&local_310,(int)pData);
        }
LAB_080d61f6:
        local_72c = local_72c + 1;
      } while ((int)local_72c < (int)local_718);
    }
    if (pbVar13 == (byte *)0x0) {
      pbVar13 = local_71c;
    }
    *pItemBuffer = pbVar13;
    iVar2 = 0;
    if (local_73c <= *nParam) {
      KItemList::ConfirmDeactivation(&this->m_ItemList);
      return 1;
    }
  }
  return iVar2;
}

// ============================================================================
// KPlayer::SavePlayerItemList
// Address : 0x080d6ea0  |  Size: 1613 bytes
// Symbol  : _ZN7KPlayer18SavePlayerItemListEPhi
// ============================================================================
/* DWARF original prototype: int SavePlayerItemList(KPlayer * this, BYTE * pRoleBuffer, BOOL
   bQuitSave) */

int __thiscall KPlayer::SavePlayerItemList(KPlayer *this,BYTE *pRoleBuffer,BOOL bQuitSave)

{
  WORD WVar1;
  KLinkNode *pKVar2;
  int iVar3;
  int iVar4;
  DWORD DVar5;
  BOOL BVar6;
  int iVar7;
  KPlayer *pKVar8;
  KPlayer *pKVar9;
  LPCSTR pCVar10;
  uint uVar11;
  KItem *pKVar12;
  uint uVar13;
  KItem *pKVar14;
  int iVar15;
  TDBItemDataEx *pItemData;
  short local_14c;
  pair<std::_Rb_tree_iterator<std::pair<const_int,_int>_>,bool> local_13c;
  CHAR local_134 [256];
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_34;
  pair<const_int,int> local_1c;
  
                    /* Unresolved local var: TRoleData * pRoleData@[???]
                       Unresolved local var: int nItemCount@[???]
                       Unresolved local var: _CheckItemDupedMap mapItemDuped@[???]
                       Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nItemIndex@[???] */
  iVar15 = 0;
  local_34._M_impl._M_header._M_color = _S_red;
  local_34._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  pItemData = (TDBItemDataEx *)(pRoleBuffer + *(int *)(pRoleBuffer + 0x18b));
  local_34._M_impl._M_node_count = 0;
  local_34._M_impl._M_header._M_left = &local_34._M_impl._M_header;
  local_14c = 0;
  local_34._M_impl._M_header._M_right = local_34._M_impl._M_header._M_left;
  do {
                    /* Unresolved local var: int nItemBelongPlayerIdx@[???]
                       Unresolved local var: int nQuality@[???]
                       Unresolved local var: int nBindState@[???]
                       Unresolved local var: DWORD dwCurDurability@[???]
                       Unresolved local var: BYTE * pbFeature@[???]
                       Unresolved local var: WORD wCurrencyType@[???]
                       Unresolved local var: WORD wPlace@[???] */
    if ((((this->m_ItemList).m_UseIdx.m_nSize <= iVar15) ||
        (pKVar2 = (this->m_ItemList).m_UseIdx.pNode, pKVar2 == (KLinkNode *)0x0)) ||
       (iVar15 = pKVar2[iVar15].nNext, iVar15 == 0)) break;
    iVar3 = (this->m_ItemList).m_Items[iVar15].nIdx;
    if ((0 < iVar3) && (iVar3 < ::::g_GlobalSetting.m_nMaxItemCount)) {
      iVar4 = (this->m_ItemList).m_Items[iVar15].nPlace;
      pKVar14 = ::::Item + iVar3;
      uVar11 = pKVar14->m_nBelong;
      if ((iVar4 == 5) || ((pKVar14->m_dwID < 100 || (uVar11 != this->m_nPlayerIndex)))) {
        uVar11 = uVar11 & -(uint)(uVar11 - 1 < 0x4af);
        if (bQuitSave != 0) {
                    /* Unresolved local var: char[256] szCmd@[???] */
          pKVar8 = ::::Player + uVar11;
          pKVar9 = ::::Player + uVar11;
          DVar5 = pKVar14->m_dwID;
          BVar6 = (this->m_cTrade).m_bIsTrading;
          iVar7 = (this->m_cMenuState).m_nState;
                    /* try { // try from 080d7052 to 080d742c has its CatchHandler @ 080d74c9 */
          pCVar10 = KItem::GetGmCommand(pKVar14,local_134,0x100);
          KSG_LogFile::printf_t
                    (&::::g_SysAlarmLogFile,
                     "(ERR)\t[ITEM]\tSave Error: <%s: %s>, ID(%d), Pos(%d), TradeState(%d,%d), CurPlayer(%s,%s), BelongPlayer(%s,%s)\r\n"
                     ,::::Item[iVar3].m_CommonAttrib.szItemName,pCVar10,DVar5,iVar4,iVar7,BVar6,
                     this->m_AccountName,this->m_PlayerName,pKVar9->m_AccountName,
                     pKVar8->m_PlayerName);
        }
      }
      else if ((pKVar14->m_CommonAttrib).nItemQuality != 3) {
        if (((pKVar14->m_nBindState != 0) || ((pKVar14->m_forbitProp).bForbitThrowAway != '\0')) ||
           ((pKVar14->m_forbitProp).bIsValuable != '\0')) {
                    /* Unresolved local var: _DupedInsert ret@[???] */
          local_1c.second = 1;
          local_1c.first = iVar3;
          std::
          _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
          ::insert_unique(&local_13c,&local_34,&local_1c);
          if (local_13c.second == false) {
            pKVar14 = ::::Item + iVar3;
            KSG_LogFile::printf_t
                      (&::::g_SysAlarmLogFile,
                       "(ERR)\t[ITEM]\tSame Item In Player(%s, %s): <%s(%d,%d,%d,%d,%d)>, GenTime:%u, RandSeed:%u\r\n"
                       ,this->m_AccountName,this->m_PlayerName,(pKVar14->m_CommonAttrib).szItemName,
                       (pKVar14->m_CommonAttrib).nItemGenre,(pKVar14->m_CommonAttrib).nDetailType,
                       (pKVar14->m_CommonAttrib).nParticularType,(pKVar14->m_CommonAttrib).nLevel,
                       (pKVar14->m_CommonAttrib).nSeries,pKVar14->m_dwGenTime,
                       (pKVar14->m_GeneratorParam).uRandomSeed);
            goto LAB_080d6f83;
          }
        }
        memset(pItemData,0,0x6c);
        (pItemData->super_TDBItemDataStd).btexparam1 = ::::Item[iVar3].m_arybtExParam[0];
        (pItemData->super_TDBItemDataStd).btexparam2 = ::::Item[iVar3].m_arybtExParam[1];
        pKVar14 = ::::Item;
        pKVar12 = ::::Item + iVar3;
        (pItemData->super_TDBItemDataStd).wexparam = ::::Item[iVar3].m_wExParam;
        (pItemData->super_TDBItemDataStd).iequipclasscode =
             (uint)(byte)(pKVar12->m_CommonAttrib).nItemQuality * 0x10 +
             (uint)(byte)(pKVar12->m_CommonAttrib).nItemGenre;
        (pItemData->super_TDBItemDataStd).igentime = pKVar14[iVar3].m_dwGenTime;
        iVar4 = (pKVar12->m_CommonAttrib).nItemQuality;
        if ((iVar4 == 1) || (iVar4 == 4)) {
          (pItemData->super_TDBItemDataStd).idetailtype = (pKVar12->m_CommonAttrib).nRecordIndex;
        }
        else {
          (pItemData->super_TDBItemDataStd).idetailtype = (pKVar12->m_CommonAttrib).nDetailType;
        }
        (pItemData->super_TDBItemDataStd).iparticulartype =
             pKVar14[iVar3].m_CommonAttrib.nParticularType;
        (pItemData->super_TDBItemDataStd).ilevel = (BYTE)pKVar14[iVar3].m_CommonAttrib.nLevel;
        iVar4 = ::::Item[iVar3].m_nBindState;
        if (iVar4 < 0) {
          (pItemData->super_TDBItemDataStd).iBindFlag = ((iVar4 != -1) - 1U & 0xc0) - 0x40;
          (pItemData->super_TDBItemDataStd).iDeBindTime = 0x8000;
        }
        else if (iVar4 == 0) {
          (pItemData->super_TDBItemDataStd).iBindFlag = '\0';
          (pItemData->super_TDBItemDataStd).iDeBindTime = 0;
        }
        else {
          (pItemData->super_TDBItemDataStd).iBindFlag = (BYTE)((uint)iVar4 >> 0x10);
          (pItemData->super_TDBItemDataStd).iDeBindTime = (WORD)iVar4;
        }
        (pItemData->super_TDBItemDataStd).iseries = ::::Item[iVar3].m_CommonAttrib.nSeries;
        (pItemData->super_TDBItemDataStd).byLocal = (BYTE)(this->m_ItemList).m_Items[iVar15].nPlace;
        (pItemData->super_TDBItemDataStd).byX = (BYTE)(this->m_ItemList).m_Items[iVar15].nX;
        (pItemData->super_TDBItemDataStd).byY = (BYTE)(this->m_ItemList).m_Items[iVar15].nY;
        pKVar14 = ::::Item;
        (pItemData->super_TDBItemDataStd).iequipversion = ::::Item[iVar3].m_GeneratorParam.nVersion;
        (pItemData->super_TDBItemDataStd).irandseed = pKVar14[iVar3].m_GeneratorParam.uRandomSeed;
        (pItemData->super_TDBItemDataStd).iparam1 =
             pKVar14[iVar3].m_GeneratorParam.nGeneratorLevel[0];
        (pItemData->super_TDBItemDataStd).iparam2 =
             pKVar14[iVar3].m_GeneratorParam.nGeneratorLevel[1];
        (pItemData->super_TDBItemDataStd).iparam3 =
             pKVar14[iVar3].m_GeneratorParam.nGeneratorLevel[2];
        (pItemData->super_TDBItemDataStd).iparam4 =
             pKVar14[iVar3].m_GeneratorParam.nGeneratorLevel[3];
        (pItemData->super_TDBItemDataStd).iparam5 =
             pKVar14[iVar3].m_GeneratorParam.nGeneratorLevel[4];
        (pItemData->super_TDBItemDataStd).iparam6 =
             pKVar14[iVar3].m_GeneratorParam.nGeneratorLevel[5];
        (pItemData->super_TDBItemDataStd).ilucky = pKVar14[iVar3].m_GeneratorParam.nLuck;
        uVar11 = pKVar14[iVar3].m_nCurrentDur;
        (pItemData->super_TDBItemDataStd).wMaxDurability = (WORD)pKVar14[iVar3].m_nMaxDurability;
                    /* Unresolved local var: DWORD dwDurabilityLeftUsageTime@[???] */
        uVar13 = uVar11 & 0x800000ff;
        (pItemData->super_TDBItemDataStd).byHiCurDurability = (BYTE)(uVar11 >> 8);
        pKVar14 = ::::Item;
        if (::::Item[iVar3].m_dwLeftUsageTime != 0xffffffff) {
          uVar13 = uVar13 | (::::Item[iVar3].m_dwLeftUsageTime & 0x1fffff) << 8 | 0x40000000;
        }
        (pItemData->super_TDBItemDataStd).idurability_leftusagetime = uVar13;
        (pItemData->super_TDBItemDataStd).wPlatinaMagic1Idx = pKVar14[iVar3].m_wPlatinaMagicIdx[0];
        (pItemData->super_TDBItemDataStd).wPlatinaMagic2Idx = pKVar14[iVar3].m_wPlatinaMagicIdx[1];
        pKVar14 = ::::Item;
        (pItemData->super_TDBItemDataStd).bFeature1 = (BYTE)::::Item[iVar3].m_dwNewFeatureNo;
        (pItemData->super_TDBItemDataStd).bFeature2 =
             *(BYTE *)((int)&pKVar14[iVar3].m_dwNewFeatureNo + 1);
        (pItemData->super_TDBItemDataStd).bFeature3 =
             *(BYTE *)((int)&pKVar14[iVar3].m_dwNewFeatureNo + 2);
        (pItemData->super_TDBItemDataStd).bFeature4 =
             *(BYTE *)((int)&pKVar14[iVar3].m_dwNewFeatureNo + 3);
        pKVar14 = ::::Item;
        if (::::Item[iVar3].m_CommonAttrib.nDetailType == 0xb) {
          if (::::Item[iVar3].m_aryBaseAttrib[6].nAttribType == 0xbb) {
            (pItemData->super_TDBItemDataStd).iparam1 = 2;
            (pItemData->super_TDBItemDataStd).iparam2 = pKVar14[iVar3].m_aryBaseAttrib[0].nValue[0];
            (pItemData->super_TDBItemDataStd).iparam3 = pKVar14[iVar3].m_aryBaseAttrib[6].nValue[0];
          }
          else if (::::Item[iVar3].m_aryBaseAttrib[0].nValue[1] == 1) {
            (pItemData->super_TDBItemDataStd).iparam1 = 1;
            (pItemData->super_TDBItemDataStd).iparam2 = pKVar14[iVar3].m_aryBaseAttrib[0].nValue[0];
          }
        }
        local_14c = local_14c + 1;
        pItemData->iexpiredtime = pKVar14[iVar3].m_dwExpiredTime;
        WVar1 = ::::Item[iVar3].m_wCurrencyType;
        pItemData->wComeFromPlace = ::::Item[iVar3].m_wComeFromPlace;
        pItemData->wCurrencyType = WVar1;
        pItemData = pItemData + 1;
      }
    }
LAB_080d6f83:
  } while (-1 < iVar15);
  *(short *)(pRoleBuffer + 0x17b) = local_14c;
  *(int *)(pRoleBuffer + 399) = (int)pItemData - (int)pRoleBuffer;
  *(int *)(pRoleBuffer + 0x193) = (int)pItemData - (int)pRoleBuffer;
                    /* try { // try from 080d6fc1 to 080d6fc5 has its CatchHandler @ 080d74e5 */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&local_34,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)local_34._M_impl._M_header._M_parent);
  return 1;
}

// ============================================================================
// KPlayer::LoadPlayerTaskList
// Address : 0x080d74f0  |  Size: 446 bytes
// Symbol  : _ZN7KPlayer18LoadPlayerTaskListEPhRS0_Rj
// ============================================================================
/* DWARF original prototype: int LoadPlayerTaskList(KPlayer * this, BYTE * pRoleBuffer, BYTE * *
   pTaskBuffer, uint * nParam) */

int __thiscall
KPlayer::LoadPlayerTaskList(KPlayer *this,BYTE *pRoleBuffer,BYTE **pTaskBuffer,uint *nParam)

{
  DWORD *pDVar1;
  KNode *pKVar2;
  uint uVar3;
  int nNo;
  uint uVar4;
  int *piVar5;
  uint uVar6;
  
                    /* Unresolved local var: int nTaskCount@[???]
                       Unresolved local var: int nTaskId@[???]
                       Unresolved local var: int nTaskDegee@[???]
                       Unresolved local var: int _nOffset@[???]
                       Unresolved local var: int nBegin@[???]
                       Unresolved local var: int nEnd@[???]
                       Unresolved local var: TDBTaskData * pTaskData@[???] */
  pKVar2 = (this->m_PlayerStationList).m_pHead;
  while (pKVar2 != (KNode *)0x0) {
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: KNode * pNode@[???] */
    KList::Remove(&this->m_PlayerStationList,pKVar2->m_pPrev,pKVar2->m_pNext,pKVar2);
    (*pKVar2->_vptr_KNode[1])(pKVar2);
    pKVar2 = (this->m_PlayerStationList).m_pHead;
  }
  pKVar2 = (this->m_PlayerWayPointList).m_pHead;
  while (pKVar2 != (KNode *)0x0) {
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: KNode * pNode@[???] */
    KList::Remove(&this->m_PlayerWayPointList,pKVar2->m_pPrev,pKVar2->m_pNext,pKVar2);
    (*pKVar2->_vptr_KNode[1])(pKVar2);
    pKVar2 = (this->m_PlayerWayPointList).m_pHead;
  }
  if (*nParam == 0) {
    KPlayerTask::Release(&this->m_cTask);
  }
  piVar5 = (int *)*pTaskBuffer;
  uVar6 = *nParam;
  if ((int)piVar5 - (int)pRoleBuffer == *(int *)(pRoleBuffer + 0x17f) + uVar6 * 8) {
    uVar4 = 1;
    uVar3 = (uint)(*(int *)(pRoleBuffer + 0x18b) - *(int *)(pRoleBuffer + 0x17f)) >> 3;
    if (uVar3 != 0) {
      if (uVar6 < uVar3) {
        uVar4 = uVar6 + 10;
        if ((int)uVar3 < (int)(uVar6 + 10)) {
          uVar4 = uVar3;
        }
                    /* Unresolved local var: int i@[???] */
        *nParam = uVar4;
        if ((int)uVar6 < (int)uVar4) {
          do {
            while( true ) {
              nNo = *piVar5;
              pDVar1 = (DWORD *)(piVar5 + 1);
              if (5999 < nNo) break;
              uVar6 = uVar6 + 1;
              piVar5 = piVar5 + 2;
              KPlayerTask::SetSaveVal(&this->m_cTask,nNo,*pDVar1);
              if ((int)uVar4 <= (int)uVar6) goto LAB_080d7623;
            }
            uVar6 = uVar6 + 1;
            piVar5 = piVar5 + 2;
          } while ((int)uVar6 < (int)uVar4);
        }
LAB_080d7623:
        *pTaskBuffer = (BYTE *)piVar5;
        uVar4 = (uint)(uVar3 <= *nParam);
      }
      else {
        KSG_LogFile::printf(&::::g_SysAlarmLogFile,"Loading Player Task Failed! For:Task-Count\n");
        uVar4 = 0xffffffff;
      }
    }
  }
  else {
    KSG_LogFile::printf_t
              (&::::g_SysAlarmLogFile,"(ERR)\t[PLAYER]\tLoad %s MisMatch! CurPlayer(%s, %s)\r\n",
               "DBTaskData",this->m_AccountName,this->m_PlayerName);
    uVar4 = 0xffffffff;
  }
  return uVar4;
}

// ============================================================================
// KPlayer::LoadPlayerStateList
// Address : 0x080d7770  |  Size: 1001 bytes
// Symbol  : _ZN7KPlayer19LoadPlayerStateListEPhRS0_Rj
// ============================================================================
/* DWARF original prototype: int LoadPlayerStateList(KPlayer * this, BYTE * pRoleBuffer, BYTE * *
   pStateBuffer, uint * nParam) */

int __thiscall
KPlayer::LoadPlayerStateList(KPlayer *this,BYTE *pRoleBuffer,BYTE **pStateBuffer,uint *nParam)

{
  uint uVar1;
  ulong ulSkillID;
  ulong ulSkillLevel;
  bool bVar2;
  int iVar3;
  BOOL BVar4;
  int iVar5;
  time_t tVar6;
  KSkill *this_00;
  uint uVar7;
  TDBStateData *pStateData;
  int i;
  KNpcFeature local_38;
  
                    /* Unresolved local var: TRoleData * pRoleData@[???] */
  iVar3 = 0;
  if (pRoleBuffer != (BYTE *)0x0) {
    iVar3 = (int)*(short *)(pRoleBuffer + 0x17d);
    pStateData = (TDBStateData *)(pRoleBuffer + *(int *)(pRoleBuffer + 399));
    if (0 < iVar3) {
      i = 0;
LAB_080d77a7:
      do {
        switch(pStateData->nType) {
        case '\x01':
          ulSkillID = pStateData->nParams[0];
                    /* Unresolved local var: KSkill * pSkill@[???] */
          if ((((((int)ulSkillID < 1) || (pStateData->nParams[1] == 0)) ||
               (pStateData->nParams[3] == 0)) ||
              ((ulSkillLevel = pStateData->nParams[2], 0x7ce < ulSkillID - 1 ||
               ((int)ulSkillLevel < 1)))) || (0x3f < (int)ulSkillLevel))
          goto switchD_080d77b2_caseD_2;
          this_00 = *(KSkill **)
                     (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                     (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc);
          if ((this_00 == (KSkill *)0x0) &&
             (this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
             this_00 == (KSkill *)0x0)) {
LAB_080d793b:
            iVar3 = (int)*(short *)(pRoleBuffer + 0x17d);
            goto switchD_080d77b2_caseD_2;
          }
          iVar3 = (*(this_00->super_ISkill)._vptr_ISkill[4])(this_00);
          if (iVar3 == 2) {
            if (pStateData->nParams[1] == 1) {
              iVar3 = pStateData->nParams[3];
            }
            else {
              if (pStateData->nParams[1] != 2) goto LAB_080d793b;
                    /* Unresolved local var: TSkillState * pSkillState@[???]
                       Unresolved local var: ISkill * pSkill@[???]
                       Unresolved local var: int nTime@[???]
                       Unresolved local var: int nTrueTime@[???]
                       Unresolved local var: DWORD dwCurTime@[???] */
              uVar7 = 0;
              uVar1 = pStateData->nParams[3];
              if (::::g_ServerTime.m_dwServerStartTime != 0) {
                tVar6 = time((time_t *)0x0);
                uVar7 = tVar6 + ::::g_ServerTime.m_nTimeDelta;
              }
              if (uVar1 <= uVar7) goto LAB_080d7a79;
                    /* Unresolved local var: DWORD dwCurTime@[???] */
              iVar5 = 0;
              iVar3 = pStateData->nParams[3];
              if (::::g_ServerTime.m_dwServerStartTime != 0) {
                tVar6 = time((time_t *)0x0);
                iVar5 = tVar6 + ::::g_ServerTime.m_nTimeDelta;
              }
              iVar3 = (iVar3 - iVar5) * 0x12;
            }
            if (0 < iVar3) {
              KSkill::CastInitiativeSkill
                        (this_00,this->m_nIndex,-1,this->m_nIndex,0,1,pStateData->nParams[1],iVar3,
                         pStateData->nParams[3],(uint)((char)pStateData->nParams[4] != '\0'));
              iVar3 = (int)*(short *)(pRoleBuffer + 0x17d);
              goto switchD_080d77b2_caseD_2;
            }
            goto LAB_080d793b;
          }
LAB_080d7a79:
          iVar3 = (int)*(short *)(pRoleBuffer + 0x17d);
          goto LAB_080d78b7;
        case '\x02':
          goto switchD_080d77b2_caseD_2;
        case '\x03':
                    /* Unresolved local var: TFeatureInfo * pDBFeatureInfo@[???]
                       Unresolved local var: KNpcFeature nfDBFeature@[???] */
          local_38.m_nAvailableTime = 0;
          local_38.m_nNpcSettingIdx = 0;
          local_38.m_nHelmType = 0;
          local_38.m_nArmorType = 0;
          local_38.m_nWeaponType = 0;
          local_38.m_nHorseType = -1;
          local_38.m_nMantleType = -1;
          local_38.m_eFeaturePriority = (FEATURE_PRIORITY)(byte)pStateData->nParams[0];
          local_38.m_eFeatureState = (FEATURE_STATE)*(byte *)((int)pStateData->nParams + 1);
          local_38.m_eAvailableTimeType = (STATE_TIME_TYPE)*(byte *)((int)pStateData->nParams + 2);
          if (local_38.m_eAvailableTimeType < state_time_truetime) {
            local_38.m_nAvailableTime = *(uint *)((int)pStateData->nParams + 3);
          }
          else if (local_38.m_eAvailableTimeType == state_time_truetime) {
            iVar3 = *(int *)((int)pStateData->nParams + 3);
            tVar6 = time((time_t *)0x0);
            local_38.m_nAvailableTime = (iVar3 - tVar6) * 0x12;
            local_38.m_nAvailableTime =
                 local_38.m_nAvailableTime & ~(local_38.m_nAvailableTime >> 0x1f);
          }
          local_38.m_nNpcSettingIdx = *(int *)((int)pStateData->nParams + 7);
          local_38.m_nHelmType = (int)*(ushort *)((int)pStateData->nParams + 0xb);
          local_38.m_nArmorType = (int)*(ushort *)((int)pStateData->nParams + 0xd);
          local_38.m_nWeaponType = (int)*(ushort *)((int)pStateData->nParams + 0xf);
          local_38.m_nHorseType = (int)*(ushort *)((int)pStateData->nParams + 0x11);
          KNpc::ChangeFeature(::::Npc + this->m_nIndex,&local_38);
          i = i + 1;
          pStateData = pStateData + 1;
          iVar3 = (int)*(short *)(pRoleBuffer + 0x17d);
          if (iVar3 <= i) goto LAB_080d77fd;
          break;
        case '\x04':
                    /* Unresolved local var: int i@[???] */
          if ((short)pStateData->nParams[0] != 0) {
            iVar3 = 1;
            do {
              KPlayerEvent::AddEvent
                        (&this->m_cEvent,*(WORD *)((int)pStateData->nParams + iVar3 * 4 + 2),
                         (WORD)pStateData->nParams[iVar3]);
              bVar2 = iVar3 < (int)(uint)(ushort)pStateData->nParams[0];
              iVar3 = iVar3 + 1;
            } while (bVar2);
            goto LAB_080d7a79;
          }
switchD_080d77b2_caseD_2:
                    /* Unresolved local var: TPlayerEventInfo * pEventInfo@[???] */
LAB_080d78b7:
          pStateData = pStateData + 1;
          i = i + 1;
          if (iVar3 <= i) goto LAB_080d77fd;
          break;
        case '\x05':
          goto switchD_080d77b2_caseD_5;
        case '\a':
                    /* Unresolved local var: TCustomStructHeader * pDBStructHeader@[???] */
          if ((char)pStateData->nParams[0] == '\0') {
            BVar4 = KPlayerPartnerCtrl::Load
                              (&this->m_cPartnerCtrl,(TPlayerPartnerData *)pStateData->nParams);
            if (BVar4 == 0) {
              return -1;
            }
            iVar3 = (int)*(short *)(pRoleBuffer + 0x17d);
          }
          pStateData = (TDBStateData *)
                       ((int)pStateData->nParams + *(int *)((int)pStateData->nParams + 1));
        default:
          i = i + 1;
          if (iVar3 <= i) goto LAB_080d77fd;
        }
      } while( true );
    }
LAB_080d77fd:
    *pStateBuffer = (BYTE *)pStateData;
    *nParam = 1;
    iVar3 = 1;
  }
  return iVar3;
switchD_080d77b2_caseD_5:
  KPlayerTitle::LoadTitles(&this->m_PlayerTitle,pStateData);
  i = i + 1;
  pStateData = pStateData + 1;
  iVar3 = (int)*(short *)(pRoleBuffer + 0x17d);
  if (iVar3 <= i) goto LAB_080d77fd;
  goto LAB_080d77a7;
}

// ============================================================================
// KPlayer::SavePlayerBaseInfo
// Address : 0x080d7b60  |  Size: 1621 bytes
// Symbol  : _ZN7KPlayer18SavePlayerBaseInfoEPhi
// ============================================================================
/* DWARF original prototype: int SavePlayerBaseInfo(KPlayer * this, BYTE * pRoleBuffer, BOOL
   bQuitSave) */

int __thiscall KPlayer::SavePlayerBaseInfo(KPlayer *this,BYTE *pRoleBuffer,BOOL bQuitSave)

{
  int iVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  KNpc *pKVar4;
  undefined2 uVar5;
  int iVar6;
  DWORD DVar7;
  undefined4 uVar8;
  time_t tVar9;
  KNpc *pNpc;
  
                    /* Unresolved local var: TRoleData * pRoleData@[???]
                       Unresolved local var: TRoleBaseInfo * pBaseInfo@[???]
                       Unresolved local var: int nCashMoney@[???]
                       Unresolved local var: int nSaveMoney@[???] */
  pKVar4 = ::::Npc;
  iVar1 = this->m_nIndex;
  iVar6 = -1;
  if (0 < iVar1) {
    memset(pRoleBuffer,0,0x198);
    pRoleBuffer[0] = '\x02';
    pRoleBuffer[1] = '\0';
    pRoleBuffer[2] = '\0';
    pRoleBuffer[3] = '\0';
    pRoleBuffer[0x175] = '\x01';
    strcpy((char *)(pRoleBuffer + 8),this->m_PlayerName);
    if (this->m_AccountName[0] != '\0') {
      strcpy((char *)(pRoleBuffer + 0x49),this->m_AccountName);
    }
    *(DWORD *)(pRoleBuffer + 0x117) = this->m_dwPlayGameTime;
    *(int *)(pRoleBuffer + 0x12d) = this->m_nSaveFlag;
    *(int *)(pRoleBuffer + 0x10b) = this->m_nAttributePoint;
    *(int *)(pRoleBuffer + 0x10f) = this->m_nSkillPoint;
    *(int *)(pRoleBuffer + 0xdb) = this->m_nStrength;
    *(int *)(pRoleBuffer + 0xdf) = this->m_nDexterity;
    *(int *)(pRoleBuffer + 0xe3) = this->m_nVitality;
    *(int *)(pRoleBuffer + 0xe7) = this->m_nEngergy;
    *(int *)(pRoleBuffer + 0xeb) = this->m_nLucky;
    DVar7 = KPlayerTong::GetTongNameID(&this->m_cTong);
    *(DWORD *)(pRoleBuffer + 0x131) = DVar7;
    if (bQuitSave != 0) {
                    /* Unresolved local var: DWORD dwCurTime@[???] */
      iVar6 = 0;
      if (::::g_ServerTime.m_dwServerStartTime != 0) {
        tVar9 = time((time_t *)0x0);
        iVar6 = tVar9 + ::::g_ServerTime.m_nTimeDelta;
      }
      *(int *)(pRoleBuffer + 0x13d) = iVar6;
    }
    uVar2 = (undefined4)this->m_nExp;
    uVar3 = *(undefined4 *)((int)&this->m_nExp + 4);
    *(DWORD *)(pRoleBuffer + 0x39) = this->m_dwLastExchangeTime;
    *(DWORD *)(pRoleBuffer + 0x41) = this->m_dwLastOfflineTime;
    *(DWORD *)(pRoleBuffer + 0x3d) = this->m_dwLoginTime;
    *(short *)(pRoleBuffer + 0x11f) = (short)pKVar4[iVar1].m_HeadImage;
    uVar8 = __moddi3(uVar2,uVar3,2000000000,0);
    *(undefined4 *)(pRoleBuffer + 0xcb) = uVar8;
    uVar5 = __divdi3(uVar2,uVar3,2000000000,0);
    *(undefined2 *)(pRoleBuffer + 0xc9) = uVar5;
    *(short *)(pRoleBuffer + 199) = (short)pKVar4[iVar1].m_Level;
    *(DWORD *)(pRoleBuffer + 0xcf) = this->m_dwLeadLevel;
    *(DWORD *)(pRoleBuffer + 0xd3) = this->m_dwLeadExp;
    *(int *)(pRoleBuffer + 0x129) = this->m_nKilledPeopleNum;
    pRoleBuffer[0x6a] = (BYTE)(this->m_cFaction).m_nCurFaction;
    pRoleBuffer[0x69] = (BYTE)(this->m_cFaction).m_nLastAddFaction;
    *(int *)(pRoleBuffer + 0x6f) = (this->m_cFaction).m_nAddTimes;
    *(uint *)(pRoleBuffer + 0x73) = (uint)pKVar4[iVar1].m_btRankId;
    *(int *)(pRoleBuffer + 0x125) = this->m_nWorldStat;
    *(int *)(pRoleBuffer + 0x121) = this->m_nSectStat;
    iVar6 = (this->m_ItemList).m_Room[0].m_nMoney;
    *(int *)(pRoleBuffer + 0xb7) = (this->m_ItemList).m_Room[1].m_nMoney;
    *(int *)(pRoleBuffer + 0xbb) = iVar6;
    *(int *)(pRoleBuffer + 0xbf) = pKVar4[iVar1].m_Series;
    *(int *)(pRoleBuffer + 0xc3) = pKVar4[iVar1].m_Camp;
    pRoleBuffer[0x28] = pKVar4[iVar1].m_nSex != 0;
    *(int *)(pRoleBuffer + 0xef) = pKVar4[iVar1].m_LifeMax;
    *(int *)(pRoleBuffer + 0xf3) = pKVar4[iVar1].m_StaminaMax;
    *(int *)(pRoleBuffer + 0xf7) = pKVar4[iVar1].m_ManaMax;
    *(int *)(pRoleBuffer + 0xfb) = pKVar4[iVar1].m_CurrentLife;
    *(int *)(pRoleBuffer + 0x103) = pKVar4[iVar1].m_CurrentMana;
    *(int *)(pRoleBuffer + 0xff) = pKVar4[iVar1].m_CurrentStamina;
    *(DWORD *)(pRoleBuffer + 0x45) = this->m_dwEnergy;
    *(int *)(pRoleBuffer + 0x7f) = (this->m_sLoginRevivalPos).m_nSubWorldID;
    iVar6 = (this->m_sLoginRevivalPos).m_ReviveID;
    pRoleBuffer[0x87] = '\0';
    pRoleBuffer[0x88] = '\0';
    pRoleBuffer[0x89] = '\0';
    pRoleBuffer[0x8a] = '\0';
    *(int *)(pRoleBuffer + 0x83) = iVar6;
    if (this->m_bExchangeServer == 0) {
      if ((((pKVar4[iVar1].m_SubWorldIndex < 0) || (pKVar4[iVar1].m_RegionIndex < 0)) ||
          (pKVar4[iVar1].m_eDoing == do_death)) || (pKVar4[iVar1].m_eDoing == do_revive)) {
        pRoleBuffer[0x6c] = '\x01';
        pRoleBuffer[0x6b] = '\0';
        if ((pKVar4[iVar1].m_eDoing == do_death) || (pKVar4[iVar1].m_eDoing == do_revive)) {
          *(int *)(pRoleBuffer + 0xfb) = pKVar4[iVar1].m_LifeMax;
          *(int *)(pRoleBuffer + 0x103) = pKVar4[iVar1].m_ManaMax;
          *(int *)(pRoleBuffer + 0xff) = pKVar4[iVar1].m_StaminaMax;
        }
      }
      else {
                    /* Unresolved local var: int nMapId@[???] */
        iVar6 = ::::SubWorld[pKVar4[iVar1].m_SubWorldIndex].m_SubWorldID;
        if (iVar6 - 0x10000U < 0x3e9) {
          pRoleBuffer[0x6c] = '\x01';
        }
        else {
          pRoleBuffer[0x6c] = (BYTE)this->m_bUseReviveIdWhenLogin;
        }
        *(int *)(pRoleBuffer + 0x8b) = iVar6;
        KSubWorld::Map2Mps(::::SubWorld + pKVar4[iVar1].m_SubWorldIndex,pKVar4[iVar1].m_RegionIndex,
                           pKVar4[iVar1].m_MapX,pKVar4[iVar1].m_MapY,pKVar4[iVar1].m_OffX,
                           pKVar4[iVar1].m_OffY,(int *)(pRoleBuffer + 0x8f),
                           (int *)(pRoleBuffer + 0x93));
        pRoleBuffer[0x6b] = (BYTE)pKVar4[iVar1].m_FightMode;
      }
    }
    else {
      pRoleBuffer[0x6c] = '\0';
      *(DWORD *)(pRoleBuffer + 0x8b) = (this->m_sExchangePos).m_dwMapID;
      *(int *)(pRoleBuffer + 0x8f) = (this->m_sExchangePos).m_nX;
      *(int *)(pRoleBuffer + 0x93) = (this->m_sExchangePos).m_nY;
      pRoleBuffer[0x6b] = (BYTE)pKVar4[iVar1].m_FightMode;
    }
    pRoleBuffer[0x6e] = (BYTE)(this->m_cPK).m_nNormalPKFlag;
    iVar6 = KPlayerPK::GetPKValue(&this->m_cPK);
    *(int *)(pRoleBuffer + 0x107) = iVar6;
    pRoleBuffer[0x187] = 0x97;
    pRoleBuffer[0x188] = '\x01';
    pRoleBuffer[0x189] = '\0';
    pRoleBuffer[0x18a] = '\0';
    pRoleBuffer[0x166] = this->m_byRenascenceCount;
    pRoleBuffer[0x167] = (BYTE)this->m_nSkillMaxLevelAddons;
    pRoleBuffer[0x168] =
         (pKVar4[iVar1].m_FireResistMax == 0x4b) - 1U & (byte)pKVar4[iVar1].m_FireResistMax;
    pRoleBuffer[0x169] =
         (pKVar4[iVar1].m_ColdResistMax == 0x4b) - 1U & (byte)pKVar4[iVar1].m_ColdResistMax;
    pRoleBuffer[0x16a] =
         (pKVar4[iVar1].m_PoisonResistMax == 0x4b) - 1U & (byte)pKVar4[iVar1].m_PoisonResistMax;
    pRoleBuffer[0x16b] =
         (pKVar4[iVar1].m_LightResistMax == 0x4b) - 1U & (byte)pKVar4[iVar1].m_LightResistMax;
    iVar1 = pKVar4[iVar1].m_PhysicsResistMax;
    pRoleBuffer[0x14d] = '\0';
    pRoleBuffer[0x16c] = (iVar1 == 0x4b) - 1U & (byte)iVar1;
    if ((this->m_ItemList).m_Room[7].m_nGainFlag != 0) {
      pRoleBuffer[0x14d] = '\x01';
    }
    if ((this->m_ItemList).m_Room[8].m_nGainFlag != 0) {
      pRoleBuffer[0x14d] = pRoleBuffer[0x14d] | 4;
    }
    if ((this->m_ItemList).m_Room[9].m_nGainFlag != 0) {
      pRoleBuffer[0x14d] = pRoleBuffer[0x14d] | 0x10;
    }
    pRoleBuffer[0x14e] = '\0';
    iVar1 = (this->m_ItemList).m_nSetPassword;
    pRoleBuffer[0x151] = '\0';
    pRoleBuffer[0x152] = '\0';
    pRoleBuffer[0x153] = '\0';
    pRoleBuffer[0x154] = '\0';
    if (iVar1 != 0) {
      pRoleBuffer[0x14e] = '\x01';
      if (this->m_bExchangeServer == 0) {
        puts("player offline...auto lock box.");
        pRoleBuffer[0x14e] = pRoleBuffer[0x14e] | 2;
      }
      else if ((this->m_ItemList).m_nLockFlag == 0) {
        puts("player exchanging...not auto lock box, free state.");
      }
      else {
        puts("player exchanging...not auto lock box, but was locked state.");
        pRoleBuffer[0x14e] = pRoleBuffer[0x14e] | 2;
      }
      *(DWORD *)(pRoleBuffer + 0x151) = (this->m_ItemList).m_dwPassword;
    }
    pRoleBuffer[0x159] = (BYTE)(this->m_antiBotMan).m_nRefuseLoginCount;
    *(uint *)(pRoleBuffer + 0x155) = (this->m_antiBotMan).m_uCatchTime;
    pRoleBuffer[0x15b] = (BYTE)this->m_bExchangeServer;
    pRoleBuffer[0x15a] = (BYTE)(this->m_antiBotMan).m_bRefuseLogin;
    *(DWORD *)(pRoleBuffer + 0x161) = this->m_dwRoleCreateTime;
    pRoleBuffer[0x165] = this->m_byRoleDataTransMark;
    iVar6 = 1;
  }
  return iVar6;
}

// ============================================================================
// KPlayer::SavePlayerStateList
// Address : 0x080d81c0  |  Size: 974 bytes
// Symbol  : _ZN7KPlayer19SavePlayerStateListEPh
// ============================================================================
/* DWARF original prototype: int SavePlayerStateList(KPlayer * this, BYTE * pRoleBuffer) */

int __thiscall KPlayer::SavePlayerStateList(KPlayer *this,BYTE *pRoleBuffer)

{
  char cVar1;
  STATE_TIME_TYPE SVar2;
  anon_struct_dwarf_48849e *paVar3;
  KNode *pKVar4;
  KNpc *pKVar5;
  WORD WVar6;
  KNode *pKVar7;
  BOOL BVar8;
  _func_int_varargs **pp_Var9;
  time_t tVar10;
  int iVar11;
  int *piVar12;
  int iVar13;
  int *piVar14;
  anon_struct_dwarf_48849e *local_2c;
  anon_struct_dwarf_48849e *local_28;
  int nStateCount;
  TDBStateData *local_20;
  int local_1c;
  
                    /* Unresolved local var: TRoleData * pRoleData@[???]
                       Unresolved local var: TDBStateData * pState@[???]
                       Unresolved local var: KStateNode * pNode@[???]
                       Unresolved local var: KMagicAttrib * pTemp@[???]
                       Unresolved local var: TDBStateData * pTitleState@[???]
                       Unresolved local var: int nTitleCount@[???]
                       Unresolved local var: TPlayerPartnerData * pPlayerPartnerData@[???] */
  nStateCount = 0;
  iVar11 = this->m_nIndex;
  local_20 = (TDBStateData *)(pRoleBuffer + *(int *)(pRoleBuffer + 399));
  pKVar7 = ::::Npc[iVar11].m_StateSkillList.m_pHead;
  if (pKVar7 != (KNode *)0x0) {
    do {
      cVar1 = *(char *)&pKVar7[1].m_pList;
      if (cVar1 != '\0') {
        if (cVar1 == '\x01') {
                    /* Unresolved local var: TSkillState * pSkillState@[???] */
          local_20->nType = '\x01';
          local_20->nParams[0] = 0;
          local_20->nParams[1] = 0;
          local_20->nParams[2] = 0;
          local_20->nParams[4] = 0;
          pKVar4 = pKVar7[1].m_pPrev;
          local_20->nParams[1] = 1;
          local_20->nParams[3] = (int)pKVar4;
          pp_Var9 = pKVar7[1]._vptr_KNode;
        }
        else {
          if (cVar1 != '\x02') goto LAB_080d821a;
          local_20->nType = '\x01';
          local_20->nParams[0] = 0;
          local_20->nParams[1] = 0;
          local_20->nParams[2] = 0;
          local_20->nParams[4] = 0;
          pp_Var9 = pKVar7[2]._vptr_KNode;
          local_20->nParams[1] = 2;
          local_20->nParams[3] = (int)pp_Var9;
          pp_Var9 = pKVar7[1]._vptr_KNode;
        }
                    /* Unresolved local var: TSkillState * pSkillState@[???] */
        local_20->nParams[0] = (int)pp_Var9;
        local_20->nParams[2] = (int)pKVar7[1].m_pNext;
        *(char *)(local_20->nParams + 4) = (char)pKVar7[0x16].m_pList;
        nStateCount = nStateCount + 1;
        local_20 = local_20 + 1;
      }
LAB_080d821a:
      pKVar7 = pKVar7->m_pNext;
    } while (pKVar7 != (KNode *)0x0);
    iVar11 = this->m_nIndex;
  }
  BVar8 = KNpc::IsFeatureChanged(::::Npc + iVar11);
  if ((BVar8 != 0) && (0 < ::::Npc[this->m_nIndex].m_Feature.m_nAvailableTime)) {
                    /* Unresolved local var: TFeatureInfo * pDBFeatureInfo@[???] */
    local_20->nType = '\x03';
    *(undefined1 *)((int)local_20->nParams + 0x12) = 0;
    local_20->nParams[0] = 0;
    local_20->nParams[1] = 0;
    local_20->nParams[2] = 0;
    local_20->nParams[3] = 0;
    *(undefined2 *)(local_20->nParams + 4) = 0;
    pKVar5 = ::::Npc;
    iVar11 = this->m_nIndex;
    *(char *)local_20->nParams = (char)::::Npc[iVar11].m_Feature.m_eFeaturePriority;
    *(char *)((int)local_20->nParams + 1) = (char)pKVar5[iVar11].m_Feature.m_eFeatureState;
    *(char *)((int)local_20->nParams + 2) = (char)pKVar5[iVar11].m_Feature.m_eAvailableTimeType;
    SVar2 = pKVar5[iVar11].m_Feature.m_eAvailableTimeType;
    if (-1 < (int)SVar2) {
      if ((int)SVar2 < 2) {
        *(int *)((int)local_20->nParams + 3) = pKVar5[iVar11].m_Feature.m_nAvailableTime;
      }
      else if (SVar2 == state_time_truetime) {
        tVar10 = time((time_t *)0x0);
        *(time_t *)((int)local_20->nParams + 3) =
             tVar10 + pKVar5[iVar11].m_Feature.m_nAvailableTime / 0x12;
      }
    }
    nStateCount = nStateCount + 1;
    *(int *)((int)local_20->nParams + 7) = pKVar5[iVar11].m_Feature.m_nNpcSettingIdx;
    *(short *)((int)local_20->nParams + 0xb) = (short)pKVar5[iVar11].m_Feature.m_nHelmType;
    *(short *)((int)local_20->nParams + 0xd) = (short)pKVar5[iVar11].m_Feature.m_nArmorType;
    *(short *)((int)local_20->nParams + 0xf) = (short)pKVar5[iVar11].m_Feature.m_nWeaponType;
    *(short *)((int)local_20->nParams + 0x11) = (short)pKVar5[iVar11].m_Feature.m_nHorseType;
    local_20 = local_20 + 1;
  }
  if (0 < (int)(this->m_cEvent).m_arEventContainer.
               super__Vector_base<KPlayerEvent::_EventData,std::allocator<KPlayerEvent::_EventData>_>
               ._M_impl._M_finish -
          (int)(this->m_cEvent).m_arEventContainer.
               super__Vector_base<KPlayerEvent::_EventData,std::allocator<KPlayerEvent::_EventData>_>
               ._M_impl._M_start >> 2) {
    iVar13 = 0;
    local_20->nType = '\x04';
    piVar12 = local_20->nParams;
    piVar14 = piVar12;
                    /* Unresolved local var: TPlayerEventInfo * pEventInfo@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int nTempPos@[???] */
    for (iVar11 = 8; iVar11 != 0; iVar11 = iVar11 + -1) {
      *piVar14 = 0;
      piVar14 = piVar14 + 1;
    }
    local_1c = 0;
    *(undefined2 *)local_20->nParams = 0;
    local_28 = (this->m_cEvent).m_arEventContainer.
               super__Vector_base<KPlayerEvent::_EventData,std::allocator<KPlayerEvent::_EventData>_>
               ._M_impl._M_finish;
    local_2c = (this->m_cEvent).m_arEventContainer.
               super__Vector_base<KPlayerEvent::_EventData,std::allocator<KPlayerEvent::_EventData>_>
               ._M_impl._M_start;
    for (; iVar13 < (int)local_28 - (int)local_2c >> 2; iVar13 = iVar13 + 1) {
      if ((iVar13 < 1) || (iVar13 % 7 != 0)) {
        iVar11 = local_1c + 1;
      }
      else {
        nStateCount = nStateCount + 1;
        local_20[1].nType = '\x04';
        piVar12 = local_20[1].nParams;
        piVar14 = piVar12;
        for (iVar11 = 8; iVar11 != 0; iVar11 = iVar11 + -1) {
          *piVar14 = 0;
          piVar14 = piVar14 + 1;
        }
        iVar11 = 1;
        local_1c = 0;
        *(undefined2 *)local_20[1].nParams = 0;
        local_28 = (this->m_cEvent).m_arEventContainer.
                   super__Vector_base<KPlayerEvent::_EventData,std::allocator<KPlayerEvent::_EventData>_>
                   ._M_impl._M_finish;
        local_2c = (this->m_cEvent).m_arEventContainer.
                   super__Vector_base<KPlayerEvent::_EventData,std::allocator<KPlayerEvent::_EventData>_>
                   ._M_impl._M_start;
        local_20 = local_20 + 1;
      }
      if (iVar13 < (int)local_28 - (int)local_2c >> 2) {
        paVar3 = (this->m_cEvent).m_arEventContainer.
                 super__Vector_base<KPlayerEvent::_EventData,std::allocator<KPlayerEvent::_EventData>_>
                 ._M_impl._M_start;
        *(WORD *)((int)piVar12 + local_1c * 4 + 6) = paVar3[iVar13].wID;
        WVar6 = paVar3[iVar13].wData;
      }
      else {
        WVar6 = 0;
        *(undefined2 *)((int)piVar12 + local_1c * 4 + 6) = 0xffff;
      }
      *(WORD *)(piVar12 + local_1c + 1) = WVar6;
      *(short *)piVar12 = (short)*piVar12 + 1;
      local_1c = iVar11;
    }
    nStateCount._0_2_ = (short)nStateCount + 1;
    local_20 = local_20 + 1;
  }
  BVar8 = KPlayerTitle::SaveTitles(&this->m_PlayerTitle,local_20);
  local_20 = local_20 + BVar8;
  local_20->nType = '\a';
  KPlayerPartnerCtrl::Save(&this->m_cPartnerCtrl,(TPlayerPartnerData *)local_20->nParams);
  iVar11 = *(int *)((int)local_20->nParams + 1);
  *(short *)(pRoleBuffer + 0x17d) = (short)nStateCount + 1 + (short)BVar8;
  *(int *)(pRoleBuffer + 0x193) = (int)local_20->nParams + (iVar11 - (int)pRoleBuffer);
  return 1;
}

// ============================================================================
// KPlayer::Load
// Address : 0x080d8a90  |  Size: 2823 bytes
// Symbol  : _ZN7KPlayer4LoadEP13TRoleBaseInfoi
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int Load(KPlayer * this, TRoleBaseInfo * pBaseInfo, BOOL bLogin) */

int __thiscall KPlayer::Load(KPlayer *this,TRoleBaseInfo *pBaseInfo,BOOL bLogin)

{
  bool bVar1;
  byte bVar2;
  short sVar3;
  int iVar4;
  int iVar5;
  _Rb_tree_node<std::pair<const_int,_KGoods>_> *__x;
  longlong lVar6;
  KNpc *pKVar7;
  BOOL BVar8;
  int iVar9;
  int iVar10;
  KNpc *this_00;
  DWORD DVar11;
  _Rb_tree_node_base *p_Var12;
  time_t tVar13;
  uint uVar14;
  BuySellInfo *pBVar15;
  int iVar16;
  char *pcVar17;
  uint uVar18;
  char *pcVar19;
  INT64 IVar20;
  char *local_34;
  int nLevel;
  int local_24;
  POINT local_1c;
  int local_14;
  
                    /* Unresolved local var: int nSex@[???]
                       Unresolved local var: POINT Pos@[???]
                       Unresolved local var: BOOL bReviveError@[???]
                       Unresolved local var: PLAYER_REVIVAL_POS tempPos@[???]
                       Unresolved local var: KNpc * pNpc@[???]
                       Unresolved local var: int nCashMoney@[???]
                       Unresolved local var: int nSaveMoney@[???]
                       Unresolved local var: BYTE byExtBox@[???]
                       Unresolved local var: int nExpPercent@[???] */
  SyncIsCheckNpcBarrier(this);
  uVar14 = (uint)pBaseInfo->ifightlevel;
  this->m_byRenascenceCount = pBaseInfo->byRenascenceCount;
  bVar1 = pBaseInfo->bSex;
  this->m_nSkillMaxLevelAddons = (uint)pBaseInfo->bySkillMaxLevelAddons;
  if (bVar1 == false) {
    uVar18 = uVar14 | 0xffff0000;
  }
  else {
    uVar18 = uVar14 | 0xfffe0000;
  }
  DVar11 = pBaseInfo->irevivalid;
  (this->m_sLoginRevivalPos).m_nSubWorldID = DVar11;
  iVar10 = pBaseInfo->irevivalx;
  (this->m_sLoginRevivalPos).m_ReviveID = iVar10;
  BVar8 = KSubWorldSet::GetRevivalPosFromId(&::::g_SubWorldSet,DVar11,iVar10,&local_1c);
  if (BVar8 != 0) {
    (this->m_sLoginRevivalPos).m_nMpsX = local_1c.x;
    (this->m_sLoginRevivalPos).m_nMpsY = local_1c.y;
  }
  if (pBaseInfo->cUseRevive == '\0') {
    iVar10 = pBaseInfo->ientergamex;
    iVar16 = pBaseInfo->ientergamey;
    DVar11 = pBaseInfo->ientergameid;
  }
  else if (BVar8 == 0) {
    iVar16 = 0x18f40;
    iVar10 = 0xc720;
    DVar11 = 0x39;
  }
  else {
    iVar10 = (this->m_sLoginRevivalPos).m_nMpsX;
    DVar11 = (this->m_sLoginRevivalPos).m_nSubWorldID;
    iVar16 = (this->m_sLoginRevivalPos).m_nMpsY;
  }
  iVar9 = KSubWorldSet::SearchWorld(&::::g_SubWorldSet,DVar11);
  iVar10 = KNpcSet::Add(&::::NpcSet,pBaseInfo->ifiveprop,uVar18,iVar9,iVar10,iVar16,kind_player);
  this->m_nIndex = iVar10;
  if (iVar10 < 1) {
    g_DebugLog(::::L_PLAYERDBFUN_0);
    if (pBaseInfo->cUseRevive != '\0') {
      return -1;
    }
                    /* Unresolved local var: int nNowSubWorld@[???] */
    iVar10 = KSubWorldSet::SearchWorld(&::::g_SubWorldSet,0x39);
    if (iVar10 < 0) {
      this->m_nIndex = 0;
      return -1;
    }
    iVar10 = KNpcSet::Add(&::::NpcSet,pBaseInfo->ifiveprop,uVar18,iVar10,0xc720,0x18f40,kind_player)
    ;
    this->m_nIndex = iVar10;
    if (iVar10 < 1) {
      return -1;
    }
  }
  this_00 = ::::Npc + this->m_nIndex;
  uVar18 = 0x4b;
  if (pBaseInfo->byMaxFireResist != 0) {
    uVar18 = (uint)pBaseInfo->byMaxFireResist;
  }
  this_00->m_FireResistMax = uVar18;
  uVar18 = 0x4b;
  if (pBaseInfo->byMaxColdResist != 0) {
    uVar18 = (uint)pBaseInfo->byMaxColdResist;
  }
  this_00->m_ColdResistMax = uVar18;
  uVar18 = 0x4b;
  if (pBaseInfo->byMaxPoisResist != 0) {
    uVar18 = (uint)pBaseInfo->byMaxPoisResist;
  }
  this_00->m_PoisonResistMax = uVar18;
  uVar18 = 0x4b;
  if (pBaseInfo->byMaxLighResist != 0) {
    uVar18 = (uint)pBaseInfo->byMaxLighResist;
  }
  this_00->m_LightResistMax = uVar18;
  uVar18 = 0x4b;
  if (pBaseInfo->byMaxPhysResist != 0) {
    uVar18 = (uint)pBaseInfo->byMaxPhysResist;
  }
  this_00->m_PhysicsResistMax = uVar18;
  this_00->m_CurrentPhysicsResistMax = uVar18;
  this_00->m_Kind = 1;
  this_00->m_CurrentFireResistMax = this_00->m_FireResistMax;
  this_00->m_CurrentColdResistMax = this_00->m_ColdResistMax;
  this_00->m_CurrentPoisonResistMax = this_00->m_PoisonResistMax;
  this_00->m_CurrentLightResistMax = this_00->m_LightResistMax;
  (this->m_sDeathRevivalPos).m_nSubWorldID = (this->m_sLoginRevivalPos).m_nSubWorldID;
  (this->m_sDeathRevivalPos).m_ReviveID = (this->m_sLoginRevivalPos).m_ReviveID;
  (this->m_sDeathRevivalPos).m_nMpsX = (this->m_sLoginRevivalPos).m_nMpsX;
  (this->m_sDeathRevivalPos).m_nMpsY = (this->m_sLoginRevivalPos).m_nMpsY;
  KNpc::SetPlayerIdx(this_00,this->m_nPlayerIndex);
  this_00->m_Level = uVar14;
  g_StrCpyLen(this_00->Name,pBaseInfo->szName,0x20);
  DVar11 = g_FileName2Id(this_00->Name);
  this_00->m_dwPermitDialogInfo = 0;
  this_00->m_dwNameID = DVar11;
  this->m_dwPlayGameTime = pBaseInfo->ifinishgame;
  this->m_nSaveFlag = pBaseInfo->nBitFlag;
  this->m_nAttributePoint = pBaseInfo->ileftprop;
  this->m_nSkillPoint = pBaseInfo->ileftfight;
  iVar10 = pBaseInfo->ipower;
  this->m_nStrength = iVar10;
  iVar16 = pBaseInfo->iagility;
  this->m_nDexterity = iVar16;
  iVar9 = pBaseInfo->iouter;
  this->m_nVitality = iVar9;
  iVar4 = pBaseInfo->iinside;
  this->m_nEngergy = iVar4;
  iVar5 = pBaseInfo->iluck;
  this->m_nCurVitality = iVar9;
  this->m_nLucky = iVar5;
  this->m_nCurEngergy = iVar4;
  this->m_nCurLucky = iVar5;
  this->m_nCurStrength = iVar10;
  this->m_nCurDexterity = iVar16;
  SetFirstDamage(this);
  SetBaseAttackRating(this);
  SetBaseDefence(this);
  this->m_nKilledPeopleNum = pBaseInfo->nKillPeopleNumber;
  sVar3 = pBaseInfo->fightexpHigh;
  uVar14 = pBaseInfo->fightexp;
  lVar6 = (ulonglong)(uint)(int)sVar3 * 2000000000;
  uVar18 = (uint)lVar6;
  *(uint *)&this->m_nExp = uVar18 + uVar14;
  *(uint *)((int)&this->m_nExp + 4) =
       (int)((ulonglong)lVar6 >> 0x20) + ((int)sVar3 >> 0x1f) * 2000000000 + ((int)uVar14 >> 0x1f) +
       (uint)CARRY4(uVar18,uVar14);
  IVar20 = KLevelAdd::GetLevelExp(&::::PlayerSet.m_cLevelAdd,this,this_00->m_Level);
  DVar11 = pBaseInfo->ileadlevel;
  this->m_nNextLevelExp = IVar20;
  this->m_dwLeadLevel = DVar11;
  this->m_dwLeadExp = pBaseInfo->ileadexp;
  (this->m_cFaction).m_nCurFaction = (int)(char)pBaseInfo->nSect;
  (this->m_cFaction).m_nLastAddFaction = (int)(char)pBaseInfo->nLastSect;
  (this->m_cFaction).m_nAddTimes = pBaseInfo->ijoincount;
  this_00->m_btRankId = (BYTE)pBaseInfo->isectrole;
  this->m_nWorldStat = pBaseInfo->nWorldStat;
  this->m_nSectStat = pBaseInfo->nSectStat;
  if (bLogin == 0) {
    this->m_dwLoginTime = pBaseInfo->dwLastLoginTime;
  }
  else {
                    /* Unresolved local var: DWORD dwCurTime@[???] */
    DVar11 = 0;
    if (::::g_ServerTime.m_dwServerStartTime != 0) {
      tVar13 = time((time_t *)0x0);
      DVar11 = tVar13 + ::::g_ServerTime.m_nTimeDelta;
    }
    this->m_dwLoginTime = DVar11;
  }
  this->m_dwLastExchangeTime = pBaseInfo->dwLastExchangeTime;
  this->m_dwLastLogoutTime = pBaseInfo->dwLastLogoutTime;
  this->m_dwLastOfflineTime = pBaseInfo->dwLastOfflineTime;
  DVar11 = pBaseInfo->dwEnergy;
  this->m_dwEnergy = DVar11;
  SyncBalance(this,CURRENCYTYPE_ENERGY,DVar11);
  KItemList::Init(&this->m_ItemList,this->m_nPlayerIndex);
  uVar14 = (uint)pBaseInfo->byExtBox;
  (this->m_ItemList).m_Room[7].m_nGainFlag = uVar14 & 1;
  (this->m_ItemList).m_Room[8].m_nGainFlag = uVar14 & 4;
  (this->m_ItemList).m_Room[9].m_nGainFlag = uVar14 & 0x10;
  bVar2 = pBaseInfo->byBoxPasswordParam;
  (this->m_ItemList).m_nSetPassword = bVar2 & 1;
  if ((bVar2 & 1) != 0) {
    (this->m_ItemList).m_nLockFlag = pBaseInfo->byBoxPasswordParam >> 1 & 1;
    (this->m_ItemList).m_dwPassword = pBaseInfo->dwBoxPassword;
  }
  KItemList::SetMoney(&this->m_ItemList,pBaseInfo->imoney,pBaseInfo->isavemoney,0);
  this_00->m_HeadImage = (int)pBaseInfo->iheadimage;
  this_00->m_Series = pBaseInfo->ifiveprop;
  this_00->m_Camp = pBaseInfo->iteam;
  this_00->m_nSex = (uint)pBaseInfo->bSex;
  this_00->m_LifeMax = pBaseInfo->imaxlife;
  iVar10 = KLevelAdd::GetStaminaCurLevelBase
                     (&::::PlayerSet.m_cLevelAdd,this_00->m_Series,this_00->m_nSex,this_00->m_Level)
  ;
  this_00->m_StaminaMax = iVar10;
  iVar10 = pBaseInfo->imaxinner;
  this_00->m_LifeReplenish = 0;
  this_00->m_ManaReplenish = 0;
  this_00->m_ManaMax = iVar10;
  this_00->m_StaminaGain = ::::NpcSet.m_nStaminaNormalAdd;
  this_00->m_StaminaGain = ::::NpcSet.m_nStaminaNormalAdd;
  SetBaseResistData(this);
  SetBaseSpeedAndRadius(this);
  KNpc::ClearSomeMagicAttrib(this_00);
  KNpc::RestoreNpcBaseInfo(this_00);
  (this->m_cPK).m_bForbidClientChangePKFlag = 0;
  this_00->m_CurrentLife = pBaseInfo->icurlife;
  this_00->m_CurrentMana = pBaseInfo->icurinner;
  this_00->m_CurrentStamina = pBaseInfo->icurstamina;
  local_14 = 0;
  GetExpPercent(this,&local_14);
  if (::::NpcSet.m_nNotFightExpPercent < local_14) {
    KPlayerPK::SetNormalPKState(&this->m_cPK,(uint)pBaseInfo->cPkStatus,1);
  }
  else {
    KPlayerPK::SetNormalPKState(&this->m_cPK,emNORMALPKSTAT_EXERCISE,1);
  }
  KPlayerPK::SetPKValue(&this->m_cPK,pBaseInfo->ipkvalue);
  (this->m_BuyInfo).m_nBuyIdx = -1;
  __x = (_Rb_tree_node<std::pair<const_int,_KGoods>_> *)
        (this->m_BuyInfo).m_MapDynamicSelItemInfo._M_t._M_impl._M_header._M_parent;
  pBVar15 = &this->m_BuyInfo;
  (this->m_BuyInfo).m_SubWorldID = 0xffffffff;
  (this->m_BuyInfo).m_nMpsX = 0;
  (this->m_BuyInfo).m_nMpsY = 0;
  (this->m_BuyInfo).m_nScale = 100;
  (this->m_BuyInfo).m_nCurGoodIdx = 0;
  (this->m_BuyInfo).m_nRestGoodCount = 0;
  (this->m_BuyInfo).m_nPrice = 0;
  (this->m_BuyInfo).m_nPlace = 0;
  (this->m_BuyInfo).m_nX = 0;
  (this->m_BuyInfo).m_nY = 0;
  (this->m_BuyInfo).m_dwCallBackScriptID = 0;
  (this->m_BuyInfo).m_bDynamicShop = 0;
  std::
  _Rb_tree<int,std::pair<const_int,_KGoods>,std::_Select1st<std::pair<const_int,_KGoods>_>,std::less<int>,std::allocator<std::pair<const_int,_KGoods>_>_>
  ::_M_erase(&(this->m_BuyInfo).m_MapDynamicSelItemInfo._M_t,__x);
  (this->m_BuyInfo).m_MapDynamicSelItemInfo._M_t._M_impl._M_header._M_parent =
       (_Rb_tree_node_base *)0x0;
  (this->m_BuyInfo).m_MapDynamicSelItemInfo._M_t._M_impl._M_node_count = 0;
  p_Var12 = &(this->m_BuyInfo).m_MapDynamicSelItemInfo._M_t._M_impl._M_header;
  (this->m_BuyInfo).m_MapDynamicSelItemInfo._M_t._M_impl._M_header._M_left = p_Var12;
  local_34 = (this->m_BuyInfo).m_sPlayerStoresInfo[0].m_szShopName;
  (this->m_BuyInfo).m_MapDynamicSelItemInfo._M_t._M_impl._M_header._M_right = p_Var12;
  local_24 = 0;
  pcVar17 = (this->m_BuyInfo).m_sPlayerStoresInfo[0].m_szCallBackFunc;
  do {
                    /* Unresolved local var: int i@[???] */
    pBVar15->m_sPlayerStoresInfo[0].m_nBuyIdx = -1;
    pBVar15->m_sPlayerStoresInfo[0].m_ctCurrencyType = CURRENCYTYPE_NONE;
    pBVar15->m_sPlayerStoresInfo[0].m_nScale = 100;
    pBVar15->m_sPlayerStoresInfo[0].m_dwCallBackScriptID = 0;
    pBVar15->m_sPlayerStoresInfo[0].m_bDynamicShop = 0;
    pBVar15 = (BuySellInfo *)(pBVar15->m_szCallBackFunc + 0x5c);
    memset(pcVar17,0,100);
    pcVar19 = local_34;
    for (iVar10 = 8; iVar10 != 0; iVar10 = iVar10 + -1) {
      pcVar19[0] = '\0';
      pcVar19[1] = '\0';
      pcVar19[2] = '\0';
      pcVar19[3] = '\0';
      pcVar19 = pcVar19 + 4;
    }
    local_24 = local_24 + 1;
    local_34 = local_34 + 0x98;
    pcVar17 = pcVar17 + 0x98;
  } while (local_24 != 0xc);
  (this->m_SaveAction).m_nActionTime[0] = 0;
  (this->m_SaveAction).m_nActionTime[1] = 0;
  (this->m_SaveAction).m_nActionTime[2] = 0;
  KPlayerMenuState::Release(&this->m_cMenuState);
  KPlayerChat::Release(&this->m_cChat);
  KPlayerTeam::Release(&this->m_cTeam);
  KPlayerTeam::SetCanTeamFlag(&this->m_cTeam,this->m_nPlayerIndex,1,1);
  this->m_nPeapleIdx = 0;
  this->m_nObjectIdx = 0;
  memset(this->m_szTaskAnswerFun,0,0x1900);
  pcVar17 = this->m_szRelayCallbackFun;
  for (iVar10 = 0x10; pKVar7 = ::::Npc, iVar10 != 0; iVar10 = iVar10 + -1) {
    pcVar17[0] = '\0';
    pcVar17[1] = '\0';
    pcVar17[2] = '\0';
    pcVar17[3] = '\0';
    pcVar17 = pcVar17 + 4;
  }
  this->m_nAvailableAnswerNum = 0;
  iVar10 = this->m_nIndex;
  this->m_nViewEquipTime = 0;
  this_00->m_Experience = 0;
  pKVar7[iVar10].m_ActionScriptID = 0;
  pKVar7[iVar10].m_TrapScriptID = 0;
  iVar10 = KItemChangeRes::GetHelmRes(&::::g_ItemChangeRes,0,0);
  (this_00->m_Feature).m_nHelmType = iVar10;
  iVar10 = KItemChangeRes::GetArmorRes(&::::g_ItemChangeRes,0,0);
  (this_00->m_Feature).m_nArmorType = iVar10;
  iVar10 = KItemChangeRes::GetWeaponRes(&::::g_ItemChangeRes,0,0,0);
  (this_00->m_Feature).m_nWeaponType = iVar10;
  iVar10 = KItemChangeRes::GetHorseRes(&::::g_ItemChangeRes,0,0);
  (this_00->m_Feature).m_nHorseType = iVar10;
  KNpc::SetRideHorse(this_00,0);
  KNpc::SetFightMode(this_00,0);
  if (pBaseInfo->cUseRevive == '\0') {
    this_00->m_OldFightMode = (uint)pBaseInfo->cFightMode;
  }
  else {
    this_00->m_OldFightMode = 0;
  }
  (this->m_antiBotMan).m_nRefuseLoginCount = (uint)pBaseInfo->byRefuseLoginCount;
  (this->m_antiBotMan).m_uCatchTime = pBaseInfo->uCatchTimeForAntiBot;
  if (pBaseInfo->byIsExchangeServer != '\0') {
    (this->m_antiBotMan).m_bRefuseLogin = (uint)pBaseInfo->byHaveRefuseLogin;
  }
  this->m_dwRoleCreateTime = pBaseInfo->dwCreateTime;
  this->m_byRoleDataTransMark = pBaseInfo->byDataTransMark;
  (this->m_cTong).m_dwTongNameID = pBaseInfo->dwTongID;
  return 1;
}

// ============================================================================
// KPlayer::LoadPlayerBaseInfo
// Address : 0x080d95a0  |  Size: 96 bytes
// Symbol  : _ZN7KPlayer18LoadPlayerBaseInfoEPhRS0_Rji
// ============================================================================
/* DWARF original prototype: int LoadPlayerBaseInfo(KPlayer * this, BYTE * pRoleBuffer, BYTE * *
   pCurData, uint * nParam, BOOL bLogin) */

int __thiscall
KPlayer::LoadPlayerBaseInfo
          (KPlayer *this,BYTE *pRoleBuffer,BYTE **pCurData,uint *nParam,BOOL bLogin)

{
  int iVar1;
  
                    /* Unresolved local var: TRoleData * pRoleData@[???]
                       Unresolved local var: int nResult@[???] */
  iVar1 = -1;
  if ((pRoleBuffer != (BYTE *)0x0) && (*nParam == 0)) {
    iVar1 = Load(this,(TRoleBaseInfo *)(pRoleBuffer + 4),bLogin);
    if (iVar1 == 1) {
      *nParam = 1;
      *pCurData = pRoleBuffer + 0x197;
    }
  }
  return iVar1;
}

// ============================================================================
// KPlayer::LoadDBPlayerInfo
// Address : 0x080d9600  |  Size: 940 bytes
// Symbol  : _ZN7KPlayer16LoadDBPlayerInfoEPhRiRj
// ============================================================================
/* DWARF original prototype: BOOL LoadDBPlayerInfo(KPlayer * this, BYTE * pPlayerInfo, int * nStep,
   uint * nParam) */

BOOL __thiscall KPlayer::LoadDBPlayerInfo(KPlayer *this,BYTE *pPlayerInfo,int *nStep,uint *nParam)

{
  KPlayerTask *this_00;
  int iVar1;
  _func_int_varargs **pp_Var2;
  DWORD DVar3;
  KNode *pKVar4;
  RecordLogType RVar5;
  BOOL BVar6;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nRetValue@[???] */
  switch(*nStep) {
  case 0:
    this->m_pCurStatusOffset = pPlayerInfo;
    iVar1 = LoadPlayerBaseInfo(this,pPlayerInfo,&this->m_pCurStatusOffset,nParam,
                               (uint)(this->m_bExchangeServerComing == 0));
    if (iVar1 == 1) goto LAB_080d96fd;
    goto LAB_080d9681;
  case 1:
    iVar1 = LoadPlayerFightSkillList(this,pPlayerInfo,&this->m_pCurStatusOffset,nParam);
    if (iVar1 == 1) goto LAB_080d96fd;
LAB_080d9742:
    if (iVar1 == -1) goto LAB_080d97a4;
    BVar6 = 1;
    break;
  case 2:
    iVar1 = LoadPlayerLifeSkilllList(this,pPlayerInfo,&this->m_pCurStatusOffset,nParam);
    goto joined_r0x080d96fb;
  case 3:
    iVar1 = LoadPlayerTaskList(this,pPlayerInfo,&this->m_pCurStatusOffset,nParam);
    if (iVar1 != 1) goto LAB_080d9742;
    this_00 = &this->m_cTask;
    local_14 = 0xc9;
    do {
                    /* Unresolved local var: int nWayPoint@[???] */
      pp_Var2 = (_func_int_varargs **)KPlayerTask::GetSaveVal(this_00,local_14);
      if (pp_Var2 != (_func_int_varargs **)0x0) {
        pKVar4 = operator_new(0x18);
        pKVar4[1]._vptr_KNode = pp_Var2;
        pKVar4->m_pNext = (KNode *)0x0;
        pKVar4->m_pPrev = (KNode *)0x0;
        pKVar4->m_pList = (KList *)0x0;
        pKVar4->_vptr_KNode = (_func_int_varargs **)&PTR__KIndexNode_0824b930;
        pKVar4[1].m_pNext = (KNode *)0x0;
        KList::Insert(&this->m_PlayerWayPointList,(this->m_PlayerWayPointList).m_pTail,(KNode *)0x0,
                      pKVar4);
      }
                    /* Unresolved local var: KIndexNode * pNewNode@[???] */
      local_14 = local_14 + 1;
    } while (local_14 != 0xcc);
    local_18 = 0xd2;
    do {
      DVar3 = KPlayerTask::GetSaveVal(this_00,local_18);
      if (DVar3 != 0) {
        if ((short)(DVar3 >> 0x10) != 0) {
                    /* Unresolved local var: KIndexNode * pNewNode@[???] */
          pKVar4 = operator_new(0x18);
          pKVar4[1]._vptr_KNode = (_func_int_varargs **)(DVar3 >> 0x10);
          pKVar4->m_pNext = (KNode *)0x0;
          pKVar4->m_pPrev = (KNode *)0x0;
          pKVar4->m_pList = (KList *)0x0;
          pKVar4->_vptr_KNode = (_func_int_varargs **)&PTR__KIndexNode_0824b930;
          pKVar4[1].m_pNext = (KNode *)0x0;
          KList::Insert(&this->m_PlayerStationList,(this->m_PlayerStationList).m_pTail,(KNode *)0x0,
                        pKVar4);
        }
                    /* Unresolved local var: DWORD Stations@[???]
                       Unresolved local var: int nStation1@[???]
                       Unresolved local var: int nStation2@[???] */
        if ((short)DVar3 != 0) {
          pKVar4 = operator_new(0x18);
          pKVar4[1]._vptr_KNode = (_func_int_varargs **)(DVar3 & 0xffff);
          pKVar4->m_pNext = (KNode *)0x0;
          pKVar4->m_pPrev = (KNode *)0x0;
          pKVar4->m_pList = (KList *)0x0;
          pKVar4->_vptr_KNode = (_func_int_varargs **)&PTR__KIndexNode_0824b930;
          pKVar4[1].m_pNext = (KNode *)0x0;
          KList::Insert(&this->m_PlayerStationList,(this->m_PlayerStationList).m_pTail,(KNode *)0x0,
                        pKVar4);
        }
      }
                    /* Unresolved local var: KIndexNode * pNewNode@[???] */
      local_18 = local_18 + 1;
    } while (local_18 != 0xdc);
    KTimerTaskFun::LoadTask(&this->m_TimerTask,this);
    KPlayerLimitTime::OnLoad(&this->m_PlayerLimitTime);
    KTaskTimerList::Load(&this->m_listTaskTimer,this,::::g_SubWorldSet.m_nLoopRate);
    RVar5 = KPlayerTask::GetSaveVal(this_00,0x25a);
    this->m_eRecordLogType = RVar5;
    goto LAB_080d96fd;
  case 4:
    iVar1 = LoadPlayerItemList(this,pPlayerInfo,&this->m_pCurStatusOffset,nParam);
joined_r0x080d96fb:
    if (iVar1 == 1) {
LAB_080d96fd:
                    /* Unresolved local var: int i@[???] */
      BVar6 = SendSyncData(this,nStep,nParam);
      *nStep = *nStep + 1;
      *nParam = 0;
    }
    else {
LAB_080d9681:
      if (iVar1 == -1) {
LAB_080d97a4:
        *nStep = *nStep + 1;
        *nParam = 0;
        return 0;
      }
      BVar6 = SendSyncData(this,nStep,nParam);
    }
    break;
  case 5:
    BVar6 = 0;
    iVar1 = LoadPlayerStateList(this,pPlayerInfo,&this->m_pCurStatusOffset,nParam);
    if (iVar1 == 1) {
      *nStep = *nStep + 1;
      BVar6 = 1;
      *nParam = 0;
    }
    break;
  default:
    *nStep = 6;
    BVar6 = 0;
    goto LAB_080d962e;
  }
  if (*nStep == 6) {
LAB_080d962e:
    OnDbLoaded(this);
  }
  return BVar6;
}
