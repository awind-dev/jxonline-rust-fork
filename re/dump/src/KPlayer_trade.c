/*
 * KPlayer (Trade)
 * Giao dich giua nguoi choi (12 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_3addb2566dc06b84ac64e9d1bf49c4b1bf587b6f6c2fa18c37c08a6de89d68b4)
 * Functions: 12/12 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080bfc50  ( 243 bytes)  KPlayer::SyncTradeState  [ok]
// 0x080c02b0  (  92 bytes)  KPlayer::CheckGlobalTrade  [ok]
// 0x080c03a0  ( 139 bytes)  KPlayer::CheckTrade  [ok]
// 0x080c1fb0  (  72 bytes)  KPlayer::CheckTradeFromTireSystem  [ok]
// 0x080c26e0  (  84 bytes)  KPlayer::TradeApplyClose  [ok]
// 0x080c2740  ( 297 bytes)  KPlayer::CancelTrade  [ok]
// 0x080c2870  (  87 bytes)  KPlayer::CancelTrade  [ok]
// 0x080c28d0  ( 125 bytes)  KPlayer::TradeMoveMoney  [ok]
// 0x080c2950  ( 285 bytes)  KPlayer::TradeApplyOpen  [ok]
// 0x080c4330  ( 275 bytes)  KPlayer::TradeApplyStart  [ok]
// 0x080cbbb0  (1090 bytes)  KPlayer::c2sTradeReplyStart  [ok]
// 0x080cdcc0  (9269 bytes)  KPlayer::TradeDecision  [ok]

// ============================================================================
// KPlayer::SyncTradeState
// Address : 0x080bfc50  |  Size: 243 bytes
// Symbol  : _ZN7KPlayer14SyncTradeStateEv
// ============================================================================
/* DWARF original prototype: void SyncTradeState(KPlayer * this) */

void __thiscall KPlayer::SyncTradeState(KPlayer *this)

{
  int iVar1;
  BOOL BVar2;
  undefined1 local_16;
  undefined1 local_15;
  undefined1 local_14;
  undefined1 local_13;
  undefined1 local_12;
  undefined1 local_11;
  int local_10;
  
                    /* Unresolved local var: TRADE_MONEY_SYNC sMoney@[???]
                       Unresolved local var: TRADE_STATE_SYNC sSync@[???] */
  BVar2 = CheckTrading(this);
  if (BVar2 != 0) {
    local_11 = 0x77;
    local_10 = (this->m_ItemList).m_Room[2].m_nMoney;
    SendData(::::Player + (this->m_cTrade).m_nTradeDest,&local_11,5);
    local_16 = 0x81;
    local_15 = (undefined1)(this->m_cTrade).m_nTradeLock;
    iVar1 = (this->m_cTrade).m_nTradeDest;
    local_14 = (undefined1)::::Player[iVar1].m_cTrade.m_nTradeLock;
    local_13 = (undefined1)(this->m_cTrade).m_nTradeState;
    local_12 = (undefined1)::::Player[iVar1].m_cTrade.m_nTradeState;
    SendData(this,&local_16,5);
    iVar1 = (this->m_cTrade).m_nTradeDest;
    local_15 = (undefined1)::::Player[iVar1].m_cTrade.m_nTradeLock;
    local_14 = (undefined1)(this->m_cTrade).m_nTradeLock;
    local_13 = (undefined1)::::Player[iVar1].m_cTrade.m_nTradeState;
    local_12 = (undefined1)(this->m_cTrade).m_nTradeState;
    SendData(::::Player + iVar1,&local_16,5);
  }
  return;
}

// ============================================================================
// KPlayer::CheckGlobalTrade
// Address : 0x080c02b0  |  Size: 92 bytes
// Symbol  : _ZN7KPlayer16CheckGlobalTradeEv
// ============================================================================
/* DWARF original prototype: BOOL CheckGlobalTrade(KPlayer * this) */

BOOL __thiscall KPlayer::CheckGlobalTrade(KPlayer *this)

{
  char *lpszSentence;
  BOOL BVar1;
  size_t nSentenceLength;
  
  lpszSentence = ::::G_FUNCTION_FOBIDDEN;
  BVar1 = 1;
  if (::::g_GlobalSetting.m_bGlobalTrade == 0) {
    BVar1 = 0;
    if (::::G_FUNCTION_FOBIDDEN != (char *)0x0) {
      nSentenceLength = strlen(::::G_FUNCTION_FOBIDDEN);
      KPlayerChat::SendSystemInfo
                (1,this->m_nPlayerIndex,::::K_MESSAGE_SYSTEM_ANNOUCE_HEAD,lpszSentence,
                 nSentenceLength);
      BVar1 = 0;
    }
  }
  return BVar1;
}

// ============================================================================
// KPlayer::CheckTrade
// Address : 0x080c03a0  |  Size: 139 bytes
// Symbol  : _ZN7KPlayer10CheckTradeEv
// ============================================================================
/* DWARF original prototype: BOOL CheckTrade(KPlayer * this) */

BOOL __thiscall KPlayer::CheckTrade(KPlayer *this)

{
  BOOL BVar1;
  BOOL BVar2;
  
  BVar1 = IsWaitingRemove(this);
  if (BVar1 == 0) {
    BVar1 = IsExchangingServer(this);
    BVar2 = 1;
    if (BVar1 != 0) {
      KSG_LogFile::printf_t
                (&::::g_SysAlarmLogFile,"[%s][%s] try to trade or drop item when exchanging...\r\n",
                 this->m_AccountName,this->m_PlayerName);
      return 0;
    }
  }
  else {
    KSG_LogFile::printf_t
              (&::::g_SysAlarmLogFile,"[%s][%s] try to trade or drop item when exiting...\r\n",
               this->m_AccountName,this->m_PlayerName);
    BVar2 = 0;
  }
  return BVar2;
}

// ============================================================================
// KPlayer::CheckTradeFromTireSystem
// Address : 0x080c1fb0  |  Size: 72 bytes
// Symbol  : _ZN7KPlayer24CheckTradeFromTireSystemEv
// ============================================================================
/* DWARF original prototype: BOOL CheckTradeFromTireSystem(KPlayer * this) */

BOOL __thiscall KPlayer::CheckTradeFromTireSystem(KPlayer *this)

{
  KE_LIMITTIME_STATE KVar1;
  
  if ((KPlayerLimitTime::ms_bForbitTradeWhenTire == 0) ||
     (KVar1 = KPlayerLimitTime::GetLimitTimeState(&this->m_PlayerLimitTime),
     KVar1 != emLIMITTIME_ILLHEALTH)) {
    return 1;
  }
  Msg2Player(this,::::L_PLAYER_TIRE_MSG11);
  return 0;
}

// ============================================================================
// KPlayer::TradeApplyClose
// Address : 0x080c26e0  |  Size: 84 bytes
// Symbol  : _ZN7KPlayer15TradeApplyCloseEPh
// ============================================================================
/* DWARF original prototype: void TradeApplyClose(KPlayer * this, BYTE * pProtocol) */

void __thiscall KPlayer::TradeApplyClose(KPlayer *this,BYTE *pProtocol)

{
  BOOL BVar1;
  
  BVar1 = CheckTrading(this);
  if (BVar1 == 0) {
    KPlayerMenuState::SetState(&this->m_cMenuState,this->m_nPlayerIndex,0,(char *)0x0,0,0);
  }
  return;
}

// ============================================================================
// KPlayer::CancelTrade
// Address : 0x080c2740  |  Size: 297 bytes
// Symbol  : _ZN7KPlayer11CancelTradeEi
// ============================================================================
/* DWARF original prototype: void CancelTrade(KPlayer * this, int nDestIdx) */

void __thiscall KPlayer::CancelTrade(KPlayer *this,int nDestIdx)

{
  KItemList *this_00;
  undefined1 local_12;
  undefined1 local_11;
  
                    /* Unresolved local var: TRADE_DECISION_SYNC sSync@[???] */
  this_00 = &this->m_ItemList;
  KItemList::RecoverTrade(this_00);
  KItemList::ClearRoom(this_00,2);
  KItemList::ClearRoom(this_00,4);
  KTrade::Release(&this->m_cTrade);
  KItemList::RecoverTrade(&::::Player[nDestIdx].m_ItemList);
  KItemList::ClearRoom(&::::Player[nDestIdx].m_ItemList,2);
  KItemList::ClearRoom(&::::Player[nDestIdx].m_ItemList,4);
  KTrade::Release(&::::Player[nDestIdx].m_cTrade);
  local_12 = 0x78;
  local_11 = 0;
  SendData(this,&local_12,2);
  SendData(::::Player + nDestIdx,&local_12,2);
  KPlayerMenuState::RestoreBackupState(&this->m_cMenuState,this->m_nPlayerIndex);
  KPlayerMenuState::RestoreBackupState(&::::Player[nDestIdx].m_cMenuState,nDestIdx);
  return;
}

// ============================================================================
// KPlayer::CancelTrade
// Address : 0x080c2870  |  Size: 87 bytes
// Symbol  : _ZN7KPlayer11CancelTradeEv
// ============================================================================
/* DWARF original prototype: void CancelTrade(KPlayer * this) */

void __thiscall KPlayer::CancelTrade(KPlayer *this)

{
  int nDestIdx;
  
                    /* Unresolved local var: int nDestIdx@[???] */
  if ((((this->m_cTrade).m_bIsTrading == 0) ||
      (nDestIdx = (this->m_cTrade).m_nTradeDest, 0x4ae < nDestIdx - 1U)) ||
     (::::Player[nDestIdx].m_cTrade.m_nTradeDest != this->m_nPlayerIndex)) {
    return;
  }
  CancelTrade(this,nDestIdx);
  return;
}

// ============================================================================
// KPlayer::TradeMoveMoney
// Address : 0x080c28d0  |  Size: 125 bytes
// Symbol  : _ZN7KPlayer14TradeMoveMoneyEPh
// ============================================================================
/* DWARF original prototype: void TradeMoveMoney(KPlayer * this, BYTE * pProtocol) */

void __thiscall KPlayer::TradeMoveMoney(KPlayer *this,BYTE *pProtocol)

{
  BOOL BVar1;
  int iVar2;
  int iVar3;
  
                    /* Unresolved local var: int nMoney@[???]
                       Unresolved local var: TRADE_MOVE_MONEY_COMMAND * pMoney@[???] */
  BVar1 = CheckTrading(this);
  if ((BVar1 == 0) || ((this->m_cTrade).m_nTradeLock != 0)) {
    return;
  }
  iVar3 = *(int *)(pProtocol + 1);
  if ((iVar3 < 0) || (iVar2 = KItemList::GetEquipmentMoney(&this->m_ItemList), iVar2 < iVar3)) {
    iVar3 = 0;
  }
  else {
    iVar3 = *(int *)(pProtocol + 1);
  }
  KItemList::TradeMoveMoney(&this->m_ItemList,iVar3);
  return;
}

// ============================================================================
// KPlayer::TradeApplyOpen
// Address : 0x080c2950  |  Size: 285 bytes
// Symbol  : _ZN7KPlayer14TradeApplyOpenEPh
// ============================================================================
/* DWARF original prototype: void TradeApplyOpen(KPlayer * this, BYTE * pProtocol) */

void __thiscall KPlayer::TradeApplyOpen(KPlayer *this,BYTE *pProtocol)

{
  int iVar1;
  BOOL BVar2;
  size_t __n;
  char local_110 [256];
  
                    /* Unresolved local var: TRADE_APPLY_OPEN_COMMAND * pApply@[???]
                       Unresolved local var: char[256] szSentence@[???]
                       Unresolved local var: int nLength@[???] */
  BVar2 = CheckGlobalTrade(this);
  if (BVar2 == 0) {
    return;
  }
  BVar2 = CheckTrading(this);
  if (BVar2 != 0) {
    return;
  }
  if ((this->m_cStall).m_nStallState != 0) {
    return;
  }
  BVar2 = CheckTradeFromTireSystem(this);
  if (BVar2 == 0) {
    return;
  }
  local_110[0] = '\0';
  __n = *(ushort *)(pProtocol + 1) - 2;
  if ((int)__n < 0) {
    return;
  }
  if ((int)__n < 0x100) {
    if (__n == 0) goto LAB_080c29e9;
  }
  else {
    __n = 0xff;
  }
  memcpy(local_110,pProtocol + 3,__n);
  local_110[__n] = '\0';
LAB_080c29e9:
  iVar1 = (this->m_cMenuState).m_nState;
  if (iVar1 == 1) {
    if (((this->m_cTeam).m_nFlag != 0) && (iVar1 = (this->m_cTeam).m_nID, -1 < iVar1)) {
      KTeam::SetTeamClose(::::g_Team + iVar1);
    }
  }
  else if ((iVar1 != 2) && (iVar1 != 0)) {
    return;
  }
  KPlayerMenuState::SetState(&this->m_cMenuState,this->m_nPlayerIndex,2,local_110,__n,0);
  return;
}

// ============================================================================
// KPlayer::TradeApplyStart
// Address : 0x080c4330  |  Size: 275 bytes
// Symbol  : _ZN7KPlayer15TradeApplyStartEPh
// ============================================================================
/* DWARF original prototype: void TradeApplyStart(KPlayer * this, BYTE * pProtocol) */

void __thiscall KPlayer::TradeApplyStart(KPlayer *this,BYTE *pProtocol)

{
  BOOL BVar1;
  int iVar2;
  undefined1 local_19;
  int local_18;
  DWORD local_14;
  
                    /* Unresolved local var: TRADE_APPLY_START_COMMAND * pStart@[???]
                       Unresolved local var: int nPlayer@[???]
                       Unresolved local var: TRADE_APPLY_START_SYNC sApply@[???] */
  BVar1 = CheckGlobalTrade(this);
  if (BVar1 != 0) {
    BVar1 = CheckTrading(this);
    if ((BVar1 == 0) && (::::g_GlobalSetting.m_nTripMode != emTRIPMODE_SERVER)) {
      BVar1 = CheckTradeFromTireSystem(this);
      if (BVar1 != 0) {
        iVar2 = FindAroundPlayer(this,*(DWORD *)(pProtocol + 1));
        if ((-1 < iVar2) && (::::Player[iVar2].m_cMenuState.m_nState == 2)) {
          BVar1 = CheckTrade(this);
          if (BVar1 != 0) {
            BVar1 = CheckTrade(::::Player + iVar2);
            if (BVar1 != 0) {
              BVar1 = IsCheckValueValid(this,*pProtocol,*(DWORD *)(pProtocol + 5));
              if (BVar1 != 0) {
                (this->m_cTrade).m_nApplyIdx = iVar2;
                local_19 = 0x8b;
                local_18 = this->m_nPlayerIndex;
                local_14 = ::::Npc[this->m_nIndex].m_dwID;
                SendData(::::Player + iVar2,&local_19,9);
              }
            }
          }
        }
      }
    }
  }
  return;
}

// ============================================================================
// KPlayer::c2sTradeReplyStart
// Address : 0x080cbbb0  |  Size: 1090 bytes
// Symbol  : _ZN7KPlayer18c2sTradeReplyStartEPh
// ============================================================================
/* DWARF original prototype: void c2sTradeReplyStart(KPlayer * this, BYTE * pProtocol) */

void __thiscall KPlayer::c2sTradeReplyStart(KPlayer *this,BYTE *pProtocol)

{
  int nDest;
  void *pvVar1;
  BOOL BVar2;
  KPlayer *pKVar3;
  int iVar4;
  int nPlayerIdx;
  undefined1 local_33;
  undefined2 local_32;
  undefined2 local_30;
  DWORD local_2e;
  undefined1 local_2a;
  undefined2 local_29;
  undefined2 local_27;
  void *local_25;
  undefined1 local_21;
  undefined2 local_20;
  undefined2 local_1e;
  void *local_1c;
  C2S_APPLY_TEAM_OPEN_CLOSE local_18;
  
                    /* Unresolved local var: TRADE_REPLY_START_COMMAND * pReply@[???] */
  BVar2 = CheckTrading(this);
  if ((((((BVar2 == 0) && ((this->m_cStall).m_nStallState == 0)) && (pProtocol != (BYTE *)0x0)) &&
       ((nDest = *(int *)(pProtocol + 2), nDest - 1U < 0x4af &&
        (pKVar3 = ::::Player + nDest, 0 < pKVar3->m_nIndex)))) &&
      (((pKVar3->m_cTrade).m_nApplyIdx == this->m_nPlayerIndex &&
       ((BVar2 = CheckTrading(pKVar3), BVar2 == 0 || (pProtocol[1] == '\0')))))) &&
     (((pKVar3->m_cStall).m_nStallState == 0 &&
      ((BVar2 = IsCheckValueValid(this,*pProtocol,*(DWORD *)(pProtocol + 6)), BVar2 != 0 &&
       (::::g_GlobalSetting.m_nTripMode != emTRIPMODE_SERVER)))))) {
    if (this->m_bForbitMoveOrTradeItem == false) {
      pKVar3 = ::::Player + nDest;
      if (pKVar3->m_bForbitMoveOrTradeItem == false) {
        if (pProtocol[1] == '\0') {
          iVar4 = this->m_nIndex;
        }
        else {
          iVar4 = this->m_nIndex;
          if (::::Npc[iVar4].m_SubWorldIndex == ::::Npc[pKVar3->m_nIndex].m_SubWorldIndex) {
            if ((this->m_cMenuState).m_nState != 2) {
              return;
            }
            BVar2 = CheckTrade(this);
            if (BVar2 == 0) {
              return;
            }
            BVar2 = CheckTrade(::::Player + nDest);
            if (BVar2 == 0) {
              return;
            }
            if (::::Player[nDest].m_cMenuState.m_nState == 1) {
                    /* Unresolved local var: C2S_APPLY_TEAM_OPEN_CLOSE sClose@[???] */
              local_18.dwOpenClose = 0;
              SetTeamState(::::Player + nDest,&local_18);
            }
            if (::::Npc[this->m_nIndex].m_eDoing == do_sit) {
              KNpc::SendCommand(::::Npc + this->m_nIndex,do_stand,0,0,0);
            }
            if (::::Npc[::::Player[nDest].m_nIndex].m_eDoing == do_sit) {
              KNpc::SendCommand(::::Npc + ::::Player[nDest].m_nIndex,do_stand,0,0,0);
            }
            KItemList::StartTrade(&this->m_ItemList);
            KTrade::Release(&this->m_cTrade);
            KTrade::StartTrade(&this->m_cTrade,nDest,0,0);
            KPlayerMenuState::SetState
                      (&this->m_cMenuState,this->m_nPlayerIndex,3,(char *)0x0,0,
                       ::::Npc[::::Player[nDest].m_nIndex].m_dwID);
            KItemList::StartTrade(&::::Player[nDest].m_ItemList);
            KTrade::Release(&::::Player[nDest].m_cTrade);
            KTrade::StartTrade(&::::Player[nDest].m_cTrade,this->m_nPlayerIndex,0,0);
            KPlayerMenuState::SetState
                      (&::::Player[nDest].m_cMenuState,nDest,3,(char *)0x0,0,
                       ::::Npc[this->m_nIndex].m_dwID);
            return;
          }
        }
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
        local_33 = 0x86;
        local_30 = 0xd;
        local_32 = 8;
        local_2e = ::::Npc[iVar4].m_dwID;
                    /* try { // try from 080cbd00 to 080cbd04 has its CatchHandler @ 080cbfc1 */
        SendData(pKVar3,&local_33,9);
        return;
      }
      local_2a = 0x86;
      local_27 = 0x2c;
      local_25 = (void *)0x0;
      local_29 = 8;
                    /* try { // try from 080cbd79 to 080cbd7d has its CatchHandler @ 080cbfe5 */
      SendData(pKVar3,&local_2a,9);
      pvVar1 = local_25;
    }
    else {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      local_21 = 0x86;
      local_1e = 0x2c;
      local_1c = (void *)0x0;
      local_20 = 8;
                    /* try { // try from 080cbd33 to 080cbd37 has its CatchHandler @ 080cbfda */
      SendData(this,&local_21,9);
      pvVar1 = local_1c;
    }
    if (pvVar1 != (void *)0x0) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
      operator_delete__(pvVar1);
    }
  }
  return;
}

// ============================================================================
// KPlayer::TradeDecision
// Address : 0x080cdcc0  |  Size: 9269 bytes
// Symbol  : _ZN7KPlayer13TradeDecisionEPh
// ============================================================================
/* DWARF original prototype: void TradeDecision(KPlayer * this, BYTE * pProtocol) */

void __thiscall KPlayer::TradeDecision(KPlayer *this,BYTE *pProtocol)

{
  KItemList *this_00;
  KItemList *this_01;
  BYTE BVar1;
  byte bVar2;
  int nDestIdx;
  int iVar3;
  DWORD DVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  int iVar11;
  int iVar12;
  int iVar13;
  int iVar14;
  UINT UVar15;
  bool bVar16;
  KNpc *pKVar17;
  KPlayer *pKVar18;
  char *pcVar19;
  int iVar20;
  BOOL BVar21;
  size_t sVar22;
  BOOL BVar23;
  PlayerItem *pPVar24;
  KItem *pKVar25;
  int iVar26;
  LPCSTR pCVar27;
  FILE *pFVar28;
  int iVar29;
  int iVar30;
  int *piVar31;
  int iVar32;
  int iVar33;
  uint nMoney;
  int iVar34;
  FILE *local_8ac;
  int local_898;
  int local_890;
  int local_888;
  int local_880;
  int local_874;
  int local_864;
  int local_854;
  int local_844;
  char local_811 [1024];
  char local_411 [260];
  CHAR local_30d [256];
  char local_20d [255];
  char local_10e [80];
  char local_be [80];
  char local_6e [32];
  char local_4e [32];
  undefined1 local_2e;
  ushort local_2d;
  undefined2 local_2b;
  void *local_29;
  undefined1 local_25;
  ushort local_24;
  undefined2 local_22;
  void *local_20;
  int local_1c;
  int local_18;
  undefined1 local_12;
  undefined1 local_11;
  
                    /* Unresolved local var: int nDestIdx@[???]
                       Unresolved local var: TRADE_DECISION_COMMAND * pDecision@[???] */
  (this->m_cTrade).m_nApplyIdx = -1;
  BVar21 = CheckTrading(this);
  if (BVar21 == 0) {
    return;
  }
  nDestIdx = (this->m_cTrade).m_nTradeDest;
  if (0x4ae < nDestIdx - 1U) {
    return;
  }
  if (::::Player[nDestIdx].m_cTrade.m_nTradeDest != this->m_nPlayerIndex) {
    return;
  }
  BVar21 = CheckTrade(this);
  if (BVar21 == 0) {
    return;
  }
  BVar21 = CheckTrade(::::Player + nDestIdx);
  if (BVar21 == 0) {
    return;
  }
  if (::::Npc[::::Player[nDestIdx].m_nIndex].m_SubWorldIndex !=
      ::::Npc[this->m_nIndex].m_SubWorldIndex) {
    return;
  }
  if (pProtocol[1] == '\0') goto LAB_080cdd91;
  BVar21 = CheckGlobalTrade(this);
  pKVar18 = ::::Player;
  if (BVar21 == 0) {
    return;
  }
  BVar1 = pProtocol[1];
  if (BVar1 == '\x02') {
    if ((this->m_cTrade).m_nTradeLock == 0) {
      (this->m_cTrade).m_nTradeState = 0;
      (this->m_cTrade).m_nTradeLock = 1;
      pKVar18[(this->m_cTrade).m_nTradeDest].m_cTrade.m_nTradeState = 0;
    }
  }
  else if ((BVar1 != '\x03') && (BVar1 != '\x04')) {
    if (BVar1 != '\0') {
      if (BVar1 != '\x01') {
        return;
      }
      if (((this->m_cTrade).m_nTradeLock != 1) ||
         (iVar34 = (this->m_cTrade).m_nTradeDest, ::::Player[iVar34].m_cTrade.m_nTradeLock != 1))
      goto LAB_080cddc2;
      if (::::Player[iVar34].m_cTrade.m_nTradeState == 0) {
        (this->m_cTrade).m_nTradeState = 1;
        SyncTradeState(this);
        return;
      }
      this_00 = &this->m_ItemList;
      BVar21 = KItemList::CheckRoomItems(this_00,room_trade);
      if ((BVar21 != 0) && (BVar21 = KItemList::CheckRoomItems(this_00,room_trade1), BVar21 != 0)) {
        this_01 = &pKVar18[nDestIdx].m_ItemList;
        BVar21 = KItemList::CheckRoomItems(this_01,room_trade);
        if ((BVar21 != 0) && (BVar21 = KItemList::CheckRoomItems(this_01,room_trade1), BVar21 != 0))
        {
          iVar34 = (this->m_ItemList).m_Room[2].m_nMoney;
          iVar29 = (this->m_ItemList).m_Room[0].m_nMoney;
          iVar30 = ::::Player[nDestIdx].m_ItemList.m_Room[0].m_nMoney;
          iVar3 = ::::Player[nDestIdx].m_ItemList.m_Room[2].m_nMoney;
          if ((((iVar34 < 0) || (iVar29 < iVar34)) || (iVar29 = iVar29 + iVar3, iVar29 < 0)) ||
             (iVar29 - iVar34 < 0)) {
            CancelTrade(this,nDestIdx);
            pcVar19 = ::::G_PLAYER_24;
            sVar22 = strlen(::::G_PLAYER_24);
            KPlayerChat::SendSystemInfo(1,this->m_nPlayerIndex,::::G_PLAYER_13,pcVar19,sVar22);
            pcVar19 = ::::G_PLAYER_25;
            sVar22 = strlen(::::G_PLAYER_25);
            KPlayerChat::SendSystemInfo
                      (1,::::Player[nDestIdx].m_nPlayerIndex,::::G_PLAYER_13,pcVar19,sVar22);
            return;
          }
          if (((iVar3 < 0) || (iVar30 < iVar3)) ||
             ((iVar30 = iVar34 + iVar30, iVar30 < 0 || (iVar30 - iVar3 < 0)))) {
            CancelTrade(this,nDestIdx);
            pcVar19 = ::::G_PLAYER_24;
            sVar22 = strlen(::::G_PLAYER_24);
            KPlayerChat::SendSystemInfo
                      (1,::::Player[nDestIdx].m_nPlayerIndex,::::G_PLAYER_13,pcVar19,sVar22);
            pcVar19 = ::::G_PLAYER_25;
            sVar22 = strlen(::::G_PLAYER_25);
            KPlayerChat::SendSystemInfo(1,this->m_nPlayerIndex,::::G_PLAYER_13,pcVar19,sVar22);
            return;
          }
          KItemList::GetTradeRoomItemInfo(&::::Player[nDestIdx].m_ItemList);
          BVar21 = KItemList::TradeCheckCanPlace(this_00);
          KItemSet::BackItemInfo(&::::ItemSet);
          KItemList::GetTradeRoomItemInfo(this_00);
          BVar23 = KItemList::TradeCheckCanPlace(&::::Player[nDestIdx].m_ItemList);
          if (BVar21 == 0) {
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
            (this->m_cTrade).m_nTradeState = 0;
            local_20 = (void *)0x0;
            local_25 = 0x86;
            local_24 = 4;
            local_22 = 0xb;
                    /* try { // try from 080cf114 to 080cf141 has its CatchHandler @ 080cf1fc */
            SendData(this,&local_25,5);
            local_22 = 0xc;
            SendData(::::Player + nDestIdx,&local_25,local_24 + 1);
            if (local_20 != (void *)0x0) {
              operator_delete__(local_20);
            }
            local_20 = (void *)0x0;
            if (BVar23 != 0) goto LAB_080cddc2;
          }
          else if (BVar23 != 0) {
            pPVar24 = KItemList::GetFirstItem(this_00);
            bVar16 = false;
            while (pPVar24 != (PlayerItem *)0x0) {
              if (pPVar24->nPlace == 5) {
                if (::::g_GlobalSetting.m_nLogPlayerTradeItem == 0) {
                  pKVar25 = ::::Item + pPVar24->nIdx;
                  if ((((pKVar25->m_nBindState == 0) &&
                       ((pKVar25->m_forbitProp).bForbitThrowAway == '\0')) &&
                      ((pKVar25->m_forbitProp).bIsValuable == '\0')) &&
                     (((pKVar25->m_CommonAttrib).nItemGenre != 4 ||
                      (iVar29 = KItemSet::CheckTradeLogFilter
                                          (&::::ItemSet,(pKVar25->m_CommonAttrib).nDetailType),
                      -1 < iVar29)))) goto LAB_080ce881;
                  if (!bVar16) {
                    /* Unresolved local var: char[260] szFile@[???] */
                    sprintf(local_411,"Logs/trade_task_item_%d%d%d.log",
                            ::::g_SubWorldSet.m_tmStruct.tm_year,::::g_SubWorldSet.m_tmStruct.tm_mon
                            ,::::g_SubWorldSet.m_tmStruct.tm_mday);
                    local_8ac = fopen(local_411,"a+b");
                    if (local_8ac == (FILE *)0x0) goto LAB_080ce328;
                    bVar16 = true;
                  }
                  pKVar18 = ::::Player;
                  pKVar25 = ::::Item + pPVar24->nIdx;
                  DVar4 = pKVar25->m_dwGenTime;
                    /* Unresolved local var: int nCount@[???] */
                  if (((pKVar25->m_CommonAttrib).bStack == 0) ||
                     (iVar29 = pKVar25->m_nCurrentDur, iVar29 < 1)) {
LAB_080ce7b7:
                    iVar29 = 1;
                  }
                  else {
                    iVar30 = pKVar25->m_nMaxDurability;
                    if (iVar30 < 1) {
                      iVar30 = 1;
                    }
                    if (iVar30 < iVar29) goto LAB_080ce7b7;
                  }
                  pCVar27 = KItem::GetGmCommand(pKVar25,local_30d,0x100);
                  sprintf(local_811,::::L_PLAYER_12,this->m_AccountName,::::Npc[this->m_nIndex].Name
                          ,::::Item[pPVar24->nIdx].m_CommonAttrib.szItemName,pCVar27,iVar29,
                          pKVar18[nDestIdx].m_AccountName,pKVar18[nDestIdx].m_PlayerName,DVar4);
                  sVar22 = strlen(local_811);
                  fwrite(local_811,1,sVar22,local_8ac);
                }
                else {
                  iVar29 = pPVar24->nIdx;
                  pKVar25 = ::::Item + iVar29;
                  if (((pKVar25->m_nBindState == 0) &&
                      ((pKVar25->m_forbitProp).bForbitThrowAway == '\0')) &&
                     ((pKVar25->m_forbitProp).bIsValuable == '\0')) {
                    if (::::g_GlobalSetting.m_nLogPlayerTradeItem == 2) {
                      if ((pKVar25->m_CommonAttrib).nItemGenre != 4) goto LAB_080ce881;
                      iVar29 = KItemSet::CheckTradeLogFilter
                                         (&::::ItemSet,(pKVar25->m_CommonAttrib).nDetailType);
                      if (iVar29 < 0) {
                        iVar29 = pPVar24->nIdx;
                        goto LAB_080ce923;
                      }
                    }
                    if (::::g_GlobalSetting.m_nLogPlayerTradeItem == 3) {
                      if ((pPVar24->nPlace == 5) &&
                         (iVar29 = pPVar24->nIdx, ::::Item[iVar29].m_CommonAttrib.nItemGenre == 4))
                      goto LAB_080ce923;
                    }
                    else if (::::g_GlobalSetting.m_nLogPlayerTradeItem == 4) {
                      iVar29 = pPVar24->nIdx;
                      goto LAB_080ce923;
                    }
                  }
                  else {
LAB_080ce923:
                    /* Unresolved local var: int nDefQuality@[???]
                       Unresolved local var: int nDefDetailType@[???] */
                    pKVar25 = ::::Item + iVar29;
                    iVar29 = (pKVar25->m_CommonAttrib).nItemQuality;
                    if (iVar29 == 1) {
                      local_898 = (pKVar25->m_CommonAttrib).nRecordIndex;
                    }
                    else {
                      local_898 = (pKVar25->m_CommonAttrib).nDetailType;
                    }
                    /* Unresolved local var: int nCount@[???] */
                    if (((pKVar25->m_CommonAttrib).bStack == 0) ||
                       (local_874 = pKVar25->m_nCurrentDur, local_874 < 1)) {
LAB_080ce978:
                      local_874 = 1;
                    }
                    else {
                      iVar30 = pKVar25->m_nMaxDurability;
                      if (iVar30 < 1) {
                        iVar30 = 1;
                      }
                      if (iVar30 < local_874) goto LAB_080ce978;
                    }
                    bVar2 = pKVar25->m_arybtExParam[0];
                    iVar30 = (pKVar25->m_GeneratorParam).nGeneratorLevel[4];
                    iVar26 = (pKVar25->m_GeneratorParam).nGeneratorLevel[5];
                    iVar5 = (pKVar25->m_GeneratorParam).nGeneratorLevel[3];
                    iVar6 = (pKVar25->m_GeneratorParam).nGeneratorLevel[1];
                    iVar7 = (pKVar25->m_GeneratorParam).nGeneratorLevel[2];
                    iVar8 = (pKVar25->m_GeneratorParam).nGeneratorLevel[0];
                    iVar9 = (pKVar25->m_CommonAttrib).nSeries;
                    iVar10 = (pKVar25->m_GeneratorParam).nLuck;
                    iVar11 = (pKVar25->m_CommonAttrib).nLevel;
                    iVar12 = (pKVar25->m_CommonAttrib).nItemGenre;
                    iVar13 = (pKVar25->m_CommonAttrib).nParticularType;
                    UVar15 = (pKVar25->m_GeneratorParam).uRandomSeed;
                    iVar14 = (pKVar25->m_GeneratorParam).nVersion;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
                    iVar32 = ::::Player[this->m_nPlayerIndex].m_nIndex;
                    local_18 = 0;
                    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar32].m_SubWorldIndex,
                                       ::::Npc[iVar32].m_RegionIndex,::::Npc[iVar32].m_MapX,
                                       ::::Npc[iVar32].m_MapY,::::Npc[iVar32].m_OffX,
                                       ::::Npc[iVar32].m_OffY,&local_1c,&local_18);
                    iVar20 = local_18;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
                    iVar32 = ::::Player[this->m_nPlayerIndex].m_nIndex;
                    local_18 = 0;
                    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar32].m_SubWorldIndex,
                                       ::::Npc[iVar32].m_RegionIndex,::::Npc[iVar32].m_MapX,
                                       ::::Npc[iVar32].m_MapY,::::Npc[iVar32].m_OffX,
                                       ::::Npc[iVar32].m_OffY,&local_18,&local_1c);
                    iVar32 = this->m_nPlayerIndex;
                    iVar33 = ::::Npc[::::Player[iVar32].m_nIndex].m_SubWorldIndex;
                    if ((iVar33 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar33)) {
                      iVar33 = 0;
                    }
                    else {
                      iVar33 = ::::SubWorld[iVar33].m_SubWorldID;
                    }
                    KSG_LogFile::printf_t
                              (&::::g_NewLogFile,
                               "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\tItemName[%s]ItemCreate:AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d)\tCount:%d\t"
                               ,::::Player[iVar32].m_AccountName,::::Player[iVar32].m_PlayerName,
                               ::::g_SubWorldSet.m_tmStruct.tm_year,
                               ::::g_SubWorldSet.m_tmStruct.tm_mon,
                               ::::g_SubWorldSet.m_tmStruct.tm_mday,
                               ::::g_SubWorldSet.m_tmStruct.tm_hour,
                               ::::g_SubWorldSet.m_tmStruct.tm_min,
                               ::::g_SubWorldSet.m_tmStruct.tm_sec,iVar33,
                               (int)(((uint)(local_18 >> 0x1f) >> 0x1b) + local_18) >> 5,
                               (int)(((uint)(iVar20 >> 0x1f) >> 0x1b) + iVar20) >> 5,
                               (pKVar25->m_CommonAttrib).szItemName,iVar14,UVar15,iVar29,iVar12,
                               local_898,iVar13,iVar11,iVar9,iVar10,iVar8,iVar6,iVar7,iVar5,iVar30,
                               iVar26,(uint)bVar2,local_874);
                    KSG_LogFile::printf_t
                              (&::::g_NewLogFile,::::L_PLAYER_25,::::Player[nDestIdx].m_AccountName,
                               ::::Player[nDestIdx].m_PlayerName);
                    /* Unresolved local var: int nDefQuality@[???]
                       Unresolved local var: int nDefDetailType@[???] */
                    pKVar25 = ::::Item + pPVar24->nIdx;
                    iVar29 = (pKVar25->m_CommonAttrib).nItemQuality;
                    if (iVar29 == 1) {
                      local_890 = (pKVar25->m_CommonAttrib).nRecordIndex;
                    }
                    else {
                      local_890 = (pKVar25->m_CommonAttrib).nDetailType;
                    }
                    /* Unresolved local var: int nCount@[???] */
                    if (((pKVar25->m_CommonAttrib).bStack == 0) ||
                       (local_864 = pKVar25->m_nCurrentDur, local_864 < 1)) {
LAB_080ced4c:
                      local_864 = 1;
                    }
                    else {
                      iVar30 = pKVar25->m_nMaxDurability;
                      if (iVar30 < 1) {
                        iVar30 = 1;
                      }
                      if (iVar30 < local_864) goto LAB_080ced4c;
                    }
                    bVar2 = pKVar25->m_arybtExParam[0];
                    iVar30 = (pKVar25->m_GeneratorParam).nGeneratorLevel[5];
                    iVar26 = (pKVar25->m_GeneratorParam).nGeneratorLevel[4];
                    iVar5 = (pKVar25->m_GeneratorParam).nGeneratorLevel[3];
                    iVar6 = (pKVar25->m_GeneratorParam).nGeneratorLevel[2];
                    iVar7 = (pKVar25->m_GeneratorParam).nGeneratorLevel[1];
                    iVar8 = (pKVar25->m_GeneratorParam).nGeneratorLevel[0];
                    iVar9 = (pKVar25->m_GeneratorParam).nLuck;
                    iVar10 = (pKVar25->m_CommonAttrib).nSeries;
                    iVar11 = (pKVar25->m_CommonAttrib).nLevel;
                    iVar12 = (pKVar25->m_CommonAttrib).nParticularType;
                    iVar13 = (pKVar25->m_CommonAttrib).nItemGenre;
                    UVar15 = (pKVar25->m_GeneratorParam).uRandomSeed;
                    iVar14 = (pKVar25->m_GeneratorParam).nVersion;
                    iVar32 = ::::Player[nDestIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
                    local_18 = 0;
                    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar32].m_SubWorldIndex,
                                       ::::Npc[iVar32].m_RegionIndex,::::Npc[iVar32].m_MapX,
                                       ::::Npc[iVar32].m_MapY,::::Npc[iVar32].m_OffX,
                                       ::::Npc[iVar32].m_OffY,&local_1c,&local_18);
                    iVar33 = local_18;
                    iVar32 = ::::Player[nDestIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
                    local_18 = 0;
                    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar32].m_SubWorldIndex,
                                       ::::Npc[iVar32].m_RegionIndex,::::Npc[iVar32].m_MapX,
                                       ::::Npc[iVar32].m_MapY,::::Npc[iVar32].m_OffX,
                                       ::::Npc[iVar32].m_OffY,&local_18,&local_1c);
                    iVar32 = ::::Npc[::::Player[nDestIdx].m_nIndex].m_SubWorldIndex;
                    if ((iVar32 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar32)) {
                      iVar32 = 0;
                    }
                    else {
                      iVar32 = ::::SubWorld[iVar32].m_SubWorldID;
                    }
                    KSG_LogFile::printf_t
                              (&::::g_NewLogFile,
                               "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\tItemName[%s]ItemCreate:AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d)\tCount:%d\t"
                               ,::::Player[nDestIdx].m_AccountName,::::Player[nDestIdx].m_PlayerName
                               ,::::g_SubWorldSet.m_tmStruct.tm_year,
                               ::::g_SubWorldSet.m_tmStruct.tm_mon,
                               ::::g_SubWorldSet.m_tmStruct.tm_mday,
                               ::::g_SubWorldSet.m_tmStruct.tm_hour,
                               ::::g_SubWorldSet.m_tmStruct.tm_min,
                               ::::g_SubWorldSet.m_tmStruct.tm_sec,iVar32,
                               (int)(((uint)(local_18 >> 0x1f) >> 0x1b) + local_18) >> 5,
                               (int)(((uint)(iVar33 >> 0x1f) >> 0x1b) + iVar33) >> 5,
                               (pKVar25->m_CommonAttrib).szItemName,iVar14,UVar15,iVar29,iVar13,
                               local_890,iVar12,iVar11,iVar10,iVar9,iVar8,iVar7,iVar6,iVar5,iVar26,
                               iVar30,(uint)bVar2,local_864);
                    KSG_LogFile::printf_t
                              (&::::g_NewLogFile,::::L_PLAYER_27,this->m_AccountName,
                               ::::Npc[this->m_nIndex].Name);
                  }
                }
LAB_080ce881:
                pPVar24 = KItemList::GetNextItem(this_00);
              }
              else {
                pPVar24 = KItemList::GetNextItem(this_00);
              }
            }
            pPVar24 = KItemList::GetFirstItem(&::::Player[nDestIdx].m_ItemList);
            while (pPVar24 != (PlayerItem *)0x0) {
              if (pPVar24->nPlace == 5) {
                if (::::g_GlobalSetting.m_nLogPlayerTradeItem == 0) {
                  pKVar25 = ::::Item + pPVar24->nIdx;
                  if ((((pKVar25->m_nBindState == 0) &&
                       ((pKVar25->m_forbitProp).bForbitThrowAway == '\0')) &&
                      ((pKVar25->m_forbitProp).bIsValuable == '\0')) &&
                     (((pKVar25->m_CommonAttrib).nItemGenre != 4 ||
                      (iVar29 = KItemSet::CheckTradeLogFilter
                                          (&::::ItemSet,(pKVar25->m_CommonAttrib).nDetailType),
                      -1 < iVar29)))) goto LAB_080ce26b;
                  if (!bVar16) {
                    /* Unresolved local var: char[80] szFile@[???] */
                    sprintf(local_10e,"Logs/trade_task_item_%d%d%d.log",
                            ::::g_SubWorldSet.m_tmStruct.tm_year,::::g_SubWorldSet.m_tmStruct.tm_mon
                            ,::::g_SubWorldSet.m_tmStruct.tm_mday);
                    local_8ac = fopen(local_10e,"a+b");
                    if (local_8ac == (FILE *)0x0) goto LAB_080ce328;
                    bVar16 = true;
                  }
                  pKVar17 = ::::Npc;
                  iVar29 = this->m_nIndex;
                  pKVar25 = ::::Item + pPVar24->nIdx;
                  DVar4 = pKVar25->m_dwGenTime;
                    /* Unresolved local var: int nCount@[???] */
                  if (((pKVar25->m_CommonAttrib).bStack == 0) ||
                     (iVar30 = pKVar25->m_nCurrentDur, iVar30 < 1)) {
LAB_080ce190:
                    iVar30 = 1;
                  }
                  else {
                    iVar26 = pKVar25->m_nMaxDurability;
                    if (iVar26 < 1) {
                      iVar26 = 1;
                    }
                    if (iVar26 < iVar30) goto LAB_080ce190;
                  }
                  pCVar27 = KItem::GetGmCommand(pKVar25,local_30d,0x100);
                  sprintf(local_811,::::L_PLAYER_12,::::Player[nDestIdx].m_AccountName,
                          ::::Npc[::::Player[nDestIdx].m_nIndex].Name,
                          ::::Item[pPVar24->nIdx].m_CommonAttrib.szItemName,pCVar27,iVar30,
                          this->m_AccountName,pKVar17[iVar29].Name,DVar4);
                  sVar22 = strlen(local_811);
                  fwrite(local_811,1,sVar22,local_8ac);
                }
                else {
                  iVar29 = pPVar24->nIdx;
                  pKVar25 = ::::Item + iVar29;
                  if (((pKVar25->m_nBindState == 0) &&
                      ((pKVar25->m_forbitProp).bForbitThrowAway == '\0')) &&
                     ((pKVar25->m_forbitProp).bIsValuable == '\0')) {
                    if (::::g_GlobalSetting.m_nLogPlayerTradeItem == 2) {
                      if ((pKVar25->m_CommonAttrib).nItemGenre != 4) goto LAB_080ce26b;
                      iVar29 = KItemSet::CheckTradeLogFilter
                                         (&::::ItemSet,(pKVar25->m_CommonAttrib).nDetailType);
                      if (iVar29 < 0) {
                        iVar29 = pPVar24->nIdx;
                        goto LAB_080cf881;
                      }
                    }
                    if (::::g_GlobalSetting.m_nLogPlayerTradeItem == 3) {
                      if ((pPVar24->nPlace == 5) &&
                         (iVar29 = pPVar24->nIdx, ::::Item[iVar29].m_CommonAttrib.nItemGenre == 4))
                      goto LAB_080cf881;
                    }
                    else if (::::g_GlobalSetting.m_nLogPlayerTradeItem == 4) {
                      iVar29 = pPVar24->nIdx;
                      goto LAB_080cf881;
                    }
                    goto LAB_080ce26b;
                  }
LAB_080cf881:
                    /* Unresolved local var: int nDefQuality@[???]
                       Unresolved local var: int nDefDetailType@[???] */
                  pKVar25 = ::::Item + iVar29;
                  iVar29 = (pKVar25->m_CommonAttrib).nItemQuality;
                  if (iVar29 == 1) {
                    local_888 = (pKVar25->m_CommonAttrib).nRecordIndex;
                  }
                  else {
                    local_888 = (pKVar25->m_CommonAttrib).nDetailType;
                  }
                    /* Unresolved local var: int nCount@[???] */
                  if (((pKVar25->m_CommonAttrib).bStack == 0) ||
                     (local_854 = pKVar25->m_nCurrentDur, local_854 < 1)) {
LAB_080cf8d6:
                    local_854 = 1;
                  }
                  else {
                    iVar30 = pKVar25->m_nMaxDurability;
                    if (iVar30 < 1) {
                      iVar30 = 1;
                    }
                    if (iVar30 < local_854) goto LAB_080cf8d6;
                  }
                  iVar30 = (pKVar25->m_GeneratorParam).nGeneratorLevel[5];
                  bVar2 = pKVar25->m_arybtExParam[0];
                  iVar26 = (pKVar25->m_GeneratorParam).nGeneratorLevel[4];
                  iVar5 = (pKVar25->m_GeneratorParam).nGeneratorLevel[2];
                  iVar6 = (pKVar25->m_GeneratorParam).nGeneratorLevel[3];
                  iVar7 = (pKVar25->m_GeneratorParam).nGeneratorLevel[1];
                  iVar8 = (pKVar25->m_GeneratorParam).nLuck;
                  iVar9 = (pKVar25->m_GeneratorParam).nGeneratorLevel[0];
                  iVar10 = (pKVar25->m_CommonAttrib).nSeries;
                  iVar11 = (pKVar25->m_CommonAttrib).nParticularType;
                  iVar12 = (pKVar25->m_CommonAttrib).nLevel;
                  iVar13 = (pKVar25->m_CommonAttrib).nItemGenre;
                  iVar14 = (pKVar25->m_GeneratorParam).nVersion;
                  UVar15 = (pKVar25->m_GeneratorParam).uRandomSeed;
                  iVar32 = ::::Player[nDestIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
                  local_18 = 0;
                  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar32].m_SubWorldIndex,
                                     ::::Npc[iVar32].m_RegionIndex,::::Npc[iVar32].m_MapX,
                                     ::::Npc[iVar32].m_MapY,::::Npc[iVar32].m_OffX,
                                     ::::Npc[iVar32].m_OffY,&local_1c,&local_18);
                  iVar33 = local_18;
                  iVar32 = ::::Player[nDestIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
                  local_18 = 0;
                  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar32].m_SubWorldIndex,
                                     ::::Npc[iVar32].m_RegionIndex,::::Npc[iVar32].m_MapX,
                                     ::::Npc[iVar32].m_MapY,::::Npc[iVar32].m_OffX,
                                     ::::Npc[iVar32].m_OffY,&local_18,&local_1c);
                  iVar32 = ::::Npc[::::Player[nDestIdx].m_nIndex].m_SubWorldIndex;
                  if ((iVar32 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar32)) {
                    iVar32 = 0;
                  }
                  else {
                    iVar32 = ::::SubWorld[iVar32].m_SubWorldID;
                  }
                  KSG_LogFile::printf_t
                            (&::::g_NewLogFile,
                             "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\tItemName[%s]ItemCreate:AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d)\tCount:%d\t"
                             ,::::Player[nDestIdx].m_AccountName,::::Player[nDestIdx].m_PlayerName,
                             ::::g_SubWorldSet.m_tmStruct.tm_year,
                             ::::g_SubWorldSet.m_tmStruct.tm_mon,
                             ::::g_SubWorldSet.m_tmStruct.tm_mday,
                             ::::g_SubWorldSet.m_tmStruct.tm_hour,
                             ::::g_SubWorldSet.m_tmStruct.tm_min,::::g_SubWorldSet.m_tmStruct.tm_sec
                             ,iVar32,(int)(((uint)(local_18 >> 0x1f) >> 0x1b) + local_18) >> 5,
                             (int)(((uint)(iVar33 >> 0x1f) >> 0x1b) + iVar33) >> 5,
                             (pKVar25->m_CommonAttrib).szItemName,iVar14,UVar15,iVar29,iVar13,
                             local_888,iVar11,iVar12,iVar10,iVar8,iVar9,iVar7,iVar5,iVar6,iVar26,
                             iVar30,(uint)bVar2,local_854);
                  KSG_LogFile::printf_t
                            (&::::g_NewLogFile,::::L_PLAYER_25,this->m_AccountName,
                             ::::Npc[this->m_nIndex].Name);
                    /* Unresolved local var: int nDefQuality@[???]
                       Unresolved local var: int nDefDetailType@[???] */
                  pKVar25 = ::::Item + pPVar24->nIdx;
                  iVar29 = (pKVar25->m_CommonAttrib).nItemQuality;
                  if (iVar29 == 1) {
                    local_880 = (pKVar25->m_CommonAttrib).nRecordIndex;
                  }
                  else {
                    local_880 = (pKVar25->m_CommonAttrib).nDetailType;
                  }
                    /* Unresolved local var: int nCount@[???] */
                  if (((pKVar25->m_CommonAttrib).bStack == 0) ||
                     (local_844 = pKVar25->m_nCurrentDur, local_844 < 1)) {
LAB_080cfca2:
                    local_844 = 1;
                  }
                  else {
                    iVar30 = pKVar25->m_nMaxDurability;
                    if (iVar30 < 1) {
                      iVar30 = 1;
                    }
                    if (iVar30 < local_844) goto LAB_080cfca2;
                  }
                  bVar2 = pKVar25->m_arybtExParam[0];
                  iVar30 = (pKVar25->m_GeneratorParam).nGeneratorLevel[5];
                  iVar26 = (pKVar25->m_GeneratorParam).nGeneratorLevel[4];
                  iVar5 = (pKVar25->m_GeneratorParam).nGeneratorLevel[3];
                  iVar6 = (pKVar25->m_GeneratorParam).nGeneratorLevel[2];
                  iVar7 = (pKVar25->m_GeneratorParam).nGeneratorLevel[1];
                  iVar8 = (pKVar25->m_GeneratorParam).nGeneratorLevel[0];
                  iVar9 = (pKVar25->m_GeneratorParam).nLuck;
                  iVar10 = (pKVar25->m_CommonAttrib).nSeries;
                  iVar11 = (pKVar25->m_CommonAttrib).nLevel;
                  iVar12 = (pKVar25->m_CommonAttrib).nParticularType;
                  iVar13 = (pKVar25->m_CommonAttrib).nItemGenre;
                  UVar15 = (pKVar25->m_GeneratorParam).uRandomSeed;
                  iVar14 = (pKVar25->m_GeneratorParam).nVersion;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
                  iVar32 = ::::Player[this->m_nPlayerIndex].m_nIndex;
                  local_18 = 0;
                  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar32].m_SubWorldIndex,
                                     ::::Npc[iVar32].m_RegionIndex,::::Npc[iVar32].m_MapX,
                                     ::::Npc[iVar32].m_MapY,::::Npc[iVar32].m_OffX,
                                     ::::Npc[iVar32].m_OffY,&local_1c,&local_18);
                  iVar20 = local_18;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
                  iVar32 = ::::Player[this->m_nPlayerIndex].m_nIndex;
                  local_18 = 0;
                  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar32].m_SubWorldIndex,
                                     ::::Npc[iVar32].m_RegionIndex,::::Npc[iVar32].m_MapX,
                                     ::::Npc[iVar32].m_MapY,::::Npc[iVar32].m_OffX,
                                     ::::Npc[iVar32].m_OffY,&local_18,&local_1c);
                  iVar32 = this->m_nPlayerIndex;
                  iVar33 = ::::Npc[::::Player[iVar32].m_nIndex].m_SubWorldIndex;
                  if ((iVar33 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar33)) {
                    iVar33 = 0;
                  }
                  else {
                    iVar33 = ::::SubWorld[iVar33].m_SubWorldID;
                  }
                  KSG_LogFile::printf_t
                            (&::::g_NewLogFile,
                             "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\tItemName[%s]ItemCreate:AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d)\tCount:%d\t"
                             ,::::Player[iVar32].m_AccountName,::::Player[iVar32].m_PlayerName,
                             ::::g_SubWorldSet.m_tmStruct.tm_year,
                             ::::g_SubWorldSet.m_tmStruct.tm_mon,
                             ::::g_SubWorldSet.m_tmStruct.tm_mday,
                             ::::g_SubWorldSet.m_tmStruct.tm_hour,
                             ::::g_SubWorldSet.m_tmStruct.tm_min,::::g_SubWorldSet.m_tmStruct.tm_sec
                             ,iVar33,(int)(((uint)(local_18 >> 0x1f) >> 0x1b) + local_18) >> 5,
                             (int)(((uint)(iVar20 >> 0x1f) >> 0x1b) + iVar20) >> 5,
                             (pKVar25->m_CommonAttrib).szItemName,iVar14,UVar15,iVar29,iVar13,
                             local_880,iVar12,iVar11,iVar10,iVar9,iVar8,iVar7,iVar6,iVar5,iVar26,
                             iVar30,(uint)bVar2,local_844);
                  KSG_LogFile::printf_t
                            (&::::g_NewLogFile,::::L_PLAYER_27,::::Player[nDestIdx].m_PlayerName,
                             ::::Npc[::::Player[nDestIdx].m_nIndex].Name);
                }
              }
LAB_080ce26b:
              pPVar24 = KItemList::GetNextItem(&::::Player[nDestIdx].m_ItemList);
            }
            if ((bVar16) && (local_8ac != (FILE *)0x0)) {
              sprintf(local_811,::::L_PLAYER_13,::::g_SubWorldSet.m_tmStruct.tm_mon,
                      ::::g_SubWorldSet.m_tmStruct.tm_mday,::::g_SubWorldSet.m_tmStruct.tm_hour,
                      ::::g_SubWorldSet.m_tmStruct.tm_min,::::g_SubWorldSet.m_tmStruct.tm_sec);
              sVar22 = strlen(local_811);
              fwrite(local_811,1,sVar22,local_8ac);
              fclose(local_8ac);
            }
LAB_080ce328:
            local_12 = 0x78;
            local_11 = 1;
            SendData(this,&local_12,2);
            SendData(::::Player + nDestIdx,&local_12,2);
            KPlayerMenuState::SetState(&this->m_cMenuState,this->m_nPlayerIndex,0,(char *)0x0,0,0);
            KPlayerMenuState::SetState
                      (&::::Player[nDestIdx].m_cMenuState,nDestIdx,0,(char *)0x0,0,0);
            KTrade::Release(&this->m_cTrade);
            KTrade::Release(&::::Player[nDestIdx].m_cTrade);
            nMoney = iVar34 - iVar3;
            sprintf(local_4e,"Logs/trade_%d%d%d.log",::::g_SubWorldSet.m_tmStruct.tm_year,
                    ::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday);
            sprintf(local_6e,::::L_PLAYER_14,::::g_SubWorldSet.m_tmStruct.tm_year,
                    ::::g_SubWorldSet.m_tmStruct.tm_mon,::::g_SubWorldSet.m_tmStruct.tm_mday,
                    ::::g_SubWorldSet.m_tmStruct.tm_hour,::::g_SubWorldSet.m_tmStruct.tm_min,
                    ::::g_SubWorldSet.m_tmStruct.tm_sec);
            if (::::g_GlobalSetting.m_nLogPlayerTradeMoneyType == 0) {
              if ((int)nMoney < 0x186a1) {
                if ((int)nMoney < -100000) {
                    /* Unresolved local var: FILE * fLog@[???] */
                  pFVar28 = fopen(local_4e,"a+b");
                  if (pFVar28 != (FILE *)0x0) {
                    /* Unresolved local var: char[255] buffer@[???]
                       Unresolved local var: char[80] szRoleAccName@[???]
                       Unresolved local var: char[80] szRoleAccName2@[???] */
                    sprintf(local_be,"%s(%s)",::::Player[nDestIdx].m_PlayerName,
                            ::::Player[nDestIdx].m_AccountName);
                    sprintf(local_10e,"%s(%s)",this->m_PlayerName,this->m_AccountName);
                    iVar29 = KItemList::GetMoneyAmount(this_00);
                    iVar30 = KItemList::GetMoneyAmount(&::::Player[nDestIdx].m_ItemList);
                    sprintf(local_20d,::::L_PLAYER_15,local_6e,local_be,iVar30,local_10e,iVar29,
                            -nMoney);
                    sVar22 = strlen(local_20d);
                    fwrite(local_20d,1,sVar22,pFVar28);
                    fclose(pFVar28);
                  }
                  ::::Player[nDestIdx].m_ulLastSaveTime = 0;
                }
              }
              else {
                    /* Unresolved local var: FILE * fLog@[???] */
                pFVar28 = fopen(local_4e,"a+b");
                if (pFVar28 != (FILE *)0x0) {
                    /* Unresolved local var: char[255] buffer@[???]
                       Unresolved local var: char[80] szRoleAccName@[???]
                       Unresolved local var: char[80] szRoleAccName2@[???] */
                  sprintf(local_10e,"%s(%s)",this->m_PlayerName,this->m_AccountName);
                  sprintf(local_be,"%s(%s)",::::Player[nDestIdx].m_PlayerName,
                          ::::Player[nDestIdx].m_AccountName);
                  iVar29 = KItemList::GetMoneyAmount(&::::Player[nDestIdx].m_ItemList);
                  iVar30 = KItemList::GetMoneyAmount(this_00);
                  sprintf(local_20d,::::L_PLAYER_15,local_6e,local_10e,iVar30,local_be,iVar29,nMoney
                         );
                  sVar22 = strlen(local_20d);
                  fwrite(local_20d,1,sVar22,pFVar28);
                  fclose(pFVar28);
                }
                this->m_ulLastSaveTime = 0;
              }
            }
            else if ((::::g_GlobalSetting.m_nLogPlayerTradeMoneyType == 2) ||
                    ((::::g_GlobalSetting.m_nLogPlayerTradeMoneyType == 3 &&
                     (::::g_GlobalSetting.m_nLogPlayerTradeMoneyNum <=
                      (int)((nMoney ^ (int)nMoney >> 0x1f) - ((int)nMoney >> 0x1f)))))) {
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
              iVar29 = ::::Player[this->m_nPlayerIndex].m_nIndex;
              local_18 = 0;
              KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar29].m_SubWorldIndex,
                                 ::::Npc[iVar29].m_RegionIndex,::::Npc[iVar29].m_MapX,
                                 ::::Npc[iVar29].m_MapY,::::Npc[iVar29].m_OffX,
                                 ::::Npc[iVar29].m_OffY,&local_1c,&local_18);
              iVar26 = local_18;
              iVar29 = ::::Player[this->m_nPlayerIndex].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
              local_18 = 0;
              KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar29].m_SubWorldIndex,
                                 ::::Npc[iVar29].m_RegionIndex,::::Npc[iVar29].m_MapX,
                                 ::::Npc[iVar29].m_MapY,::::Npc[iVar29].m_OffX,
                                 ::::Npc[iVar29].m_OffY,&local_18,&local_1c);
              iVar29 = this->m_nPlayerIndex;
              iVar30 = ::::Npc[::::Player[iVar29].m_nIndex].m_SubWorldIndex;
              if ((iVar30 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar30)) {
                iVar30 = 0;
              }
              else {
                iVar30 = ::::SubWorld[iVar30].m_SubWorldID;
              }
              KSG_LogFile::printf_t
                        (&::::g_NewLogFile,
                         "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\t\t\t",
                         ::::Player[iVar29].m_AccountName,::::Player[iVar29].m_PlayerName,
                         ::::g_SubWorldSet.m_tmStruct.tm_year,::::g_SubWorldSet.m_tmStruct.tm_mon,
                         ::::g_SubWorldSet.m_tmStruct.tm_mday,::::g_SubWorldSet.m_tmStruct.tm_hour,
                         ::::g_SubWorldSet.m_tmStruct.tm_min,::::g_SubWorldSet.m_tmStruct.tm_sec,
                         iVar30,(int)(((uint)(local_18 >> 0x1f) >> 0x1b) + local_18) >> 5,
                         (int)(((uint)(iVar26 >> 0x1f) >> 0x1b) + iVar26) >> 5);
              KSG_LogFile::printf_t
                        (&::::g_NewLogFile,::::L_PLAYER_26,::::Player[nDestIdx].m_AccountName,
                         ::::Player[nDestIdx].m_PlayerName,iVar3,iVar34);
            }
            if (iVar3 < iVar34) {
              Pay(this,nMoney);
              Earn(::::Player + nDestIdx,nMoney);
            }
            else {
              Earn(this,iVar3 - iVar34);
              Pay(::::Player + nDestIdx,iVar3 - iVar34);
            }
            iVar34 = 0;
            do {
              iVar29 = *(int *)((int)&(::::ItemSet.m_psBackItemInfo)->m_nIdx + iVar34);
              if (iVar29 == 0) break;
              KItemList::Remove(&::::Player[nDestIdx].m_ItemList,iVar29);
              iVar29 = iVar34 + 0x14;
              piVar31 = (int *)((int)&(::::ItemSet.m_psBackItemInfo)->m_nIdx + iVar34);
              KItemList::Add(this_00,*piVar31,3,piVar31[1],piVar31[2],0);
              iVar34 = iVar29;
            } while (iVar29 != 0x280);
            iVar34 = 0;
            do {
              iVar29 = *(int *)((int)&(::::ItemSet.m_psItemInfo)->m_nIdx + iVar34);
              if (iVar29 == 0) break;
              KItemList::Remove(this_00,iVar29);
              iVar29 = iVar34 + 0x14;
              piVar31 = (int *)((int)&(::::ItemSet.m_psItemInfo)->m_nIdx + iVar34);
              KItemList::Add(&::::Player[nDestIdx].m_ItemList,*piVar31,3,piVar31[1],piVar31[2],0);
              iVar34 = iVar29;
            } while (iVar29 != 0x280);
            KItemList::ClearRoom(this_00,2);
            KItemList::ClearRoom(this_00,4);
            KItemList::ClearRoom(&::::Player[nDestIdx].m_ItemList,2);
            KItemList::ClearRoom(&::::Player[nDestIdx].m_ItemList,4);
            KSaveAction::SetLastActionTime(&this->m_SaveAction,saveaction_trade,-1);
            KSaveAction::SetLastActionTime(&::::Player[nDestIdx].m_SaveAction,saveaction_trade,-1);
            return;
          }
                    /* Unresolved local var: SHOW_MSG_SYNC sMsg@[???] */
          pKVar18 = ::::Player;
          local_29 = (void *)0x0;
          local_2d = 4;
          local_2b = 0xb;
          ::::Player[nDestIdx].m_cTrade.m_nTradeState = 0;
          local_2e = 0x86;
                    /* try { // try from 080cf1a6 to 080cf1c7 has its CatchHandler @ 080cf1e3 */
          SendData(pKVar18 + nDestIdx,&local_2e,5);
          local_2b = 0xc;
          SendData(this,&local_2e,local_2d + 1);
          if (local_29 != (void *)0x0) {
            operator_delete__(local_29);
          }
          local_29 = (void *)0x0;
          goto LAB_080cddc2;
        }
      }
    }
LAB_080cdd91:
                    /* Unresolved local var: KPlayer * peer@[???]
                       Unresolved local var: int nSM1@[???]
                       Unresolved local var: int nSM2@[???]
                       Unresolved local var: int nDM1@[???]
                       Unresolved local var: int nDM2@[???]
                       Unresolved local var: int nSelfCanGet@[???]
                       Unresolved local var: int nDestCanGet@[???]
                       Unresolved local var: FILE * fTradeItemLog@[???]
                       Unresolved local var: BOOL bFileOpenFlag@[???]
                       Unresolved local var: char[1024] szBuffer@[???]
                       Unresolved local var: char[256] szItemCmd@[???]
                       Unresolved local var: PlayerItem * pItem@[???]
                       Unresolved local var: TRADE_DECISION_SYNC sSync@[???]
                       Unresolved local var: int nTradeMoney@[???]
                       Unresolved local var: char[32] szFile@[???]
                       Unresolved local var: char[32] szTime@[???]
                       Unresolved local var: int nPos@[???] */
    CancelTrade(this,nDestIdx);
    return;
  }
LAB_080cddc2:
  SyncTradeState(this);
  return;
}
