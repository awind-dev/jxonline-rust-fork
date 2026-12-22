/*
 * KBuySell
 * He thong NPC shop, mua ban (toan bo 30 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_0b55b3e597a057ed035a5c864f1ec4184a6c1acc19470db4c7d45e4f706e0bcc)
 * Functions: 30/30 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x081fb250  (  40 bytes)  KBuySell::GetGoods  [ok]
// 0x081fb280  (  67 bytes)  KBuySell::GetGoodsIndex  [ok]
// 0x081fb2d0  (  10 bytes)  KBuySell::OnlyForFileListChanged  [ok]
// 0x081fb2f0  ( 159 bytes)  KBuySell::WriteLog  [ok]
// 0x081fb390  ( 407 bytes)  KBuySell::WriteLog  [ok]
// 0x081fb530  (  46 bytes)  KBuySell::InitItemSaleLog  [ok]
// 0x081fb560  ( 277 bytes)  KBuySell::AddShop2Stores  [ok]
// 0x081fb680  ( 628 bytes)  KBuySell::OpenStores  [ok]
// 0x081fb900  ( 199 bytes)  KBuySell::CreateStores  [ok]
// 0x081fb9d0  ( 738 bytes)  KBuySell::BuyCallBack  [ok]
// 0x081fbcc0  (  45 bytes)  KBuySell::Init  [ok]
// 0x081fbcf0  (  96 bytes)  KBuySell::ItemBusinessShopName2ID  [ok]
// 0x081fbd50  (1644 bytes)  KBuySell::Sell  [ok]
// 0x081fc3c0  ( 680 bytes)  KBuySell::AddGoodsToPlayer  [ok]
// 0x081fc720  ( 506 bytes)  KBuySell::OpenItemBussinessSale  [ok]
// 0x081fc920  ( 359 bytes)  KBuySell::OpenSale  [ok]
// 0x081fca90  ( 571 bytes)  KBuySell::StoresChangeShop  [ok]
// 0x081fccd0  ( 327 bytes)  KBuySell::KBuySell  [ok]
// 0x081fcea0  ( 327 bytes)  KBuySell::KBuySell  [ok]
// 0x081fcff0  ( 488 bytes)  KBuySell::RemoveAllData  [ok]
// 0x081fd1e0  ( 134 bytes)  KBuySell::~KBuySell  [ok]
// 0x081fd270  ( 127 bytes)  KBuySell::~KBuySell  [ok]
// 0x081fd300  ( 127 bytes)  KBuySell::~KBuySell  [ok]
// 0x081fd380  (4056 bytes)  KBuySell::LoadDataFromFile  [ok]
// 0x081fe360  (  74 bytes)  KBuySell::OnFileChanged  [ok]
// 0x081fe3b0  (1434 bytes)  KBuySell::WriteLog  [ok]
// 0x081fe950  (2240 bytes)  KBuySell::Buy  [ok]
// 0x081ff210  (2917 bytes)  KBuySell::OnNotifyBuyItem  [ok]
// 0x081ffd80  (2789 bytes)  KBuySell::OnNotifyGoldCoinChangeResult  [ok]
// 0x08200870  (4191 bytes)  KBuySell::ExportGoodsInfo  [ok]

// ============================================================================
// KBuySell::GetGoods
// Address : 0x081fb250  |  Size: 40 bytes
// Symbol  : _ZN8KBuySell8GetGoodsEi
// ============================================================================
/* DWARF original prototype: KGoods * GetGoods(KBuySell * this, int nIndex) */

KGoods * __thiscall KBuySell::GetGoods(KBuySell *this,int nIndex)

{
  if (((nIndex < 0) || (this->m_MaxGoods <= nIndex)) || (this->m_Goods == (KGoods *)0x0)) {
    return (KGoods *)0x0;
  }
  return this->m_Goods + nIndex;
}

// ============================================================================
// KBuySell::GetGoodsIndex
// Address : 0x081fb280  |  Size: 67 bytes
// Symbol  : _ZN8KBuySell13GetGoodsIndexEii
// ============================================================================
/* DWARF original prototype: int GetGoodsIndex(KBuySell * this, int nShop, int nIndex) */

int __thiscall KBuySell::GetGoodsIndex(KBuySell *this,int nShop,int nIndex)

{
  int *piVar1;
  int iVar2;
  
  if ((((this->m_ShopGoods == (int **)0x0) || (nShop < 0)) || (this->m_Height <= nShop)) ||
     ((nIndex < 0 || (this->m_Width <= nIndex)))) {
    iVar2 = -1;
  }
  else {
    piVar1 = this->m_ShopGoods[nShop];
    iVar2 = -1;
    if (piVar1 != (int *)0x0) {
      iVar2 = piVar1[nIndex];
    }
  }
  return iVar2;
}

// ============================================================================
// KBuySell::OnlyForFileListChanged
// Address : 0x081fb2d0  |  Size: 10 bytes
// Symbol  : _ZN8KBuySell22OnlyForFileListChangedEv
// ============================================================================
/* DWARF original prototype: BOOL OnlyForFileListChanged(KBuySell * this) */

BOOL __thiscall KBuySell::OnlyForFileListChanged(KBuySell *this)

{
  return 1;
}

// ============================================================================
// KBuySell::WriteLog
// Address : 0x081fb2f0  |  Size: 159 bytes
// Symbol  : _ZN8KBuySell8WriteLogEiPc
// ============================================================================
/* DWARF original prototype: BOOL WriteLog(KBuySell * this, int nPlayerIndex, char * szMsg) */

BOOL __thiscall KBuySell::WriteLog(KBuySell *this,int nPlayerIndex,char *szMsg)

{
  BOOL BVar1;
  KSG_LogFile *this_00;
  
  if ((nPlayerIndex - 1U < 0x4af) && (szMsg != (char *)0x0)) {
    this_00 = &this->m_SaleLogFile;
    KSG_LogFile::puts(this_00,"[");
    KSG_LogFile::write_date_time(this_00);
    KSG_LogFile::puts(this_00,"] ");
    KSG_LogFile::printf((char *)this_00,"%s(%s) %s\r\n",::::Player[nPlayerIndex].m_AccountName,
                        ::::Player[nPlayerIndex].m_PlayerName);
    BVar1 = 1;
  }
  else {
    BVar1 = 0;
  }
  return BVar1;
}

// ============================================================================
// KBuySell::WriteLog
// Address : 0x081fb390  |  Size: 407 bytes
// Symbol  : _ZN8KBuySell8WriteLogEiP5KItemi12CurrencyTypeiNS_13SALE_BEHAVIOREi
// ============================================================================
/* DWARF original prototype: BOOL WriteLog(KBuySell * this, int nPlayerIndex, KItem * pItem, int
   nPrice, CurrencyType ctCurrencyType, int nShop, SALE_BEHAVIOR eSaleBehavior, BOOL bFoceWriting)
    */

BOOL __thiscall
KBuySell::WriteLog(KBuySell *this,int nPlayerIndex,KItem *pItem,int nPrice,
                  CurrencyType ctCurrencyType,int nShop,SALE_BEHAVIOR eSaleBehavior,
                  BOOL bFoceWriting)

{
  int iVar1;
  char *param5;
  KSG_LogFile *this_00;
  char *local_18;
  LPCSTR local_14;
  
                    /* Unresolved local var: char * szBehavior@[???]
                       Unresolved local var: LPCSTR szCurrencyType@[???] */
  if ((((pItem == (KItem *)0x0) || (nPlayerIndex < 0)) || (0x4af < nPlayerIndex)) ||
     (((bFoceWriting == 0 && (ctCurrencyType != CURRENCYTYPE_COIN)) &&
      ((ctCurrencyType != CURRENCYTYPE_GOLDCOIN &&
       ((ctCurrencyType != CURRENCYTYPE_GOLDCOIN_NEW &&
        (ctCurrencyType != CURRENCYTYPE_GOLDCOIN_SCORE)))))))) {
    return 0;
  }
  local_18 = "BUY";
  if ((eSaleBehavior != BUY) && (local_18 = "", eSaleBehavior == SELL)) {
    local_18 = "SEL";
  }
  if (ctCurrencyType < (CURRENCYTYPE_ARENA_CREDITS|CURRENCYTYPE_FUYUAN)) {
    local_14 = ::::cszCurrencyType[ctCurrencyType];
  }
  else {
    local_14 = ::::cszCurrencyType[0x11];
  }
  this_00 = &this->m_SaleLogFile;
  KSG_LogFile::puts(this_00,"[");
  KSG_LogFile::write_date_time(this_00);
  KSG_LogFile::puts(this_00,"] ");
                    /* Unresolved local var: int nCount@[???] */
  if (((pItem->m_CommonAttrib).bStack != 0) &&
     (param5 = (char *)pItem->m_nCurrentDur, 0 < (int)param5)) {
    iVar1 = pItem->m_nMaxDurability;
    if (iVar1 < 1) {
      iVar1 = 1;
    }
    if ((int)param5 <= iVar1) goto LAB_081fb48a;
  }
  param5 = &DAT_00000001;
LAB_081fb48a:
  KSG_LogFile::printf((char *)this_00,"%s(%s) %s %d %s(%d,%d,%d,%d,%d) %d(%s) at Shop[%d]\r\n",
                      ::::Player[nPlayerIndex].m_AccountName,::::Player[nPlayerIndex].m_PlayerName,
                      (int)local_18,param5,(int)(pItem->m_CommonAttrib).szItemName,
                      (pItem->m_CommonAttrib).nItemGenre,(pItem->m_CommonAttrib).nDetailType,
                      (pItem->m_CommonAttrib).nParticularType,(pItem->m_CommonAttrib).nSeries,
                      (pItem->m_CommonAttrib).nLevel,(char *)nPrice,(int)local_14);
  return 1;
}

// ============================================================================
// KBuySell::InitItemSaleLog
// Address : 0x081fb530  |  Size: 46 bytes
// Symbol  : _ZN8KBuySell15InitItemSaleLogEv
// ============================================================================
/* DWARF original prototype: BOOL InitItemSaleLog(KBuySell * this) */

BOOL __thiscall KBuySell::InitItemSaleLog(KBuySell *this)

{
  BOOL BVar1;
  
  BVar1 = KSG_LogFile::InitWithDate(&this->m_SaleLogFile,"Logs/KSG_TreasureItemSaleLog","log",1);
  return BVar1;
}

// ============================================================================
// KBuySell::AddShop2Stores
// Address : 0x081fb560  |  Size: 277 bytes
// Symbol  : _ZN8KBuySell14AddShop2StoresEiiPKc12CurrencyTypeiS1_i
// ============================================================================
/* DWARF original prototype: void AddShop2Stores(KBuySell * this, int nPlayerIdx, int nShop, char *
   szShopName, CurrencyType ctCurrencyType, int nScale, char * szCallBack, BOOL bDynamicShop) */

void __thiscall
KBuySell::AddShop2Stores
          (KBuySell *this,int nPlayerIdx,int nShop,char *szShopName,CurrencyType ctCurrencyType,
          int nScale,char *szCallBack,BOOL bDynamicShop)

{
  size_t sVar1;
  int iVar2;
  map<int,KGoods,std::less<int>,std::allocator<std::pair<const_int,_KGoods>_>_> *pmVar3;
  
  if (((nPlayerIdx - 1U < 0x4af) && (szShopName != (char *)0x0)) &&
     (sVar1 = strlen(szShopName), sVar1 < 0x20)) {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: anon_struct.dwarf_1264861 * pStoresInfo@[???] */
    iVar2 = 0;
    pmVar3 = &::::Player[nPlayerIdx].m_BuyInfo.m_MapDynamicSelItemInfo;
    do {
      if (((anon_struct_dwarf_49dab8 *)(pmVar3 + 1))->m_nBuyIdx < 0) {
        ((anon_struct_dwarf_49dab8 *)(pmVar3 + 1))->m_nBuyIdx = nShop;
        ((anon_struct_dwarf_49dab8 *)(pmVar3 + 1))->m_ctCurrencyType = ctCurrencyType;
        ((anon_struct_dwarf_49dab8 *)(pmVar3 + 1))->m_nScale = nScale;
        strcpy((char *)((int)(pmVar3 + 5) + 0x14),szShopName);
        *(BOOL *)((int)(pmVar3 + 7) + 4) = bDynamicShop;
        if (szCallBack == (char *)0x0) {
          return;
        }
        if (*szCallBack == '\0') {
          return;
        }
        sVar1 = strlen(szCallBack);
        if (sVar1 < 100) {
          ((anon_struct_dwarf_49dab8 *)(pmVar3 + 1))->m_dwCallBackScriptID =
               ::::Npc[::::Player[nPlayerIdx].m_nIndex].m_ActionScriptID;
          strcpy(((anon_struct_dwarf_49dab8 *)(pmVar3 + 1))->m_szCallBackFunc,szCallBack);
          return;
        }
        return;
      }
      iVar2 = iVar2 + 1;
      pmVar3 = (map<int,KGoods,std::less<int>,std::allocator<std::pair<const_int,_KGoods>_>_> *)
               ((int)(pmVar3 + 6) + 8);
    } while (iVar2 != 0xc);
  }
  return;
}

// ============================================================================
// KBuySell::OpenStores
// Address : 0x081fb680  |  Size: 628 bytes
// Symbol  : _ZN8KBuySell10OpenStoresEi
// ============================================================================
/* DWARF original prototype: void OpenStores(KBuySell * this, int nPlayerIdx) */

void __thiscall KBuySell::OpenStores(KBuySell *this,int nPlayerIdx)

{
  KNpc *pKVar1;
  KPlayer *pKVar2;
  KPlayer *pKVar3;
  int iVar4;
  int *piVar5;
  int iVar6;
  undefined4 *puVar7;
  undefined1 *local_270;
  undefined4 *local_26c;
  int i;
  undefined1 local_251;
  int local_250 [3];
  undefined1 uStack_241;
  undefined4 local_240 [140];
  
                    /* Unresolved local var: anon_struct.dwarf_1264861 * pFirstStoresInfo@[???]
                       Unresolved local var: SALE_STORES_SYNC sStoresSyn@[???] */
  pKVar2 = ::::Player;
  if (nPlayerIdx - 1U < 0x4af) {
    iVar6 = ::::Player[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_nBuyIdx;
    if (-1 < iVar6) {
      ::::Player[nPlayerIdx].m_BuyInfo.m_nBuyIdx = iVar6;
      pKVar3 = ::::Player;
      ::::Player[nPlayerIdx].m_BuyInfo.m_nScale =
           pKVar2[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_nScale;
      pKVar1 = ::::Npc;
      iVar6 = pKVar2[nPlayerIdx].m_nIndex;
      pKVar2[nPlayerIdx].m_BuyInfo.m_SubWorldID = ::::Npc[iVar6].m_SubWorldIndex;
      pKVar3[nPlayerIdx].m_BuyInfo.m_ctCurrencyType =
           pKVar2[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_ctCurrencyType;
      pKVar3[nPlayerIdx].m_BuyInfo.m_bDynamicShop =
           pKVar2[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_bDynamicShop;
      KSubWorld::Map2Mps(::::SubWorld + pKVar1[iVar6].m_SubWorldIndex,pKVar1[iVar6].m_RegionIndex,
                         pKVar1[iVar6].m_MapX,pKVar1[iVar6].m_MapY,pKVar1[iVar6].m_OffX,
                         pKVar1[iVar6].m_OffY,&pKVar2[nPlayerIdx].m_BuyInfo.m_nMpsX,
                         &pKVar2[nPlayerIdx].m_BuyInfo.m_nMpsY);
      iVar6 = 0x252d0;
      ::::Player[nPlayerIdx].m_BuyInfo.m_dwCallBackScriptID =
           pKVar2[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_dwCallBackScriptID;
      piVar5 = local_250;
      strcpy(::::Player[nPlayerIdx].m_BuyInfo.m_szCallBackFunc,
             pKVar2[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_szCallBackFunc);
      local_26c = local_240;
      local_270 = &uStack_241;
      local_251 = 0xd0;
      i = 0;
      do {
        iVar4 = *(int *)((int)::::Player[nPlayerIdx].m_ExtPointInfo.nExtPoint + iVar6 + -0x2c);
        if (iVar4 < 0) {
          *piVar5 = -1;
          piVar5[1] = 0;
          piVar5[2] = 100;
          piVar5[3] = 0;
          puVar7 = local_26c;
          for (iVar4 = 8; iVar4 != 0; iVar4 = iVar4 + -1) {
            *puVar7 = 0;
            puVar7 = puVar7 + 1;
          }
        }
        else {
                    /* Unresolved local var: anon_struct.dwarf_1264861 * pStoresInfo@[???] */
          *piVar5 = iVar4;
          piVar5[1] = *(int *)((int)::::Player[nPlayerIdx].m_ExtPointInfo.nExtPoint + iVar6 + -0x28)
          ;
          piVar5[2] = *(int *)((int)::::Player[nPlayerIdx].m_ExtPointInfo.nExtPoint + iVar6 + -0x24)
          ;
          piVar5[3] = *(int *)(::::Player[nPlayerIdx].m_szMateName + iVar6 + 0x1c);
          strcpy(local_270 + 1,::::Player[nPlayerIdx].m_szMateName + iVar6 + -4);
        }
        i = i + 1;
        iVar6 = iVar6 + 0x98;
        local_270 = local_270 + 0x30;
        piVar5 = piVar5 + 0xc;
        local_26c = local_26c + 0xc;
      } while (i != 0xc);
      KPlayer::SendData(::::Player + nPlayerIdx,&local_251,0x241);
      KNpc::SendCommand(::::Npc + ::::Player[nPlayerIdx].m_nIndex,do_stand,0,0,0);
    }
  }
  return;
}

// ============================================================================
// KBuySell::CreateStores
// Address : 0x081fb900  |  Size: 199 bytes
// Symbol  : _ZN8KBuySell12CreateStoresEi
// ============================================================================
/* DWARF original prototype: void CreateStores(KBuySell * this, int nPlayerIdx) */

void __thiscall KBuySell::CreateStores(KBuySell *this,int nPlayerIdx)

{
  KPlayer *pKVar1;
  int iVar2;
  int iVar3;
  char *pcVar4;
  int i;
  
  if (nPlayerIdx - 1U < 0x4af) {
    i = 0;
    iVar3 = 0;
    do {
      pKVar1 = ::::Player;
      pcVar4 = ::::Player[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_szCallBackFunc +
               iVar3 + -0x10;
      pcVar4[0] = -1;
      pcVar4[1] = -1;
      pcVar4[2] = -1;
      pcVar4[3] = -1;
      pcVar4 = pKVar1[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_szCallBackFunc + iVar3 + -0xc;
      pcVar4[0] = '\0';
      pcVar4[1] = '\0';
      pcVar4[2] = '\0';
      pcVar4[3] = '\0';
      pcVar4 = pKVar1[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_szCallBackFunc + iVar3 + -8;
      pcVar4[0] = 'd';
      pcVar4[1] = '\0';
      pcVar4[2] = '\0';
      pcVar4[3] = '\0';
      pcVar4 = pKVar1[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_szShopName + iVar3 + 0x20;
      pcVar4[0] = '\0';
      pcVar4[1] = '\0';
      pcVar4[2] = '\0';
      pcVar4[3] = '\0';
      pcVar4 = pKVar1[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_szCallBackFunc + iVar3 + -4;
      pcVar4[0] = '\0';
      pcVar4[1] = '\0';
      pcVar4[2] = '\0';
      pcVar4[3] = '\0';
      memset(::::Player[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_szCallBackFunc + iVar3,0,100)
      ;
      pcVar4 = ::::Player[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[0].m_szShopName + iVar3;
      for (iVar2 = 8; iVar2 != 0; iVar2 = iVar2 + -1) {
        pcVar4[0] = '\0';
        pcVar4[1] = '\0';
        pcVar4[2] = '\0';
        pcVar4[3] = '\0';
        pcVar4 = pcVar4 + 4;
      }
      iVar3 = iVar3 + 0x98;
      i = i + 1;
    } while (i != 0xc);
  }
  return;
}

// ============================================================================
// KBuySell::BuyCallBack
// Address : 0x081fb9d0  |  Size: 738 bytes
// Symbol  : _ZN8KBuySell11BuyCallBackEiii
// ============================================================================
/* DWARF original prototype: BOOL BuyCallBack(KBuySell * this, int nPlayerIdx, int nItemIdx, int
   nPrice) */

BOOL __thiscall KBuySell::BuyCallBack(KBuySell *this,int nPlayerIdx,int nItemIdx,int nPrice)

{
  DWORD dwScriptId;
  KLuaScript *this_00;
  int iVar1;
  uint *puVar2;
  uint *puVar3;
  uint uVar4;
  uint uVar5;
  BOOL BVar6;
  double dVar7;
  BOOL local_144;
  uint local_12c;
  char local_128 [251];
  char local_2d [21];
  int nTopIndex;
  
                    /* Unresolved local var: BOOL bResult@[???]
                       Unresolved local var: int nNpc@[???]
                       Unresolved local var: KLuaScript * pScript@[???] */
  BVar6 = 1;
  dwScriptId = ::::Player[nPlayerIdx].m_BuyInfo.m_dwCallBackScriptID;
  if (dwScriptId != 0) {
    iVar1 = ::::Player[nPlayerIdx].m_nIndex;
    BVar6 = 0;
    this_00 = g_GetScript(dwScriptId);
    if (this_00 != (KLuaScript *)0x0) {
                    /* Unresolved local var: char[255] szFun@[???]
                       Unresolved local var: char[21] szGetResult@[???] */
      ::::Npc[iVar1].m_ActionScriptID = ::::Player[nPlayerIdx].m_BuyInfo.m_dwCallBackScriptID;
      lua_pushnumber(this_00->m_LuaState,(double)nPlayerIdx);
      KLuaScript::SetGlobalName(this_00,"PlayerIndex");
      lua_pushnumber(this_00->m_LuaState,(double)::::Player[nPlayerIdx].m_dwID);
      KLuaScript::SetGlobalName(this_00,"PlayerId");
      lua_pushnumber(this_00->m_LuaState,(double)::::Npc[iVar1].m_SubWorldIndex);
      KLuaScript::SetGlobalName(this_00,"SubWorld");
      nTopIndex = 0;
      KLuaScript::SafeCallBegin(this_00,&nTopIndex);
      builtin_strncpy(local_2d,"sale_callback_result",0x15);
      builtin_strncpy(local_128,"_callback_result=",0x11);
      local_12c._0_1_ = 's';
      local_12c._1_1_ = 'a';
      local_12c._2_1_ = 'l';
      local_12c._3_1_ = 'e';
      sprintf(local_128 + 0x11,::::Player[nPlayerIdx].m_BuyInfo.m_szCallBackFunc);
      puVar3 = &local_12c;
      do {
        puVar2 = puVar3;
        puVar3 = puVar2 + 1;
        uVar4 = *puVar2 + 0xfefefeff & ~*puVar2;
        uVar5 = uVar4 & 0x80808080;
      } while (uVar5 == 0);
      if ((uVar4 & 0x8080) == 0) {
        uVar5 = uVar5 >> 0x10;
        puVar3 = (uint *)((int)puVar2 + 6);
      }
      local_144 = 0;
      BVar6 = KLuaScript::LoadBuffer
                        (this_00,(PBYTE)&local_12c,
                         (int)puVar3 +
                         ((-3 - (uint)CARRY1((byte)uVar5,(byte)uVar5)) - (int)&local_12c),
                         (LPCSTR)0x0);
      if (BVar6 != 0) {
        BVar6 = KLuaScript::ExecuteCode(this_00);
        local_144 = 0;
        if (BVar6 != 0) {
          KLuaScript::GetGlobalName(this_00,local_2d);
          iVar1 = lua_gettop(this_00->m_LuaState);
          dVar7 = lua_tonumber(this_00->m_LuaState,iVar1);
          local_144 = (BOOL)(longlong)ROUND(dVar7);
        }
      }
      KLuaScript::SafeCallEnd(this_00,nTopIndex);
      return local_144;
    }
  }
  return BVar6;
}

// ============================================================================
// KBuySell::Init
// Address : 0x081fbcc0  |  Size: 45 bytes
// Symbol  : _ZN8KBuySell4InitEv
// ============================================================================
/* DWARF original prototype: BOOL Init(KBuySell * this) */

BOOL __thiscall KBuySell::Init(KBuySell *this)

{
  InitItemSaleLog(this);
  gAdviseMemFileNotify((LPCSTR)0x0,(IKMemFileNotify *)this);
  return 1;
}

// ============================================================================
// KBuySell::ItemBusinessShopName2ID
// Address : 0x081fbcf0  |  Size: 96 bytes
// Symbol  : _ZN8KBuySell23ItemBusinessShopName2IDEPc
// ============================================================================
int KBuySell::ItemBusinessShopName2ID(char *szShopName)

{
  int nRow;
  int nShopId;
  
                    /* Unresolved local var: int nSaleRow@[???] */
  nShopId = 0;
  if (szShopName != (char *)0x0) {
    nShopId = 0;
    nRow = KTabFile::FindRow(&ms_ItemBusinessShopSetting,szShopName,1);
    if (0 < nRow) {
      KTabFile::GetInteger(&ms_ItemBusinessShopSetting,nRow,2,0,&nShopId);
    }
  }
  return nShopId;
}

// ============================================================================
// KBuySell::Sell
// Address : 0x081fbd50  |  Size: 1644 bytes
// Symbol  : _ZN8KBuySell4SellEiii
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: BOOL Sell(KBuySell * this, int nPlayerIdx, int nBuy, int nIdx) */

BOOL __thiscall KBuySell::Sell(KBuySell *this,int nPlayerIdx,int nBuy,int nIdx)

{
  byte bVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  int iVar11;
  int iVar12;
  int iVar13;
  UINT UVar14;
  int iVar15;
  int iVar16;
  size_t nSentenceLength;
  int iVar17;
  BOOL BVar18;
  int iVar19;
  KItem *pKVar20;
  int iVar21;
  int local_34;
  int local_30;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nMoney@[???] */
  if (((0x4ae < nPlayerIdx - 1U) || (nIdx < 1)) || (::::g_GlobalSetting.m_nMaxItemCount <= nIdx)) {
                    /* Unresolved local var: BYTE byFinished@[???] */
    return 0;
  }
  pKVar20 = ::::Item + nIdx;
  if (nPlayerIdx != pKVar20->m_nBelong) {
    return 0;
  }
  if (::::Npc[::::Player[nPlayerIdx].m_nIndex].m_FightMode != 0) {
    return 0;
  }
  if ((((pKVar20->m_CommonAttrib).nItemGenre == 4) || (pKVar20->m_nBindState != 0)) ||
     ((pKVar20->m_forbitProp).bForbitSell != '\0')) {
    nSentenceLength = strlen(::::MSG_BUYSELL_CANNOT_SELL);
    KPlayerChat::SendSystemInfo
              (1,nPlayerIdx,::::G_PLAYER_13,::::MSG_BUYSELL_CANNOT_SELL,nSentenceLength);
    local_18._0_1_ = 0x8e;
    KPlayer::SendData(::::Player + nPlayerIdx,&local_18,1);
    return 0;
  }
  iVar2 = ::::Player[nPlayerIdx].m_BuyInfo.m_nBuyIdx;
  if (iVar2 != nBuy) {
    g_DebugLog(::::L_BuySell_0,::::Npc[::::Player[nPlayerIdx].m_nIndex].Name);
    return 0;
  }
  iVar17 = KItem::GetPrice(pKVar20);
  iVar17 = (int)(((uint)(iVar17 >> 0x1f) >> 0x1e) + iVar17) >> 2;
  KPlayer::Earn(::::Player + nPlayerIdx,iVar17);
  if (::::g_GlobalSetting.m_nLogNpcTradeSellType == 0) {
    if (9999 < iVar17) {
      KSG_LogFile::printf_t
                (&::::g_MoneyLogFile,::::L_BuySell_1,::::Player[nPlayerIdx].m_PlayerName,
                 ::::Player[nPlayerIdx].m_AccountName,::::g_SubWorldSet.m_nLoopRate,
                 ::::Item[nIdx].m_CommonAttrib.szItemName,iVar17);
      WriteLog(this,nPlayerIdx,::::Item + nIdx,iVar17,CURRENCYTYPE_MONEY,iVar2 + 1,SELL,1);
    }
    goto LAB_081fbf4c;
  }
  if ((::::g_GlobalSetting.m_nLogNpcTradeSellType != 2) &&
     ((::::g_GlobalSetting.m_nLogNpcTradeSellType != 3 ||
      (iVar17 < ::::g_GlobalSetting.m_nLogNpcTradeSellMoney)))) goto LAB_081fbf4c;
                    /* Unresolved local var: int nDefQuality@[???]
                       Unresolved local var: int nDefDetailType@[???] */
  pKVar20 = ::::Item + nIdx;
  iVar3 = (pKVar20->m_CommonAttrib).nItemQuality;
  if (iVar3 == 1) {
    local_34 = (pKVar20->m_CommonAttrib).nRecordIndex;
  }
  else {
    local_34 = (pKVar20->m_CommonAttrib).nDetailType;
  }
                    /* Unresolved local var: int nCount@[???] */
  if (((pKVar20->m_CommonAttrib).bStack == 0) || (local_30 = pKVar20->m_nCurrentDur, local_30 < 1))
  {
LAB_081fbff1:
    local_30 = 1;
  }
  else {
    iVar19 = pKVar20->m_nMaxDurability;
    if (iVar19 < 1) {
      iVar19 = 1;
    }
    if (iVar19 < local_30) goto LAB_081fbff1;
  }
  bVar1 = pKVar20->m_arybtExParam[0];
  iVar19 = (pKVar20->m_GeneratorParam).nGeneratorLevel[5];
  iVar4 = (pKVar20->m_GeneratorParam).nGeneratorLevel[4];
  iVar5 = (pKVar20->m_GeneratorParam).nGeneratorLevel[3];
  iVar6 = (pKVar20->m_GeneratorParam).nGeneratorLevel[2];
  iVar7 = (pKVar20->m_GeneratorParam).nGeneratorLevel[1];
  iVar8 = (pKVar20->m_GeneratorParam).nGeneratorLevel[0];
  iVar9 = (pKVar20->m_GeneratorParam).nLuck;
  iVar10 = (pKVar20->m_CommonAttrib).nSeries;
  iVar11 = (pKVar20->m_CommonAttrib).nLevel;
  iVar12 = (pKVar20->m_CommonAttrib).nParticularType;
  iVar13 = (pKVar20->m_CommonAttrib).nItemGenre;
  UVar14 = (pKVar20->m_GeneratorParam).uRandomSeed;
  iVar15 = (pKVar20->m_GeneratorParam).nVersion;
  iVar21 = ::::Player[nPlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
  local_14 = 0;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar21].m_SubWorldIndex,::::Npc[iVar21].m_RegionIndex,
                     ::::Npc[iVar21].m_MapX,::::Npc[iVar21].m_MapY,::::Npc[iVar21].m_OffX,
                     ::::Npc[iVar21].m_OffY,&local_18,&local_14);
  iVar16 = local_14;
  iVar21 = ::::Player[nPlayerIdx].m_nIndex;
                    /* Unresolved local var: int nXpos@[???]
                       Unresolved local var: int nYpos@[???] */
  local_14 = 0;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar21].m_SubWorldIndex,::::Npc[iVar21].m_RegionIndex,
                     ::::Npc[iVar21].m_MapX,::::Npc[iVar21].m_MapY,::::Npc[iVar21].m_OffX,
                     ::::Npc[iVar21].m_OffY,&local_14,&local_18);
  iVar21 = ::::Npc[::::Player[nPlayerIdx].m_nIndex].m_SubWorldIndex;
  if ((iVar21 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar21)) {
    iVar21 = 0;
  }
  else {
    iVar21 = ::::SubWorld[iVar21].m_SubWorldID;
  }
  KSG_LogFile::printf_t
            (&::::g_NewLogFile,
             "%s\t%s\t%04d-%02d-%02d %02d:%02d:%02d\tNewWorld(%d, %d, %d)\tItemName[%s]ItemCreate:AddItemEx(%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d)\tCount:%d\t"
             ,::::Player[nPlayerIdx].m_AccountName,::::Player[nPlayerIdx].m_PlayerName,
             ::::g_SubWorldSet.m_tmStruct.tm_year,::::g_SubWorldSet.m_tmStruct.tm_mon,
             ::::g_SubWorldSet.m_tmStruct.tm_mday,::::g_SubWorldSet.m_tmStruct.tm_hour,
             ::::g_SubWorldSet.m_tmStruct.tm_min,::::g_SubWorldSet.m_tmStruct.tm_sec,iVar21,
             (int)(((uint)(local_14 >> 0x1f) >> 0x1b) + local_14) >> 5,
             (int)(((uint)(iVar16 >> 0x1f) >> 0x1b) + iVar16) >> 5,
             (pKVar20->m_CommonAttrib).szItemName,iVar15,UVar14,iVar3,iVar13,local_34,iVar12,iVar11,
             iVar10,iVar9,iVar8,iVar7,iVar6,iVar5,iVar4,iVar19,(uint)bVar1,local_30);
  KSG_LogFile::printf_t(&::::g_NewLogFile,::::L_BuySell_3,iVar17);
  WriteLog(this,nPlayerIdx,::::Item + nIdx,iVar17,CURRENCYTYPE_MONEY,iVar2 + 1,SELL,1);
LAB_081fbf4c:
  BVar18 = KItemList::Remove(&::::Player[nPlayerIdx].m_ItemList,nIdx);
  if (BVar18 == 0) {
    KPlayer::Pay(::::Player + nPlayerIdx,iVar17);
    return 0;
  }
  KPlayer::FormatCallNotReturn
            (::::Player + nPlayerIdx,"\\script\\second_hand_store\\second_hand_gs.lua",
             "SecondHandStore_Agent:Sell","d",nIdx);
  KItemSet::Remove(&::::ItemSet,nIdx,nPlayerIdx,enumItemCMode_RealConsume_Start,1);
  return 1;
}

// ============================================================================
// KBuySell::AddGoodsToPlayer
// Address : 0x081fc3c0  |  Size: 680 bytes
// Symbol  : _ZN8KBuySell16AddGoodsToPlayerEiP6KGoods12CurrencyTypeixiii
// ============================================================================
/* WARNING: Enum "anon_enum.dwarf_26142e": Some values do not have unique names */
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */
/* DWARF original prototype: int AddGoodsToPlayer(KBuySell * this, int nPlayerIdx, KGoods * pGoods,
   CurrencyType eCurrencyType, int nPrice, INT64 nItemGUID, int nPlace, int nX, int nY) */

int __thiscall
KBuySell::AddGoodsToPlayer
          (KBuySell *this,int nPlayerIdx,KGoods *pGoods,CurrencyType eCurrencyType,int nPrice,
          INT64 nItemGUID,int nPlace,int nX,int nY)

{
  KItem *pKVar1;
  int nIdx;
  int iVar2;
  DWORD DVar3;
  UINT UVar4;
  time_t tVar5;
  IItemEnv local_424;
  KPlayer *local_420;
  CurrencyType local_1c;
  anon_enum_dwarf_12610a9 op_ret;
  
                    /* Unresolved local var: KPlayer * pPlayer@[???]
                       Unresolved local var: KItemEnvBuySell itemEnv@[???]
                       Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: DWORD dwExpiredTime@[???]
                       Unresolved local var: DWORD dwUsedTime@[???] */
  if (0x4ae < nPlayerIdx - 1U) {
    return 0;
  }
  if (pGoods == (KGoods *)0x0) {
    return 0;
  }
  op_ret = ret_normal;
  local_424._vptr_IItemEnv = (_func_int_varargs **)&PTR_GetEnvMsg_082633c8;
  local_420 = ::::Player + nPlayerIdx;
  local_1c = eCurrencyType;
  nIdx = KItemSet::Add(&::::ItemSet,&pGoods->super_KItem,-1,op_none,&op_ret,&local_424);
  if (nIdx < 1) {
    return 0;
  }
                    /* Unresolved local var: DWORD dwExpireTime@[???] */
  iVar2 = (pGoods->m_PromotionData).nExpiredData;
  if (iVar2 < 0x47868c01) {
    if (0 < iVar2) {
                    /* Unresolved local var: DWORD dwCurTime@[???] */
      iVar2 = 0;
      if (::::g_ServerTime.m_dwServerStartTime != 0) {
        tVar5 = time((time_t *)0x0);
        iVar2 = tVar5 + ::::g_ServerTime.m_nLocalTimeDelta;
      }
      DVar3 = iVar2 + (pGoods->m_PromotionData).nExpiredData;
      goto LAB_081fc4a5;
    }
    if (iVar2 == 0) {
      DVar3 = 0;
      goto LAB_081fc4b7;
    }
                    /* Unresolved local var: DWORD dwCurTime@[???] */
    DVar3 = 0xffffffff;
    if (::::g_ServerTime.m_dwServerStartTime != 0) {
      tVar5 = time((time_t *)0x0);
      DVar3 = (tVar5 + ::::g_ServerTime.m_nLocalTimeDelta) - 1;
      goto LAB_081fc4a5;
    }
  }
  else {
    DVar3 = IntString2Time(iVar2 / 0x3c,0);
LAB_081fc4a5:
    if (DVar3 == 0) goto LAB_081fc4b7;
  }
                    /* Unresolved local var: DWORD dwCurTime@[???] */
  if ((::::g_ServerTime.m_dwServerStartTime != 0) &&
     (tVar5 = time((time_t *)0x0), DVar3 < (uint)(tVar5 + ::::g_ServerTime.m_nLocalTimeDelta))) {
    return 0;
  }
LAB_081fc4b7:
  pKVar1 = ::::Item;
  ::::Item[nIdx].m_wCurrencyType = (undefined2)eCurrencyType;
  pKVar1[nIdx].m_dwExpiredTime = DVar3;
  pKVar1[nIdx].m_wComeFromPlace = (WORD)nPlace;
  DVar3 = (pGoods->m_PromotionData).nMaxUsedTime;
  if (DVar3 != 0) {
    pKVar1[nIdx].m_dwLeftUsageTime = DVar3;
  }
  *(undefined4 *)&pKVar1[nIdx].m_nItemGUID = (undefined4)nItemGUID;
  *(undefined4 *)((int)&pKVar1[nIdx].m_nItemGUID + 4) = nItemGUID._4_4_;
  pKVar1[nIdx].m_nGoodsPrice = nPrice;
  pKVar1 = ::::Item;
  UVar4 = g_GetRandomSeed();
  pKVar1[nIdx].m_GeneratorParam.uRandomSeed = UVar4;
  g_Random(1);
  DVar3 = time((time_t *)0x0);
  ::::Item[nIdx].m_dwGenTime = DVar3;
  iVar2 = KItemList::Add(&::::Player[nPlayerIdx].m_ItemList,nIdx,nPlace,nX,nY,0);
  if (iVar2 < 1) {
    KItemSet::Remove(&::::ItemSet,nIdx,0,enumItemCMode_Normal,1);
    return 0;
  }
  return nIdx;
}

// ============================================================================
// KBuySell::OpenItemBussinessSale
// Address : 0x081fc720  |  Size: 506 bytes
// Symbol  : _ZN8KBuySell21OpenItemBussinessSaleEii12CurrencyTypeiPKc
// ============================================================================
/* DWARF original prototype: void OpenItemBussinessSale(KBuySell * this, int nPlayerIdx, int nShop,
   CurrencyType ctCurrencyType, int nScale, char * szShopName) */

void __thiscall
KBuySell::OpenItemBussinessSale
          (KBuySell *this,int nPlayerIdx,int nShop,CurrencyType ctCurrencyType,int nScale,
          char *szShopName)

{
  int iVar1;
  DWORD DVar2;
  KNpc *pKVar3;
  KNpc *pKVar4;
  KPlayer *pKVar5;
  BOOL BVar6;
  undefined1 local_3a4;
  ushort local_3a3;
  undefined1 local_3a1;
  undefined1 local_3a0;
  undefined1 local_39f;
  undefined1 local_39e;
  undefined1 local_39d;
  undefined4 local_398;
  undefined1 local_394;
  int local_393;
  int local_38f;
  CurrencyType local_38b;
  char local_37f [879];
  
                    /* Unresolved local var: PLAYER_SCRIPTACTION_SYNC UiInfo@[???]
                       Unresolved local var: SALE_ITEMBUSSINESS * pSaleSync@[???] */
  pKVar5 = ::::Player;
  if ((-1 < nShop) && (nPlayerIdx - 1U < 0x4af)) {
    ::::Player[nPlayerIdx].m_BuyInfo.m_nScale = nScale;
    pKVar3 = ::::Npc;
    iVar1 = pKVar5[nPlayerIdx].m_nIndex;
    pKVar5[nPlayerIdx].m_BuyInfo.m_nBuyIdx = nShop;
    pKVar5[nPlayerIdx].m_BuyInfo.m_dwCallBackScriptID = 0;
    pKVar4 = ::::Npc;
    DVar2 = pKVar3[iVar1].m_SubWorldIndex;
    pKVar5[nPlayerIdx].m_BuyInfo.m_bDynamicShop = 0;
    pKVar5[nPlayerIdx].m_BuyInfo.m_SubWorldID = DVar2;
    pKVar5[nPlayerIdx].m_BuyInfo.m_ctCurrencyType = ctCurrencyType;
    KSubWorld::Map2Mps(::::SubWorld + pKVar4[iVar1].m_SubWorldIndex,pKVar4[iVar1].m_RegionIndex,
                       pKVar4[iVar1].m_MapX,pKVar4[iVar1].m_MapY,pKVar4[iVar1].m_OffX,
                       pKVar4[iVar1].m_OffY,&pKVar5[nPlayerIdx].m_BuyInfo.m_nMpsX,
                       &pKVar5[nPlayerIdx].m_BuyInfo.m_nMpsY);
    BVar6 = KPlayer::ExecuteScript
                      (::::Player + nPlayerIdx,"\\script\\shop\\shop_checkmap.lua","main",1,"d",
                       nShop);
                    /* Unresolved local var: int nReturn@[???] */
    if ((BVar6 == 0) || (::::Player[nPlayerIdx].m_nScriptResult != 0)) {
      local_3a4 = 99;
      local_3a0 = 0x14;
      local_38f = nScale;
      local_39f = 0;
      local_3a1 = 0;
      local_398 = 0x35;
      local_39d = 1;
      local_39e = 1;
      local_394 = 0x84;
      local_393 = nShop;
      local_38b = ctCurrencyType;
      if (szShopName == (char *)0x0) {
        builtin_strncpy(local_37f,"SHOP",5);
      }
      else {
        strcpy(local_37f,szShopName);
      }
      local_3a3 = (short)local_398 + 0xf;
      KPlayer::SendData(::::Player + nPlayerIdx,&local_3a4,local_3a3 + 1);
    }
  }
  return;
}

// ============================================================================
// KBuySell::OpenSale
// Address : 0x081fc920  |  Size: 359 bytes
// Symbol  : _ZN8KBuySell8OpenSaleEii12CurrencyTypeiPKc
// ============================================================================
/* DWARF original prototype: void OpenSale(KBuySell * this, int nPlayerIdx, int nShop, CurrencyType
   ctCurrencyType, int nScale, char * szCallBack) */

void __thiscall
KBuySell::OpenSale(KBuySell *this,int nPlayerIdx,int nShop,CurrencyType ctCurrencyType,int nScale,
                  char *szCallBack)

{
  int iVar1;
  DWORD DVar2;
  size_t sVar3;
  KPlayer *this_00;
  KNpc *this_01;
  undefined1 local_1d;
  int local_1c;
  int local_18;
  CurrencyType local_14;
  
                    /* Unresolved local var: KPlayer * pPlayer@[???]
                       Unresolved local var: KNpc * pNpc@[???]
                       Unresolved local var: SALE_BOX_SYNC saleSync@[???] */
  if (0x4ae < nPlayerIdx - 1U) {
    return;
  }
  this_00 = ::::Player + nPlayerIdx;
  iVar1 = this_00->m_nIndex;
  (this_00->m_BuyInfo).m_nBuyIdx = nShop;
  this_01 = ::::Npc + iVar1;
  (this_00->m_BuyInfo).m_nScale = nScale;
  DVar2 = this_01->m_SubWorldIndex;
  (this_00->m_BuyInfo).m_bDynamicShop = 0;
  (this_00->m_BuyInfo).m_SubWorldID = DVar2;
  (this_00->m_BuyInfo).m_ctCurrencyType = ctCurrencyType;
  if ((szCallBack == (char *)0x0) || (sVar3 = strlen(szCallBack), 99 < sVar3)) {
    (this_00->m_BuyInfo).m_dwCallBackScriptID = 0;
  }
  else {
    (this_00->m_BuyInfo).m_dwCallBackScriptID = this_01->m_ActionScriptID;
    strcpy((this_00->m_BuyInfo).m_szCallBackFunc,szCallBack);
  }
  KSubWorld::Map2Mps(::::SubWorld + this_01->m_SubWorldIndex,this_01->m_RegionIndex,this_01->m_MapX,
                     this_01->m_MapY,this_01->m_OffX,this_01->m_OffY,&(this_00->m_BuyInfo).m_nMpsX,
                     &(this_00->m_BuyInfo).m_nMpsY);
  local_1d = 0x84;
  local_1c = nShop;
  local_18 = nScale;
  local_14 = ctCurrencyType;
  KPlayer::SendData(this_00,&local_1d,0xd);
  KNpc::SendCommand(this_01,do_stand,0,0,0);
  return;
}

// ============================================================================
// KBuySell::StoresChangeShop
// Address : 0x081fca90  |  Size: 571 bytes
// Symbol  : _ZN8KBuySell16StoresChangeShopEii
// ============================================================================
/* DWARF original prototype: void StoresChangeShop(KBuySell * this, int nPlayerIdx, int
   nNewShopIndex) */

void __thiscall KBuySell::StoresChangeShop(KBuySell *this,int nPlayerIdx,int nNewShopIndex)

{
  DWORD DVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  CurrencyType CVar5;
  KPlayer *pKVar6;
  KPlayer *pKVar7;
  KPlayer *pKVar8;
  KPlayer *pKVar9;
  KPlayer *pKVar10;
  int iVar11;
  map<int,KGoods,std::less<int>,std::allocator<std::pair<const_int,_KGoods>_>_> *pmVar12;
  int iVar13;
  anon_struct_dwarf_1264861 *pNewShopInfo;
  int nNowMapY;
  int nNowMapX;
  
                    /* Unresolved local var: int nCurSubworld@[???]
                       Unresolved local var: int nCurMapX@[???]
                       Unresolved local var: int nCurMapY@[???]
                       Unresolved local var: int nCurBuyIdx@[???]
                       Unresolved local var: int nCurScale@[???]
                       Unresolved local var: CurrencyType ctCurCurrencyType@[???]
                       Unresolved local var: BOOL bDynamicShop@[???]
                       Unresolved local var: DWORD dwCurCallBackScriptID@[???]
                       Unresolved local var: char * pszCurCallBackFunc@[???]
                       Unresolved local var: int nCurShopIndex@[???] */
  pKVar8 = ::::Player;
  if ((nPlayerIdx - 1U < 0x4af) && ((uint)nNewShopIndex < 0xc)) {
    pKVar6 = ::::Player + nPlayerIdx;
    if (-1 < ::::Player[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[nNewShopIndex].m_nBuyIdx) {
      DVar1 = ::::Player[nPlayerIdx].m_BuyInfo.m_SubWorldID;
      iVar2 = ::::Player[nPlayerIdx].m_BuyInfo.m_nMpsX;
      iVar3 = ::::Player[nPlayerIdx].m_BuyInfo.m_nMpsY;
      iVar4 = ::::Player[nPlayerIdx].m_nIndex;
      nNowMapX = 0;
      nNowMapY = 0;
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar4].m_SubWorldIndex,::::Npc[iVar4].m_RegionIndex,
                         ::::Npc[iVar4].m_MapX,::::Npc[iVar4].m_MapY,::::Npc[iVar4].m_OffX,
                         ::::Npc[iVar4].m_OffY,&nNowMapX,&nNowMapY);
      pKVar9 = ::::Player;
      if (((nNowMapX == iVar2) && (nNowMapY == iVar3)) &&
         (::::Npc[::::Player[nPlayerIdx].m_nIndex].m_SubWorldIndex == DVar1)) {
        iVar13 = 0;
        iVar2 = ::::Player[nPlayerIdx].m_BuyInfo.m_nBuyIdx;
        iVar3 = ::::Player[nPlayerIdx].m_BuyInfo.m_nScale;
        CVar5 = ::::Player[nPlayerIdx].m_BuyInfo.m_ctCurrencyType;
        pmVar12 = &::::Player[nPlayerIdx].m_BuyInfo.m_MapDynamicSelItemInfo;
        iVar4 = ::::Player[nPlayerIdx].m_BuyInfo.m_bDynamicShop;
        DVar1 = ::::Player[nPlayerIdx].m_BuyInfo.m_dwCallBackScriptID;
        pKVar7 = ::::Player + nPlayerIdx;
        do {
                    /* Unresolved local var: anon_struct.dwarf_1264861 * pStoresInfo@[???] */
          if ((((((anon_struct_dwarf_49dab8 *)(pmVar12 + 1))->m_nBuyIdx == iVar2) &&
               (((anon_struct_dwarf_49dab8 *)(pmVar12 + 1))->m_nScale == iVar3)) &&
              ((((anon_struct_dwarf_49dab8 *)(pmVar12 + 1))->m_ctCurrencyType == CVar5 &&
               ((*(BOOL *)((int)(pmVar12 + 7) + 4) == iVar4 &&
                (((anon_struct_dwarf_49dab8 *)(pmVar12 + 1))->m_dwCallBackScriptID == DVar1)))))) &&
             (iVar11 = strcmp((pKVar7->m_BuyInfo).m_szCallBackFunc,
                              ((anon_struct_dwarf_49dab8 *)(pmVar12 + 1))->m_szCallBackFunc),
             pKVar10 = ::::Player, iVar11 == 0)) {
            if (iVar13 < 0) {
              return;
            }
            if (iVar13 == nNewShopIndex) {
              return;
            }
            pKVar9[nPlayerIdx].m_BuyInfo.m_nBuyIdx =
                 (pKVar6->m_BuyInfo).m_sPlayerStoresInfo[nNewShopIndex].m_nBuyIdx;
            pKVar10[nPlayerIdx].m_BuyInfo.m_nScale =
                 pKVar8[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[nNewShopIndex].m_nScale;
            pKVar10[nPlayerIdx].m_BuyInfo.m_ctCurrencyType =
                 pKVar8[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[nNewShopIndex].m_ctCurrencyType;
            pKVar10[nPlayerIdx].m_BuyInfo.m_bDynamicShop =
                 pKVar8[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[nNewShopIndex].m_bDynamicShop;
            pKVar10[nPlayerIdx].m_BuyInfo.m_dwCallBackScriptID =
                 pKVar8[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[nNewShopIndex].
                 m_dwCallBackScriptID;
            strcpy(pKVar10[nPlayerIdx].m_BuyInfo.m_szCallBackFunc,
                   pKVar8[nPlayerIdx].m_BuyInfo.m_sPlayerStoresInfo[nNewShopIndex].m_szCallBackFunc)
            ;
            return;
          }
                    /* Unresolved local var: int i@[???] */
          iVar13 = iVar13 + 1;
          pmVar12 = (map<int,KGoods,std::less<int>,std::allocator<std::pair<const_int,_KGoods>_>_> *
                    )((int)(pmVar12 + 6) + 8);
        } while (iVar13 != 0xc);
      }
    }
  }
  return;
}

// ============================================================================
// KBuySell::KBuySell
// Address : 0x081fccd0  |  Size: 327 bytes
// Symbol  : _ZN8KBuySellC1Ev
// ============================================================================
/* DWARF original prototype: void KBuySell(KBuySell * this) */

void __thiscall KBuySell::KBuySell(KBuySell *this)

{
  _Rb_tree_node_base *p_Var1;
  
  p_Var1 = &(this->m_mapGoodsName)._M_t._M_impl._M_header;
  (this->m_mapGoodsName)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapGoodsName)._M_t._M_impl._M_header._M_right = p_Var1;
  (this->super_KMemFileNotifyHelper).m_dwFileListGUID = 1;
  (this->super_KMemFileNotifyHelper).m_dwVerifyCode = 0;
  (this->super_KMemFileNotifyHelper).super_IKMemFileNotify._vptr_IKMemFileNotify =
       (_func_int_varargs **)&PTR_OnFileChanged_08263358;
  (this->m_mapGoodsName)._M_t._M_impl._M_node_count = 0;
  (this->m_mapGoodsName)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapGoodsName)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
                    /* try { // try from 081fcd25 to 081fcd29 has its CatchHandler @ 081fcdf4 */
  KSG_LogFile::KSG_LogFile(&this->m_SaleLogFile,(LPCSTR)0x0);
  this->m_Goods = (KGoods *)0x0;
  this->m_ShopGoods = (int **)0x0;
  this->m_Width = 0;
  this->m_Height = 0;
  this->m_MaxGoods = 0;
  this->m_arySaleLogItem = (KItem *)0x0;
  this->m_nSaleLogItemCount = 0;
  ::::cszCurrencyType[0] = "";
  ::::cszCurrencyType[1] = "MONEY";
  ::::cszCurrencyType[2] = "FUYUAN";
  ::::cszCurrencyType[3] = "COIN";
  ::::cszCurrencyType[4] = "SCORE";
  ::::cszCurrencyType[5] = "GOLDCOIN";
  ::::cszCurrencyType[9] = "GOLDCOIN";
  ::::cszCurrencyType[10] = "CONTRIBUTION";
  ::::cszCurrencyType[0xb] = "HONOUR";
  ::::cszCurrencyType[0xc] = "GOLDCOINSCORE";
  ::::cszCurrencyType[0xe] = "REFINING";
  ::::cszCurrencyType[0xd] = "RESPECT";
  ::::cszCurrencyType[0x10] = "ARENA_CREDITS";
  ::::cszCurrencyType[0x11] = "UNKNOWN CURRENCY";
  return;
}

// ============================================================================
// KBuySell::KBuySell
// Address : 0x081fcea0  |  Size: 327 bytes
// Symbol  : _ZN8KBuySellC2Ev
// ============================================================================
/* DWARF original prototype: void KBuySell(KBuySell * this) */

void __thiscall KBuySell::KBuySell(KBuySell *this)

{
  _Rb_tree_node_base *p_Var1;
  
  p_Var1 = &(this->m_mapGoodsName)._M_t._M_impl._M_header;
  (this->m_mapGoodsName)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapGoodsName)._M_t._M_impl._M_header._M_right = p_Var1;
  (this->super_KMemFileNotifyHelper).m_dwFileListGUID = 1;
  (this->super_KMemFileNotifyHelper).m_dwVerifyCode = 0;
  (this->super_KMemFileNotifyHelper).super_IKMemFileNotify._vptr_IKMemFileNotify =
       (_func_int_varargs **)&PTR_OnFileChanged_08263358;
  (this->m_mapGoodsName)._M_t._M_impl._M_node_count = 0;
  (this->m_mapGoodsName)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapGoodsName)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
                    /* try { // try from 081fcef5 to 081fcef9 has its CatchHandler @ 081fcfc4 */
  KSG_LogFile::KSG_LogFile(&this->m_SaleLogFile,(LPCSTR)0x0);
  this->m_Goods = (KGoods *)0x0;
  this->m_ShopGoods = (int **)0x0;
  this->m_Width = 0;
  this->m_Height = 0;
  this->m_MaxGoods = 0;
  this->m_arySaleLogItem = (KItem *)0x0;
  this->m_nSaleLogItemCount = 0;
  ::::cszCurrencyType[0] = "";
  ::::cszCurrencyType[1] = "MONEY";
  ::::cszCurrencyType[2] = "FUYUAN";
  ::::cszCurrencyType[3] = "COIN";
  ::::cszCurrencyType[4] = "SCORE";
  ::::cszCurrencyType[5] = "GOLDCOIN";
  ::::cszCurrencyType[9] = "GOLDCOIN";
  ::::cszCurrencyType[10] = "CONTRIBUTION";
  ::::cszCurrencyType[0xb] = "HONOUR";
  ::::cszCurrencyType[0xc] = "GOLDCOINSCORE";
  ::::cszCurrencyType[0xe] = "REFINING";
  ::::cszCurrencyType[0xd] = "RESPECT";
  ::::cszCurrencyType[0x10] = "ARENA_CREDITS";
  ::::cszCurrencyType[0x11] = "UNKNOWN CURRENCY";
  return;
}

// ============================================================================
// KBuySell::RemoveAllData
// Address : 0x081fcff0  |  Size: 488 bytes
// Symbol  : _ZN8KBuySell13RemoveAllDataEv
// ============================================================================
/* DWARF original prototype: BOOL RemoveAllData(KBuySell * this) */

BOOL __thiscall KBuySell::RemoveAllData(KBuySell *this)

{
  char *pcVar1;
  KGoods *pKVar2;
  int **ppiVar3;
  KItem *pKVar4;
  KGoods *this_00;
  KGoods *pKVar5;
  KItem *this_01;
  allocator *paVar6;
  int iVar7;
  undefined1 *in_stack_ffffffc8;
  undefined1 local_13 [2];
  undefined1 local_11;
  
  pKVar2 = this->m_Goods;
  if (pKVar2 != (KGoods *)0x0) {
    pKVar5 = pKVar2 + (int)pKVar2[-1].m_strGoodsFullName._M_dataplus._M_p;
    if (pKVar2 != pKVar2 + (int)pKVar2[-1].m_strGoodsFullName._M_dataplus._M_p) {
      do {
        this_00 = pKVar5 + -1;
                    /* Unresolved local var: void * __p@[???] */
        pcVar1 = pKVar5[-1].m_strGoodsFullName._M_dataplus._M_p;
        paVar6 = (allocator *)(pcVar1 + -0xc);
        if (paVar6 != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
          in_stack_ffffffc8 = (undefined1 *)0xffffffff;
                    /* try { // try from 081fd138 to 081fd13c has its CatchHandler @ 081fd188 */
          iVar7 = __gnu_cxx::__exchange_and_add((int *)(pcVar1 + -4),-1);
          if (iVar7 < 1) {
            in_stack_ffffffc8 = local_13;
            std::string::_Rep::_M_destroy(paVar6);
          }
        }
        pcVar1 = pKVar5[-1].m_strGoodsName._M_dataplus._M_p;
        paVar6 = (allocator *)(pcVar1 + -0xc);
        if (paVar6 != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
          in_stack_ffffffc8 = (undefined1 *)0xffffffff;
                    /* try { // try from 081fd167 to 081fd16b has its CatchHandler @ 081fd1ab */
          iVar7 = __gnu_cxx::__exchange_and_add((int *)(pcVar1 + -4),-1);
          if (iVar7 < 1) {
            in_stack_ffffffc8 = &local_11;
            std::string::_Rep::_M_destroy(paVar6);
          }
        }
        KItem::~KItem(&this_00->super_KItem,(int)in_stack_ffffffc8);
        pKVar2 = this->m_Goods;
        pKVar5 = this_00;
      } while (pKVar2 != this_00);
    }
    operator_delete__(&pKVar2[-1].m_strGoodsFullName);
    this->m_Goods = (KGoods *)0x0;
  }
  ppiVar3 = this->m_ShopGoods;
  if (ppiVar3 == (int **)0x0) goto LAB_081fd0bc;
                    /* Unresolved local var: int i@[???] */
  if (this->m_Height < 1) {
LAB_081fd0aa:
    operator_delete__(ppiVar3);
  }
  else {
    iVar7 = 0;
    do {
      if (ppiVar3[iVar7] != (int *)0x0) {
        operator_delete(ppiVar3[iVar7]);
        ppiVar3 = this->m_ShopGoods;
        ppiVar3[iVar7] = (int *)0x0;
      }
      iVar7 = iVar7 + 1;
    } while (iVar7 < this->m_Height);
    if (ppiVar3 != (int **)0x0) goto LAB_081fd0aa;
  }
  this->m_ShopGoods = (int **)0x0;
LAB_081fd0bc:
  pKVar4 = this->m_arySaleLogItem;
  this->m_Width = 0;
  this->m_Height = 0;
  this->m_MaxGoods = 0;
  if (pKVar4 != (KItem *)0x0) {
    this_01 = pKVar4 + pKVar4[-1].m_forbitProp.nMaxWrapCount;
    if (pKVar4 != this_01) {
      do {
        this_01 = this_01 + -1;
        KItem::~KItem(this_01,(int)in_stack_ffffffc8);
        pKVar4 = this->m_arySaleLogItem;
      } while (pKVar4 != this_01);
    }
    operator_delete__(&pKVar4[-1].m_forbitProp.nMaxWrapCount);
    this->m_arySaleLogItem = (KItem *)0x0;
  }
  return 1;
}

// ============================================================================
// KBuySell::~KBuySell
// Address : 0x081fd1e0  |  Size: 134 bytes
// Symbol  : _ZN8KBuySellD0Ev
// ============================================================================
/* DWARF original prototype: void ~KBuySell(KBuySell * this, int __in_chrg) */

void __thiscall KBuySell::~KBuySell(KBuySell *this,int __in_chrg)

{
  int in_stack_ffffffe8;
  
  (this->super_KMemFileNotifyHelper).super_IKMemFileNotify._vptr_IKMemFileNotify =
       (_func_int_varargs **)&PTR_OnFileChanged_08263358;
                    /* try { // try from 081fd1f8 to 081fd1fc has its CatchHandler @ 081fd231 */
  RemoveAllData(this);
                    /* try { // try from 081fd203 to 081fd207 has its CatchHandler @ 081fd262 */
  KSG_LogFile::~KSG_LogFile(&this->m_SaleLogFile,in_stack_ffffffe8);
                    /* try { // try from 081fd215 to 081fd219 has its CatchHandler @ 081fd25e */
  std::
  _Rb_tree<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>,std::_Select1st<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>,std::less<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::allocator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>_>
  ::_M_erase(&(this->m_mapGoodsName)._M_t,
             (_Rb_tree_node<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>
              *)(this->m_mapGoodsName)._M_t._M_impl._M_header._M_parent);
  (this->super_KMemFileNotifyHelper).super_IKMemFileNotify._vptr_IKMemFileNotify =
       (_func_int_varargs **)&PTR_OnFileChanged_082633f8;
  operator_delete(this);
  return;
}

// ============================================================================
// KBuySell::~KBuySell
// Address : 0x081fd270  |  Size: 127 bytes
// Symbol  : _ZN8KBuySellD1Ev
// ============================================================================
/* DWARF original prototype: void ~KBuySell(KBuySell * this, int __in_chrg) */

void __thiscall KBuySell::~KBuySell(KBuySell *this,int __in_chrg)

{
  int in_stack_ffffffe8;
  
  (this->super_KMemFileNotifyHelper).super_IKMemFileNotify._vptr_IKMemFileNotify =
       (_func_int_varargs **)&PTR_OnFileChanged_08263358;
                    /* try { // try from 081fd288 to 081fd28c has its CatchHandler @ 081fd2ba */
  RemoveAllData(this);
                    /* try { // try from 081fd293 to 081fd297 has its CatchHandler @ 081fd2eb */
  KSG_LogFile::~KSG_LogFile(&this->m_SaleLogFile,in_stack_ffffffe8);
                    /* try { // try from 081fd2a5 to 081fd2a9 has its CatchHandler @ 081fd2e7 */
  std::
  _Rb_tree<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>,std::_Select1st<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>,std::less<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::allocator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>_>
  ::_M_erase(&(this->m_mapGoodsName)._M_t,
             (_Rb_tree_node<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>
              *)(this->m_mapGoodsName)._M_t._M_impl._M_header._M_parent);
  (this->super_KMemFileNotifyHelper).super_IKMemFileNotify._vptr_IKMemFileNotify =
       (_func_int_varargs **)&PTR_OnFileChanged_082633f8;
  return;
}

// ============================================================================
// KBuySell::~KBuySell
// Address : 0x081fd300  |  Size: 127 bytes
// Symbol  : _ZN8KBuySellD2Ev
// ============================================================================
/* DWARF original prototype: void ~KBuySell(KBuySell * this, int __in_chrg) */

void __thiscall KBuySell::~KBuySell(KBuySell *this,int __in_chrg)

{
  int in_stack_ffffffe8;
  
  (this->super_KMemFileNotifyHelper).super_IKMemFileNotify._vptr_IKMemFileNotify =
       (_func_int_varargs **)&PTR_OnFileChanged_08263358;
                    /* try { // try from 081fd318 to 081fd31c has its CatchHandler @ 081fd34a */
  RemoveAllData(this);
                    /* try { // try from 081fd323 to 081fd327 has its CatchHandler @ 081fd37b */
  KSG_LogFile::~KSG_LogFile(&this->m_SaleLogFile,in_stack_ffffffe8);
                    /* try { // try from 081fd335 to 081fd339 has its CatchHandler @ 081fd377 */
  std::
  _Rb_tree<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>,std::_Select1st<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>,std::less<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::allocator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>_>
  ::_M_erase(&(this->m_mapGoodsName)._M_t,
             (_Rb_tree_node<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>
              *)(this->m_mapGoodsName)._M_t._M_impl._M_header._M_parent);
  (this->super_KMemFileNotifyHelper).super_IKMemFileNotify._vptr_IKMemFileNotify =
       (_func_int_varargs **)&PTR_OnFileChanged_082633f8;
  return;
}

// ============================================================================
// KBuySell::LoadDataFromFile
// Address : 0x081fd380  |  Size: 4056 bytes
// Symbol  : _ZN8KBuySell16LoadDataFromFileEv
// ============================================================================
/* DWARF original prototype: BOOL LoadDataFromFile(KBuySell * this) */

BOOL __thiscall KBuySell::LoadDataFromFile(KBuySell *this)

{
  _Rb_tree_node_base *p_Var1;
  uint uVar2;
  int iVar3;
  _Rb_tree_iterator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>
  __position;
  BOOL BVar4;
  int *piVar5;
  uint *puVar6;
  int **ppiVar7;
  KItemGenerator *this_00;
  KGoods *pKVar8;
  uint uVar9;
  uint *puVar10;
  uint uVar11;
  int iVar12;
  ulong param3;
  allocator *paVar13;
  KGoods *this_01;
  char *pcVar14;
  byte *pbVar15;
  int iVar16;
  byte *pbVar17;
  bool bVar18;
  bool bVar19;
  char *pcVar20;
  map<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,int,std::less<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::allocator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>_>
  *this_02;
  uint param4;
  uint param6;
  _Rb_tree_node_base *local_204;
  int local_200;
  _Rb_tree_node_base *local_1f4;
  int local_1f0;
  _Rb_tree_iterator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>
  local_1e8;
  _Rb_tree_iterator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>
  local_1e4 [3];
  uint local_1d8 [64];
  undefined1 local_d5;
  KTabFile local_d4;
  KTabFile local_b4;
  uint local_94;
  int local_90;
  uint local_8c;
  uint local_88;
  int local_84 [2];
  pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,int> local_7c;
  uint local_74;
  uint local_70;
  int local_6c;
  uint local_68;
  int local_64;
  int local_60;
  int local_5c;
  int local_58;
  int local_54;
  int local_50;
  int local_4c;
  uint local_48;
  uint local_44;
  int local_40;
  int local_3c;
  uint local_38;
  uint local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  byte *local_1c;
  allocator local_18 [4];
  undefined1 local_14 [2];
  undefined1 local_12 [2];
  
                    /* Unresolved local var: KTabFile GoodsFile@[???]
                       Unresolved local var: KTabFile BuySellFile@[???]
                       Unresolved local var: int nHeight@[???]
                       Unresolved local var: int nWidth@[???]
                       Unresolved local var: BOOL bOK@[???]
                       Unresolved local var: anon_struct.dwarf_1268018 ItemGenerator@[???]
                       Unresolved local var: KItemGenerator * curItemGen@[???] */
  KTabFile::KTabFile(&local_b4);
                    /* try { // try from 081fd3a3 to 081fd3a7 has its CatchHandler @ 081fe2fa */
  KTabFile::KTabFile(&local_d4);
                    /* try { // try from 081fd3b7 to 081fd3e9 has its CatchHandler @ 081fe179 */
  BVar4 = KTabFile::Load(&ms_ItemBusinessShopSetting,"\\settings\\shop\\type.txt");
  if (BVar4 == 0) {
    printf("ItemBusinessShop Settings File Is Not Loaded!-> %s\n","\\settings\\shop\\type.txt");
  }
  pcVar20 = "\\settings\\buysell.txt";
  BVar4 = KTabFile::Load(&local_d4,"\\settings\\buysell.txt");
  if (BVar4 != 0) {
    pcVar20 = "\\settings\\goods.txt";
                    /* try { // try from 081fd427 to 081fd461 has its CatchHandler @ 081fe179 */
    BVar4 = KTabFile::Load(&local_b4,"\\settings\\goods.txt");
    if (((BVar4 != 0) &&
        (p_Var1 = (_Rb_tree_node_base *)(local_b4.m_Height + -1), local_b4.m_Width != 0)) &&
       (p_Var1 != (_Rb_tree_node_base *)0x0)) {
      piVar5 = operator_new__((int)p_Var1 * 900 + 4);
      pKVar8 = (KGoods *)(piVar5 + 1);
      *piVar5 = (int)p_Var1;
      if (local_b4.m_Height != 1) {
        iVar12 = local_b4.m_Height + -3;
        this_01 = pKVar8;
        do {
                    /* try { // try from 081fd49b to 081fd49f has its CatchHandler @ 081fe22d */
          KGoods::KGoods(this_01);
          this_01 = this_01 + 1;
          iVar12 = iVar12 + -1;
        } while (iVar12 != -2);
      }
      this->m_Goods = pKVar8;
      if (pKVar8 != (KGoods *)0x0) {
                    /* Unresolved local var: int k@[???] */
        this_00 = ::::g_pItemGen + ::::g_SubWorldSet.m_nGameVersion;
        if (0 < (int)p_Var1) {
          local_204 = (_Rb_tree_node_base *)0x0;
          local_1f0 = 0;
          do {
                    /* Unresolved local var: int nRow@[???]
                       Unresolved local var: int nQuality@[???]
                       Unresolved local var: int nGoodsPrice_Money@[???]
                       Unresolved local var: int nGoodsPrice_FuYuan@[???]
                       Unresolved local var: int nCurrentPrice@[???]
                       Unresolved local var: int nGoodsPrice_Score@[???]
                       Unresolved local var: int nGoodsPrice_OrginCoin@[???]
                       Unresolved local var: int nGoodsPromotionBeginDate@[???]
                       Unresolved local var: int nGoodsPromotionEndDate@[???]
                       Unresolved local var: int nGoodsPrice_GoldCoinScore@[???]
                       Unresolved local var: int nRetScore_GoldCoin@[???]
                       Unresolved local var: int nGoodsSaleBeginDate@[???]
                       Unresolved local var: int nGoodsSaleEndDate@[???]
                       Unresolved local var: int nGoodsPrice_OrginGoldCoin@[???]
                       Unresolved local var: int nGoodsPrice_Contribution@[???]
                       Unresolved local var: int nGoodsPrice_Honour@[???]
                       Unresolved local var: BOOL bSaleLogRequired@[???]
                       Unresolved local var: int nGoodsExpiredTime@[???]
                       Unresolved local var: int nGoodsUsedTime@[???]
                       Unresolved local var: int nGoodsConsumeType@[???]
                       Unresolved local var: int nCol@[???]
                       Unresolved local var: int nUniPriceType@[???]
                       Unresolved local var: int nUniPriceAmount@[???]
                       Unresolved local var: TPromotionSaleDate * pPromotionData@[???] */
            pbVar15 = (byte *)((int)&local_204->_M_color + 2);
                    /* try { // try from 081fd530 to 081fd94d has its CatchHandler @ 081fe179 */
            KTabFile::GetInteger(&local_b4,(int)pbVar15,1,-1,(int *)&local_94);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,2,-1,&local_90);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,3,-1,(int *)&local_8c);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,4,-1,(int *)&local_88);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,5,-1,local_84);
            iVar12 = (int)(local_94 & 0xf0) >> 4;
            if ((iVar12 == 1) || (iVar12 == 4)) {
              local_90 = local_90 + -1;
            }
            uVar11 = local_8c;
            param6 = local_88;
            KItemGenerator::Gen_Item
                      (this_00,(KItem *)((this->m_Goods->super_KItem).m_CommonAttrib.szItemName +
                                        local_1f0 + -0x2c),local_94 & 0xf,
                       (int)(local_94 & 0xf0) >> 4,local_90,local_8c,local_88,local_84[0],(int *)0x0
                       ,0,1);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,6,-1,&local_20);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,7,-1,&local_24);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,8,-1,&local_30);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,9,-1,&local_2c);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,10,-1,&local_4c);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0xb,-1,&local_50);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0xc,-1,&local_54);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0xd,-1,&local_3c);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0xe,-1,&local_40);
            local_68 = 0;
            local_6c = 0;
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0xf,0,(int *)&local_68);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x10,-1,&local_6c);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x11,0,&local_58);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x12,-1,&local_28);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x13,0,(int *)&local_34);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x14,0,(int *)&local_38);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x15,0,(int *)&local_44);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x16,0,(int *)&local_48);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x17,0,&local_5c);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x18,0,&local_60);
            KTabFile::GetInteger(&local_b4,(int)pbVar15,0x19,0,&local_64);
            if ((int)local_68 < 1) {
              pKVar8 = this->m_Goods;
              iVar12 = local_20;
              if (local_20 < 0) {
                iVar12 = 1000000000;
              }
              *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 4) = iVar12;
              iVar12 = local_24;
              if (local_24 < 0) {
                iVar12 = 1000000000;
              }
              *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 8) = iVar12;
              iVar12 = local_2c;
              if (local_2c < 0) {
                iVar12 = 1000000000;
              }
              *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x10) = iVar12;
              iVar12 = local_50;
              if (local_50 < 0) {
                iVar12 = 1000000000;
              }
              *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x28) = iVar12;
              iVar12 = local_54;
              if (local_54 < 0) {
                iVar12 = 1000000000;
              }
              *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x2c) = iVar12;
              iVar12 = local_3c;
              if (local_3c < 0) {
                iVar12 = 1000000000;
              }
              *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x30) = iVar12;
              *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x50) = local_30;
              *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x54) = local_4c;
            }
            else {
              pKVar8 = this->m_Goods;
              if (local_68 < 0x11) {
                *(uint *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x44) = local_68;
                if (local_6c < 0) {
                  *(undefined4 *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x48) = 1000000000;
                }
                else {
                  *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x48) = local_6c;
                }
              }
            }
            *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x4c) = local_28;
            pcVar14 = (this->m_Goods->super_KItem).m_CommonAttrib.szItemName + local_1f0 + -0x2c;
            *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x58) = local_40;
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
            puVar6 = (uint *)(pcVar14 + 0x37c);
            *(int *)((int)pKVar8->m_pnPriceList + local_1f0 + 0x5c) = local_58;
            *(uint *)(pcVar14 + 0x2e0) = local_34;
            *(uint *)(pcVar14 + 0x2e4) = local_38;
            *(uint *)(pcVar14 + 0x2d8) = local_44;
            *(uint *)(pcVar14 + 0x2dc) = local_48;
            *(int *)((int)(pKVar8->m_dwSaleStats + -1) + local_1f0 + 4) = local_64;
            *(int *)(pcVar14 + 0x2e8) = local_5c * 0x3c;
            *(int *)(pcVar14 + 0x2ec) = local_60 * 0x3c;
            pcVar20 = *(char **)(pcVar14 + 0x37c);
            if (*(int *)(pcVar20 + -0xc) == 0) {
              uVar9 = *(uint *)(pcVar14 + 0x2e8);
              if ((int)uVar9 < 0x47868c01) {
                param3 = uVar9 / 0xe10;
              }
              else {
                param3 = uVar9 / 0x3c;
              }
              uVar9 = *(uint *)(pcVar14 + 0x2ec);
              uVar2 = *(uint *)(pcVar14 + 4);
              if ((uVar2 == 1) && (*(uint *)pcVar14 == 0)) {
                param4 = *(uint *)(pcVar14 + 0x80);
                snprintf((char *)local_1d8,0x103,"[%d-%d",0x10,param4);
              }
              else if (*(uint *)pcVar14 == 0) {
                uVar11 = *(uint *)(pcVar14 + 0xc);
                param4 = *(uint *)(pcVar14 + 8);
                snprintf((char *)local_1d8,0x103,"[%d-%d-%d",(uVar2 & 0xff) << 4,param4,uVar11);
              }
              else {
                param6 = *(uint *)(pcVar14 + 0x24);
                uVar11 = *(uint *)(pcVar14 + 0xc);
                param4 = *(uint *)(pcVar14 + 8);
                snprintf((char *)local_1d8,0x103,"[%d-%d-%d-%d",
                         (uVar2 & 0xff) * 0x10 + (*(uint *)pcVar14 & 0xff),param4,uVar11,param6);
              }
              puVar10 = local_1d8;
              do {
                uVar2 = *puVar10;
                puVar10 = puVar10 + 1;
              } while ((uVar2 + 0xfefefeff & ~uVar2 & 0x80808080) == 0);
                    /* try { // try from 081fdacd to 081fdbd7 has its CatchHandler @ 081fe179 */
              std::string::assign((char *)puVar6,(uint)local_1d8);
              uVar9 = uVar9 / 0xe10;
              if (param3 == 0) {
                if (uVar9 == 0) {
                  snprintf((char *)local_1d8,0x103,"]%s",pcVar14 + 0x2c,param4,uVar11,param6);
                }
                else {
                  snprintf((char *)local_1d8,0x103,"U%lu]%s",uVar9,pcVar14 + 0x2c);
                }
              }
              else if (uVar9 == 0) {
                if ((int)*(uint *)(pcVar14 + 0x2e8) < 0x47868c01) {
                  snprintf((char *)local_1d8,0x103,"E%lu]%s",param3,pcVar14 + 0x2c);
                }
                else {
                  snprintf((char *)local_1d8,0x103,"ED%lu]%s",param3,pcVar14 + 0x2c,uVar11,param6);
                }
              }
              else if ((int)*(uint *)(pcVar14 + 0x2e8) < 0x47868c01) {
                snprintf((char *)local_1d8,0x103,"E%luU%lu]%s",param3,uVar9,pcVar14 + 0x2c);
              }
              else {
                snprintf((char *)local_1d8,0x103,"ED%luU%lu]%s",param3,uVar9,pcVar14 + 0x2c,param6);
              }
              local_d5 = 0;
              puVar10 = local_1d8;
              do {
                uVar11 = *puVar10;
                puVar10 = puVar10 + 1;
              } while ((uVar11 + 0xfefefeff & ~uVar11 & 0x80808080) == 0);
              std::string::append((char *)puVar6,(uint)local_1d8);
              std::string::assign((string *)(pcVar14 + 0x380));
              if (0x1f < *(uint *)(*puVar6 - 0xc)) {
                if (-1 < *(int *)(*puVar6 - 4)) {
                    /* try { // try from 081fe060 to 081fe064 has its CatchHandler @ 081fe179 */
                  std::string::_M_leak_hard();
                }
                *(undefined1 *)(*puVar6 + 0x1f) = 0;
              }
              pcVar20 = (char *)*puVar6;
            }
            std::string::string((string *)&local_1c,pcVar20,local_18);
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>
                       __i@[???] */
            this_02 = &this->m_mapGoodsName;
            pcVar20 = (char *)this_02;
            std::
            _Rb_tree<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>,std::_Select1st<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>,std::less<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::allocator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>_>
            ::lower_bound(local_1e4,&this_02->_M_t,
                          (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          &local_1c);
            __position._M_node = local_1e4[0]._M_node;
            if (&(this->m_mapGoodsName)._M_t._M_impl._M_header == local_1e4[0]._M_node) {
LAB_081fdc75:
                    /* try { // try from 081fdc82 to 081fdc86 has its CatchHandler @ 081fe1f3 */
              std::string::string((string *)&local_7c,(string *)&local_1c);
              local_7c.second = 0;
                    /* try { // try from 081fdcaf to 081fdcb3 has its CatchHandler @ 081fe1a9 */
              std::
              _Rb_tree<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>,std::_Select1st<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>,std::less<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::allocator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_int>_>_>
              ::insert_unique(&local_1e8,&this_02->_M_t,__position,&local_7c);
              local_1f4 = local_1e8._M_node;
                    /* Unresolved local var: void * __p@[???] */
              paVar13 = (allocator *)((int)local_7c.first._M_dataplus._M_p + -0xc);
              pcVar20 = (char *)this_02;
              if (paVar13 != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
                pcVar20 = (char *)0xffffffff;
                    /* try { // try from 081fe14c to 081fe150 has its CatchHandler @ 081fe1f3 */
                iVar12 = __gnu_cxx::__exchange_and_add
                                   ((int *)((int)local_7c.first._M_dataplus._M_p + -4),-1);
                if (iVar12 < 1) {
                  pcVar20 = local_14;
                  std::string::_Rep::_M_destroy(paVar13);
                }
              }
            }
            else {
                    /* Unresolved local var: size_t __size@[???]
                       Unresolved local var: size_t __osize@[???]
                       Unresolved local var: size_t __len@[???]
                       Unresolved local var: int __r@[???] */
              local_1f4 = local_1e4[0]._M_node;
              local_70 = *(uint *)(local_1c + -0xc);
              local_74 = *(uint *)(local_1e4[0]._M_node[1]._M_color - 0xc);
              puVar6 = &local_70;
              if (local_74 < local_70) {
                puVar6 = &local_74;
              }
              uVar11 = *puVar6;
              bVar18 = false;
              bVar19 = true;
              pbVar15 = local_1c;
              pbVar17 = (byte *)local_1e4[0]._M_node[1]._M_color;
              do {
                if (uVar11 == 0) break;
                uVar11 = uVar11 - 1;
                bVar18 = *pbVar15 < *pbVar17;
                bVar19 = *pbVar15 == *pbVar17;
                pbVar15 = pbVar15 + 1;
                pbVar17 = pbVar17 + 1;
              } while (bVar19);
              iVar12 = (int)(char)((!bVar18 && !bVar19) - bVar18);
              if (iVar12 == 0) {
                iVar12 = local_70 - local_74;
              }
              if (iVar12 < 0) goto LAB_081fdc75;
            }
            paVar13 = (allocator *)(local_1c + -0xc);
            local_1f4[1]._M_parent = local_204;
            if (paVar13 != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
              pcVar20 = (char *)0xffffffff;
                    /* try { // try from 081fe11d to 081fe121 has its CatchHandler @ 081fe2a2 */
              iVar12 = __gnu_cxx::__exchange_and_add((int *)(local_1c + -4),-1);
              if (iVar12 < 1) {
                pcVar20 = local_12;
                std::string::_Rep::_M_destroy(paVar13);
              }
            }
            local_204 = (_Rb_tree_node_base *)((int)&local_204->_M_color + 1);
            local_1f0 = local_1f0 + 900;
            this->m_MaxGoods = this->m_MaxGoods + 1;
          } while (local_204 != p_Var1);
        }
        local_d4.m_Height = local_d4.m_Height + -1;
        this->m_Height = local_d4.m_Height;
        this->m_Width = local_d4.m_Width;
        if ((local_d4.m_Width != 0) && (local_d4.m_Height != 0)) {
                    /* try { // try from 081fdd52 to 081fde04 has its CatchHandler @ 081fe179 */
          ppiVar7 = operator_new__(local_d4.m_Height * 4);
          this->m_ShopGoods = ppiVar7;
          if (ppiVar7 != (int **)0x0) {
                    /* Unresolved local var: int i@[???] */
            if (0 < this->m_Height) {
              local_200 = 0;
              do {
                ppiVar7[local_200] = (int *)0x0;
                ppiVar7 = this->m_ShopGoods;
                piVar5 = operator_new__(this->m_Width << 2);
                ppiVar7[local_200] = piVar5;
                ppiVar7 = this->m_ShopGoods;
                if (ppiVar7[local_200] == (int *)0x0) goto LAB_081fd3ee;
                iVar12 = 0;
                    /* Unresolved local var: int j@[???] */
                while (iVar16 = iVar12, iVar12 < this->m_Width) {
                  while( true ) {
                    iVar12 = iVar16 + 1;
                    pcVar20 = (char *)(local_200 + 2);
                    KTabFile::GetInteger
                              (&local_d4,(int)pcVar20,iVar12,-1,ppiVar7[local_200] + iVar16);
                    ppiVar7 = this->m_ShopGoods;
                    iVar3 = ppiVar7[local_200][iVar16];
                    if ((iVar3 == -1) || (iVar3 < 1)) break;
                    ppiVar7[local_200][iVar16] = iVar3 + -1;
                    iVar16 = iVar12;
                    if (this->m_Width <= iVar12) goto LAB_081fde28;
                  }
                }
LAB_081fde28:
                local_200 = local_200 + 1;
              } while (local_200 < this->m_Height);
            }
            BVar4 = 1;
            goto LAB_081fd3f0;
          }
        }
      }
    }
  }
LAB_081fd3ee:
  BVar4 = 0;
LAB_081fd3f0:
                    /* try { // try from 081fd3f9 to 081fd3fd has its CatchHandler @ 081fe2fa */
  KTabFile::~KTabFile(&local_d4,(int)pcVar20);
  KTabFile::~KTabFile(&local_b4,(int)pcVar20);
  return BVar4;
}

// ============================================================================
// KBuySell::OnFileChanged
// Address : 0x081fe360  |  Size: 74 bytes
// Symbol  : _ZN8KBuySell13OnFileChangedEPKcmm
// ============================================================================
/* DWARF original prototype: BOOL OnFileChanged(KBuySell * this, LPCSTR szFileName, DWORD
   dwFileListGUID, DWORD dwVerifyCode) */

BOOL __thiscall
KBuySell::OnFileChanged(KBuySell *this,LPCSTR szFileName,DWORD dwFileListGUID,DWORD dwVerifyCode)

{
  DWORD DVar1;
  
  DVar1 = (this->super_KMemFileNotifyHelper).m_dwFileListGUID;
  if (((DVar1 == 0) || (dwFileListGUID == DVar1)) &&
     ((DVar1 = (this->super_KMemFileNotifyHelper).m_dwVerifyCode, DVar1 == 0 ||
      (dwVerifyCode != DVar1)))) {
    (this->super_KMemFileNotifyHelper).m_dwVerifyCode = dwVerifyCode;
    RemoveAllData(this);
    LoadDataFromFile(this);
    return 1;
  }
  return 0;
}

// ============================================================================
// KBuySell::WriteLog
// Address : 0x081fe3b0  |  Size: 1434 bytes
// Symbol  : _ZN8KBuySell8WriteLogEiP6KGoodsi12CurrencyTypeiNS_13SALE_BEHAVIOREi
// ============================================================================
/* DWARF original prototype: BOOL WriteLog(KBuySell * this, int nPlayerIndex, KGoods * pGoods, int
   nPrice, CurrencyType ctCurrencyType, int nShop, SALE_BEHAVIOR eSaleBehavior, BOOL bFoceWriting)
    */

BOOL __thiscall
KBuySell::WriteLog(KBuySell *this,int nPlayerIndex,KGoods *pGoods,int nPrice,
                  CurrencyType ctCurrencyType,int nShop,SALE_BEHAVIOR eSaleBehavior,
                  BOOL bFoceWriting)

{
  string *psVar1;
  int param6;
  int param10;
  int param5;
  int param4;
  uint param7;
  uint uVar2;
  int iVar3;
  uint *puVar4;
  char *pcVar5;
  KSG_LogFile *this_00;
  ulong param3;
  uint param3_00;
  char *szBehavior;
  LPCSTR local_128;
  uint local_114 [64];
  undefined1 local_11;
  
                    /* Unresolved local var: LPCSTR szCurrencyType@[???] */
  if ((((pGoods == (KGoods *)0x0) || (nPlayerIndex < 0)) || (0x4af < nPlayerIndex)) ||
     ((((bFoceWriting == 0 && (pGoods->m_bSaleLogRequired == 0)) &&
       ((ctCurrencyType != CURRENCYTYPE_COIN &&
        ((ctCurrencyType != CURRENCYTYPE_GOLDCOIN && (ctCurrencyType != CURRENCYTYPE_GOLDCOIN_NEW)))
        ))) && (ctCurrencyType != CURRENCYTYPE_GOLDCOIN_SCORE)))) {
    return 0;
  }
  szBehavior = "BUY";
  if ((eSaleBehavior != BUY) && (szBehavior = "", eSaleBehavior == SELL)) {
    szBehavior = "SEL";
  }
  if (ctCurrencyType < (CURRENCYTYPE_ARENA_CREDITS|CURRENCYTYPE_FUYUAN)) {
    local_128 = ::::cszCurrencyType[ctCurrencyType];
  }
  else {
    local_128 = ::::cszCurrencyType[0x11];
  }
  this_00 = &this->m_SaleLogFile;
  KSG_LogFile::puts(this_00,"[");
  KSG_LogFile::write_date_time(this_00);
  KSG_LogFile::puts(this_00,"] ");
  param6 = (pGoods->super_KItem).m_CommonAttrib.nLevel;
  param10 = (pGoods->super_KItem).m_CommonAttrib.nSeries;
  param5 = (pGoods->super_KItem).m_CommonAttrib.nParticularType;
  param4 = (pGoods->super_KItem).m_CommonAttrib.nDetailType;
  param7 = (pGoods->super_KItem).m_CommonAttrib.nItemGenre;
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
  psVar1 = &pGoods->m_strGoodsName;
  if (*(int *)((pGoods->m_strGoodsName)._M_dataplus._M_p + -0xc) == 0) {
    uVar2 = (pGoods->m_PromotionData).nExpiredData;
    if ((int)uVar2 < 0x47868c01) {
      param3 = uVar2 / 0xe10;
    }
    else {
      param3 = uVar2 / 0x3c;
    }
    uVar2 = (pGoods->super_KItem).m_CommonAttrib.nItemQuality;
    param3_00 = (uint)(pGoods->m_PromotionData).nMaxUsedTime / 0xe10;
    iVar3 = param4;
    if (uVar2 == 1) {
      if (param7 != 0) goto LAB_081fe7d6;
      iVar3 = (pGoods->super_KItem).m_CommonAttrib.nRecordIndex;
      snprintf((char *)local_114,0x103,"[%d-%d",0x10,iVar3);
    }
    else if (param7 == 0) {
      snprintf((char *)local_114,0x103,"[%d-%d-%d",(uVar2 & 0xff) << 4,param4,param5);
    }
    else {
LAB_081fe7d6:
      snprintf((char *)local_114,0x103,"[%d-%d-%d-%d",(uVar2 & 0xff) * 0x10 + (param7 & 0xff),param4
               ,param5,param6);
    }
    puVar4 = local_114;
    do {
      uVar2 = *puVar4;
      puVar4 = puVar4 + 1;
    } while ((uVar2 + 0xfefefeff & ~uVar2 & 0x80808080) == 0);
    std::string::assign((char *)psVar1,(uint)local_114);
    if (param3 == 0) {
      if (param3_00 == 0) {
        snprintf((char *)local_114,0x103,"]%s",(pGoods->super_KItem).m_CommonAttrib.szItemName,iVar3
                );
      }
      else {
        snprintf((char *)local_114,0x103,"U%lu]%s",param3_00,
                 (pGoods->super_KItem).m_CommonAttrib.szItemName);
      }
    }
    else if (param3_00 == 0) {
      if ((pGoods->m_PromotionData).nExpiredData < 0x47868c01) {
        snprintf((char *)local_114,0x103,"E%lu]%s",param3,
                 (pGoods->super_KItem).m_CommonAttrib.szItemName);
      }
      else {
        snprintf((char *)local_114,0x103,"ED%lu]%s",param3,
                 (pGoods->super_KItem).m_CommonAttrib.szItemName);
      }
    }
    else if ((pGoods->m_PromotionData).nExpiredData < 0x47868c01) {
      snprintf((char *)local_114,0x103,"E%luU%lu]%s",param3,param3_00,
               (pGoods->super_KItem).m_CommonAttrib.szItemName);
    }
    else {
      snprintf((char *)local_114,0x103,"ED%luU%lu]%s",param3,param3_00,
               (pGoods->super_KItem).m_CommonAttrib.szItemName);
    }
    local_11 = 0;
    puVar4 = local_114;
    do {
      uVar2 = *puVar4;
      puVar4 = puVar4 + 1;
    } while ((uVar2 + 0xfefefeff & ~uVar2 & 0x80808080) == 0);
    std::string::append((char *)psVar1,(uint)local_114);
    std::string::assign((string *)&pGoods->m_strGoodsFullName);
    pcVar5 = (psVar1->_M_dataplus)._M_p;
    if (0x1f < *(uint *)(pcVar5 + -0xc)) {
      if (-1 < *(int *)(pcVar5 + -4)) {
        std::string::_M_leak_hard();
      }
      (psVar1->_M_dataplus)._M_p[0x1f] = '\0';
    }
  }
                    /* Unresolved local var: int nCount@[???] */
  if (((pGoods->super_KItem).m_CommonAttrib.bStack != 0) &&
     (pcVar5 = (char *)(pGoods->super_KItem).m_nCurrentDur, 0 < (int)pcVar5)) {
    iVar3 = (pGoods->super_KItem).m_nMaxDurability;
    if (iVar3 < 1) {
      iVar3 = 1;
    }
    if ((int)pcVar5 <= iVar3) goto LAB_081fe6f5;
  }
  pcVar5 = &DAT_00000001;
LAB_081fe6f5:
  KSG_LogFile::printf((char *)this_00,"%s(%s) %s %d %s(%d,%d,%d,%d,%d) %d(%s) at Shop[%d]\r\n",
                      ::::Player[nPlayerIndex].m_AccountName,::::Player[nPlayerIndex].m_PlayerName,
                      (int)szBehavior,pcVar5,(int)(pGoods->m_strGoodsFullName)._M_dataplus._M_p,
                      param7,param4,param5,param10,param6,(char *)nPrice,(int)local_128);
  return 1;
}

// ============================================================================
// KBuySell::Buy
// Address : 0x081fe950  |  Size: 2240 bytes
// Symbol  : _ZN8KBuySell3BuyEiiiiii
// ============================================================================
/* DWARF original prototype: BOOL Buy(KBuySell * this, int nPlayerIdx, int nBuy, int nBuyIdx, int
   nPlace, int nX, int nY) */

BOOL __thiscall
KBuySell::Buy(KBuySell *this,int nPlayerIdx,int nBuy,int nBuyIdx,int nPlace,int nX,int nY)

{
  string *psVar1;
  DWORD *pDVar2;
  CurrencyType nType;
  uint uVar3;
  uint uVar4;
  char *pcVar5;
  int nPrice;
  KGoods *this_00;
  BOOL BVar6;
  int iVar7;
  int iVar8;
  uint *puVar9;
  int iVar10;
  KGoods *pKVar11;
  int nShop;
  ulong param3;
  uint param3_00;
  int param6;
  CurrencyType curCurrencyType;
  int local_164;
  int local_158;
  uint local_144 [64];
  undefined1 local_41;
  int local_40;
  int local_3c;
  int local_38;
  int local_34;
  int local_30;
  undefined4 local_2c;
  int local_28;
  int local_24;
  anon_struct_dwarf_236924 local_20;
  ICurrency *local_14;
  
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nScale@[???]
                       Unresolved local var: KGoods * pGoods@[???]
                       Unresolved local var: CurrencyType nUniPriceType@[???]
                       Unresolved local var: KBUYINF sBuy@[???]
                       Unresolved local var: ICurrency * pCurrency@[???] */
  if (((::::Npc[::::Player[nPlayerIdx].m_nIndex].m_FightMode != 0) || (nBuy < 0)) ||
     (this->m_Height <= nBuy)) {
    return 0;
  }
  nType = ::::Player[nPlayerIdx].m_BuyInfo.m_ctCurrencyType;
  if (nType == CURRENCYTYPE_COIN) {
    nBuy = nBuyIdx >> 0x14;
    nBuyIdx = (nBuyIdx << 0xc) >> 0xc;
  }
  else if (nBuy != ::::Player[nPlayerIdx].m_BuyInfo.m_nBuyIdx) {
    g_DebugLog(::::L_BuySell_0,::::Npc[::::Player[nPlayerIdx].m_nIndex].Name);
    return 0;
  }
  if (nBuyIdx < 0) {
    return 0;
  }
  if (this->m_Width <= nBuyIdx) {
    return 0;
  }
  iVar8 = this->m_ShopGoods[nBuy][nBuyIdx];
  if (iVar8 < 0) {
    return 0;
  }
  if (this->m_MaxGoods <= iVar8) {
    return 0;
  }
  if (((nType == CURRENCYTYPE_COIN) || (nType == CURRENCYTYPE_GOLDCOIN)) ||
     ((nType == CURRENCYTYPE_GOLDCOIN_NEW || (nType == CURRENCYTYPE_GOLDCOIN_SCORE)))) {
                    /* Unresolved local var: anon_struct.dwarf_1261028 itemPos@[???] */
    BVar6 = KItemList::SearchPosition
                      (&::::Player[nPlayerIdx].m_ItemList,
                       this->m_Goods[iVar8].super_KItem.m_CommonAttrib.nWidth,
                       this->m_Goods[iVar8].super_KItem.m_CommonAttrib.nHeight,&local_20);
    if (BVar6 == 0) {
      KSG_LogFile::printf_t
                (&::::g_NewLogFile,
                 "[BuySell] ItemPos Error. [%s(%s)] CurrencyType(%d), (ClientPos:%d,%d,%d)\r\n",
                 ::::Player[nPlayerIdx].m_AccountName,::::Player[nPlayerIdx].m_PlayerName,nType,
                 nPlace,nX,nY);
      return 0;
    }
    if (((local_20.nPlace != nPlace) || (local_20.nX != nX)) ||
       (local_158 = local_20.nY, local_40 = local_20.nPlace, local_3c = local_20.nX,
       local_20.nY != nY)) {
      KSG_LogFile::printf_t
                (&::::g_NewLogFile,
                 "[BuySell] ItemPos Conflict. [%s(%s)] CurrencyType(%d), (ClientPos:%d,%d,%d), (ServerPos:%d,%d,%d)\r\n"
                 ,::::Player[nPlayerIdx].m_AccountName,::::Player[nPlayerIdx].m_PlayerName,nType,
                 nPlace,nX,nY,local_20.nPlace,local_20.nX,local_20.nY);
      local_158 = local_20.nY;
      local_40 = local_20.nPlace;
      local_3c = local_20.nX;
    }
  }
  else {
    local_158 = nY;
    local_40 = nPlace;
    local_3c = nX;
  }
  this_00 = this->m_Goods + iVar8;
  if ((this_00->m_nUniPriceType != CURRENCYTYPE_NONE) && (nType != this_00->m_nUniPriceType)) {
    return 0;
  }
  local_38 = local_158;
  local_34 = nBuy;
  local_30 = nBuyIdx;
  local_28 = KGoods::GetPrice(this_00,nType);
  local_2c = 0;
  local_24 = 0;
  if (local_28 == 1000000000) {
    return 0;
  }
  if (CURRENCYTYPE_ARENA_CREDITS < nType) {
    return 0;
  }
  local_14 = (ICurrency *)0x0;
  BVar6 = KCurrency::Query(nType,&local_14);
  if (BVar6 == 0) {
    return 0;
  }
  if (local_14 == (ICurrency *)0x0) {
    return 0;
  }
  iVar7 = (**local_14->_vptr_ICurrency)(local_14,::::Player + nPlayerIdx,this_00,&local_40);
  if (iVar7 == 0) {
    return 0;
  }
  if (local_24 != 0) {
    return 1;
  }
  nShop = nBuy + 1;
  param6 = 0;
  iVar7 = nShop;
  WriteLog(this,nPlayerIdx,this_00,local_28,nType,nShop,BUY,0);
  nPrice = local_28;
  if ((nType == CURRENCYTYPE_COIN) || (nType == CURRENCYTYPE_GOLDCOIN_SCORE)) {
    pKVar11 = this->m_Goods;
                    /* Unresolved local var: int nCount@[???] */
    if (((pKVar11->super_KItem).m_CommonAttrib.bStack == 0) ||
       (local_164 = (pKVar11->super_KItem).m_nCurrentDur, local_164 < 1)) {
LAB_081fede5:
      local_164 = 1;
    }
    else {
      iVar10 = (pKVar11->super_KItem).m_nMaxDurability;
      if (iVar10 < 1) {
        iVar10 = 1;
      }
      if (iVar10 < local_164) goto LAB_081fede5;
    }
    pKVar11 = pKVar11 + iVar8;
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
    psVar1 = &pKVar11->m_strGoodsName;
    if (*(int *)((pKVar11->m_strGoodsName)._M_dataplus._M_p + -0xc) == 0) {
      uVar3 = (pKVar11->m_PromotionData).nExpiredData;
      if ((int)uVar3 < 0x47868c01) {
        param3 = uVar3 / 0xe10;
      }
      else {
        param3 = uVar3 / 0x3c;
      }
      uVar3 = (pKVar11->super_KItem).m_CommonAttrib.nItemQuality;
      param3_00 = (uint)(pKVar11->m_PromotionData).nMaxUsedTime / 0xe10;
      if ((uVar3 == 1) && ((pKVar11->super_KItem).m_CommonAttrib.nItemGenre == 0)) {
        iVar8 = (pKVar11->super_KItem).m_CommonAttrib.nRecordIndex;
        snprintf((char *)local_144,0x103,"[%d-%d",0x10,iVar8);
      }
      else {
        uVar4 = (pKVar11->super_KItem).m_CommonAttrib.nItemGenre;
        if (uVar4 == 0) {
          iVar7 = (pKVar11->super_KItem).m_CommonAttrib.nParticularType;
          iVar8 = (pKVar11->super_KItem).m_CommonAttrib.nDetailType;
          snprintf((char *)local_144,0x103,"[%d-%d-%d",(uVar3 & 0xff) << 4,iVar8,iVar7);
        }
        else {
          param6 = (pKVar11->super_KItem).m_CommonAttrib.nLevel;
          iVar7 = (pKVar11->super_KItem).m_CommonAttrib.nParticularType;
          iVar8 = (pKVar11->super_KItem).m_CommonAttrib.nDetailType;
          snprintf((char *)local_144,0x103,"[%d-%d-%d-%d",(uVar3 & 0xff) * 0x10 + (uVar4 & 0xff),
                   iVar8,iVar7,param6);
        }
      }
      puVar9 = local_144;
      do {
        uVar3 = *puVar9;
        puVar9 = puVar9 + 1;
      } while ((uVar3 + 0xfefefeff & ~uVar3 & 0x80808080) == 0);
      std::string::assign((char *)psVar1,(uint)local_144);
      if (param3 == 0) {
        if (param3_00 == 0) {
          snprintf((char *)local_144,0x103,"]%s",(pKVar11->super_KItem).m_CommonAttrib.szItemName,
                   iVar8,iVar7,param6);
        }
        else {
          snprintf((char *)local_144,0x103,"U%lu]%s",param3_00,
                   (pKVar11->super_KItem).m_CommonAttrib.szItemName);
        }
      }
      else if (param3_00 == 0) {
        if ((pKVar11->m_PromotionData).nExpiredData < 0x47868c01) {
          snprintf((char *)local_144,0x103,"E%lu]%s",param3,
                   (pKVar11->super_KItem).m_CommonAttrib.szItemName);
        }
        else {
          snprintf((char *)local_144,0x103,"ED%lu]%s",param3,
                   (pKVar11->super_KItem).m_CommonAttrib.szItemName,iVar7,param6);
        }
      }
      else if ((pKVar11->m_PromotionData).nExpiredData < 0x47868c01) {
        snprintf((char *)local_144,0x103,"E%luU%lu]%s",param3,param3_00,
                 (pKVar11->super_KItem).m_CommonAttrib.szItemName);
      }
      else {
        snprintf((char *)local_144,0x103,"ED%luU%lu]%s",param3,param3_00,
                 (pKVar11->super_KItem).m_CommonAttrib.szItemName,param6);
      }
      local_41 = 0;
      puVar9 = local_144;
      do {
        uVar3 = *puVar9;
        puVar9 = puVar9 + 1;
      } while ((uVar3 + 0xfefefeff & ~uVar3 & 0x80808080) == 0);
      std::string::append((char *)psVar1,(uint)local_144);
      std::string::assign((string *)&pKVar11->m_strGoodsFullName);
      pcVar5 = (psVar1->_M_dataplus)._M_p;
      if (0x1f < *(uint *)(pcVar5 + -0xc)) {
        if (-1 < *(int *)(pcVar5 + -4)) {
          std::string::_M_leak_hard();
        }
        (psVar1->_M_dataplus)._M_p[0x1f] = '\0';
      }
    }
    KCurrencyManager::ReportCurrencyStatChanged
              (&::::g_CurrencyManager,::::Player[nPlayerIdx].m_AccountName,
               ::::Player[nPlayerIdx].m_PlayerName,(pKVar11->m_strGoodsFullName)._M_dataplus._M_p,
               "SHOP",nType,nPrice,local_164,nShop,1,0);
  }
  KPlayer::KSaveAction::SetLastActionTime(&::::Player[nPlayerIdx].m_SaveAction,saveaction_shop,-1);
                    /* Unresolved local var: int nCount@[???] */
  if (((this_00->super_KItem).m_CommonAttrib.bStack != 0) &&
     (iVar8 = (this_00->super_KItem).m_nCurrentDur, 0 < iVar8)) {
    iVar7 = (this_00->super_KItem).m_nMaxDurability;
    if (iVar7 < 1) {
      iVar7 = 1;
    }
    if (iVar8 <= iVar7) goto LAB_081fec1f;
  }
  iVar8 = 1;
LAB_081fec1f:
  this_00->m_dwSaleStats[nType][0] = this_00->m_dwSaleStats[nType][0] + iVar8;
  pDVar2 = this_00->m_dwSaleStats[nType] + 1;
  *pDVar2 = *pDVar2 + iVar8;
  return 1;
}

// ============================================================================
// KBuySell::OnNotifyBuyItem
// Address : 0x081ff210  |  Size: 2917 bytes
// Symbol  : _ZN8KBuySell15OnNotifyBuyItemEiiix
// ============================================================================
/* DWARF original prototype: BOOL OnNotifyBuyItem(KBuySell * this, int nPlayerIndex, int
   nGoodsIndex, int nPrice, INT64 nItemGUID) */

BOOL __thiscall
KBuySell::OnNotifyBuyItem
          (KBuySell *this,int nPlayerIndex,int nGoodsIndex,int nPrice,INT64 nItemGUID)

{
  int *piVar1;
  string *psVar2;
  DWORD *pDVar3;
  KGoods *pKVar4;
  uint uVar5;
  char *pcVar6;
  uint uVar7;
  int iVar8;
  DWORD DVar9;
  int iVar10;
  uint *puVar11;
  uint *puVar12;
  uint uVar13;
  uint uVar14;
  KGoods *pKVar15;
  ulong uVar16;
  KPlayer *pKVar17;
  uint uVar18;
  bool bVar19;
  int param5;
  undefined4 uVar20;
  int iVar21;
  int local_134;
  int local_12c;
  uint local_114 [64];
  undefined1 local_11;
  
                    /* Unresolved local var: BuySellInfo * pInfo@[???]
                       Unresolved local var: int nShopIdx@[???]
                       Unresolved local var: int nItemIdx@[???]
                       Unresolved local var: int nRetScore_GoldCoin@[???] */
  KPlayer::SyncGoldCoin(::::Player + nPlayerIndex,nPrice);
  pKVar17 = ::::Player;
  uVar7 = ::::Player[nPlayerIndex].m_BuyInfo.m_nBuyIdx + 1;
  uVar7 = ~((int)uVar7 >> 0x1f) & uVar7;
  iVar8 = AddGoodsToPlayer(this,nPlayerIndex,this->m_Goods + nGoodsIndex,CURRENCYTYPE_GOLDCOIN_NEW,
                           nPrice,nItemGUID,::::Player[nPlayerIndex].m_BuyInfo.m_nPlace,
                           ::::Player[nPlayerIndex].m_BuyInfo.m_nX,
                           ::::Player[nPlayerIndex].m_BuyInfo.m_nY);
  uVar20 = (undefined4)((ulonglong)nItemGUID >> 0x20);
  if (iVar8 < 1) {
    pKVar4 = this->m_Goods;
    pKVar15 = pKVar4 + nGoodsIndex;
    iVar8 = pKVar15->m_nRetScore_GoldCoin;
    if (((pKVar4->super_KItem).m_CommonAttrib.bStack != 0) &&
       (local_134 = (pKVar4->super_KItem).m_nCurrentDur, 0 < local_134)) {
      iVar21 = (pKVar4->super_KItem).m_nMaxDurability;
      if (iVar21 < 1) {
        iVar21 = 1;
      }
      if (local_134 <= iVar21) goto LAB_081ff75f;
    }
                    /* Unresolved local var: int nCount@[???] */
    local_134 = 1;
LAB_081ff75f:
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
    psVar2 = &pKVar15->m_strGoodsName;
    if (*(int *)((pKVar15->m_strGoodsName)._M_dataplus._M_p + -0xc) == 0) {
      uVar13 = (pKVar15->m_PromotionData).nExpiredData;
      if ((int)uVar13 < 0x47868c01) {
        uVar16 = uVar13 / 0xe10;
      }
      else {
        uVar16 = uVar13 / 0x3c;
      }
      uVar13 = (pKVar15->super_KItem).m_CommonAttrib.nItemQuality;
      uVar14 = (uint)(pKVar15->m_PromotionData).nMaxUsedTime / 0xe10;
      if ((uVar13 == 1) && ((pKVar15->super_KItem).m_CommonAttrib.nItemGenre == 0)) {
        iVar21 = (pKVar15->super_KItem).m_CommonAttrib.nRecordIndex;
        snprintf((char *)local_114,0x103,"[%d-%d",0x10,iVar21);
      }
      else {
        uVar18 = (pKVar15->super_KItem).m_CommonAttrib.nItemGenre;
        if (uVar18 == 0) {
          iVar10 = (pKVar15->super_KItem).m_CommonAttrib.nParticularType;
          iVar21 = (pKVar15->super_KItem).m_CommonAttrib.nDetailType;
          snprintf((char *)local_114,0x103,"[%d-%d-%d",(uVar13 & 0xff) << 4,iVar21,iVar10);
          nItemGUID = CONCAT44(uVar20,iVar10);
        }
        else {
          iVar10 = (pKVar15->super_KItem).m_CommonAttrib.nLevel;
          param5 = (pKVar15->super_KItem).m_CommonAttrib.nParticularType;
          iVar21 = (pKVar15->super_KItem).m_CommonAttrib.nDetailType;
          snprintf((char *)local_114,0x103,"[%d-%d-%d-%d",(uVar13 & 0xff) * 0x10 + (uVar18 & 0xff),
                   iVar21,param5,iVar10);
          nItemGUID = CONCAT44(iVar10,param5);
        }
      }
      puVar12 = local_114;
      do {
        uVar13 = *puVar12;
        puVar12 = puVar12 + 1;
      } while ((uVar13 + 0xfefefeff & ~uVar13 & 0x80808080) == 0);
      std::string::assign((char *)psVar2,(uint)local_114);
      uVar20 = (undefined4)((ulonglong)nItemGUID >> 0x20);
      if (uVar16 == 0) {
        if (uVar14 == 0) {
          snprintf((char *)local_114,0x103,"]%s",(pKVar15->super_KItem).m_CommonAttrib.szItemName,
                   iVar21,(int)nItemGUID,uVar20);
        }
        else {
          snprintf((char *)local_114,0x103,"U%lu]%s",uVar14,
                   (pKVar15->super_KItem).m_CommonAttrib.szItemName);
        }
      }
      else if (uVar14 == 0) {
        if ((pKVar15->m_PromotionData).nExpiredData < 0x47868c01) {
          snprintf((char *)local_114,0x103,"E%lu]%s",uVar16,
                   (pKVar15->super_KItem).m_CommonAttrib.szItemName);
        }
        else {
          snprintf((char *)local_114,0x103,"ED%lu]%s",uVar16,
                   (pKVar15->super_KItem).m_CommonAttrib.szItemName,(int)nItemGUID,uVar20);
        }
      }
      else if ((pKVar15->m_PromotionData).nExpiredData < 0x47868c01) {
        snprintf((char *)local_114,0x103,"E%luU%lu]%s",uVar16,uVar14,
                 (pKVar15->super_KItem).m_CommonAttrib.szItemName);
      }
      else {
        snprintf((char *)local_114,0x103,"ED%luU%lu]%s",uVar16,uVar14,
                 (pKVar15->super_KItem).m_CommonAttrib.szItemName,uVar20);
      }
      local_11 = 0;
      puVar12 = local_114;
      do {
        uVar13 = *puVar12;
        puVar12 = puVar12 + 1;
      } while ((uVar13 + 0xfefefeff & ~uVar13 & 0x80808080) == 0);
      std::string::append((char *)psVar2,(uint)local_114);
      std::string::assign((string *)&pKVar15->m_strGoodsFullName);
      pcVar6 = (psVar2->_M_dataplus)._M_p;
      if (0x1f < *(uint *)(pcVar6 + -0xc)) {
        if (-1 < *(int *)(pcVar6 + -4)) {
          std::string::_M_leak_hard();
        }
        (psVar2->_M_dataplus)._M_p[0x1f] = '\0';
      }
    }
    KCurrencyManager::ReportCurrencyStatChanged
              (&::::g_CurrencyManager,::::Player[nPlayerIndex].m_AccountName,
               ::::Player[nPlayerIndex].m_PlayerName,(pKVar15->m_strGoodsFullName)._M_dataplus._M_p,
               "SHOP",CURRENCYTYPE_GOLDCOIN_NEW,nPrice,local_134,uVar7,3,iVar8);
    return 0;
  }
  piVar1 = &pKVar17[nPlayerIndex].m_BuyInfo.m_nRestGoodCount;
  *piVar1 = *piVar1 + -1;
  iVar8 = this->m_Goods[nGoodsIndex].m_nRetScore_GoldCoin;
  if (0 < iVar8) {
                    /* Unresolved local var: char[260] szInfo@[???] */
    pKVar17 = ::::Player + nPlayerIndex;
                    /* Unresolved local var: int nCurValue@[???] */
    KPlayer::UpdateRetScoreForGoldCoin(pKVar17);
    DVar9 = KPlayerTask::GetSaveVal(&pKVar17->m_cTask,0x9fa);
    if (-1 < (int)(DVar9 + iVar8)) {
      KPlayerTask::SetSaveVal(&pKVar17->m_cTask,0x9fa,DVar9 + iVar8);
      KPlayer::SyncTaskValueToClient(pKVar17,0x9fa);
    }
    sprintf((char *)local_114,::::MSG_IB_BUYITEM_GOLDCOIN_GAINRETSCORE,
            this->m_Goods[nGoodsIndex].super_KItem.m_CommonAttrib.szItemName,iVar8);
    puVar12 = local_114;
    do {
      puVar11 = puVar12;
      puVar12 = puVar11 + 1;
      uVar13 = *puVar11 + 0xfefefeff & ~*puVar11;
      uVar14 = uVar13 & 0x80808080;
    } while (uVar14 == 0);
    if ((uVar13 & 0x8080) == 0) {
      uVar14 = uVar14 >> 0x10;
      puVar12 = (uint *)((int)puVar11 + 6);
    }
    KPlayerChat::SendSystemInfo
              (1,nPlayerIndex,::::K_MESSAGE_SYSTEM_ANNOUCE_HEAD,(LPCSTR)local_114,
               (int)puVar12 + ((-3 - (uint)CARRY1((byte)uVar14,(byte)uVar14)) - (int)local_114));
  }
  iVar21 = 0;
  uVar13 = uVar7;
  WriteLog(this,nPlayerIndex,this->m_Goods + nGoodsIndex,nPrice,CURRENCYTYPE_GOLDCOIN_NEW,uVar7,BUY,
           0);
  pKVar4 = this->m_Goods;
  pKVar15 = pKVar4 + nGoodsIndex;
  iVar8 = pKVar15->m_nRetScore_GoldCoin;
                    /* Unresolved local var: int nCount@[???] */
  if (((pKVar4->super_KItem).m_CommonAttrib.bStack == 0) ||
     (local_12c = (pKVar4->super_KItem).m_nCurrentDur, local_12c < 1)) {
LAB_081ff462:
    local_12c = 1;
  }
  else {
    iVar10 = (pKVar4->super_KItem).m_nMaxDurability;
    if (iVar10 < 1) {
      iVar10 = 1;
    }
    if (iVar10 < local_12c) goto LAB_081ff462;
  }
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
  psVar2 = &pKVar15->m_strGoodsName;
  if (*(int *)((pKVar15->m_strGoodsName)._M_dataplus._M_p + -0xc) == 0) {
    uVar14 = (pKVar15->m_PromotionData).nExpiredData;
    if ((int)uVar14 < 0x47868c01) {
      uVar16 = uVar14 / 0xe10;
    }
    else {
      uVar16 = uVar14 / 0x3c;
    }
    uVar14 = (pKVar15->super_KItem).m_CommonAttrib.nItemQuality;
    uVar18 = (uint)(pKVar15->m_PromotionData).nMaxUsedTime / 0xe10;
    if ((uVar14 == 1) && ((pKVar15->super_KItem).m_CommonAttrib.nItemGenre == 0)) {
      iVar10 = (pKVar15->super_KItem).m_CommonAttrib.nRecordIndex;
      snprintf((char *)local_114,0x103,"[%d-%d",0x10,iVar10);
    }
    else {
      uVar5 = (pKVar15->super_KItem).m_CommonAttrib.nItemGenre;
      if (uVar5 == 0) {
        uVar13 = (pKVar15->super_KItem).m_CommonAttrib.nParticularType;
        iVar10 = (pKVar15->super_KItem).m_CommonAttrib.nDetailType;
        snprintf((char *)local_114,0x103,"[%d-%d-%d",(uVar14 & 0xff) << 4,iVar10,uVar13);
      }
      else {
        iVar21 = (pKVar15->super_KItem).m_CommonAttrib.nLevel;
        uVar13 = (pKVar15->super_KItem).m_CommonAttrib.nParticularType;
        iVar10 = (pKVar15->super_KItem).m_CommonAttrib.nDetailType;
        snprintf((char *)local_114,0x103,"[%d-%d-%d-%d",(uVar14 & 0xff) * 0x10 + (uVar5 & 0xff),
                 iVar10,uVar13,iVar21);
      }
    }
    puVar12 = local_114;
    do {
      uVar14 = *puVar12;
      puVar12 = puVar12 + 1;
    } while ((uVar14 + 0xfefefeff & ~uVar14 & 0x80808080) == 0);
    std::string::assign((char *)psVar2,(uint)local_114);
    if (uVar16 == 0) {
      if (uVar18 == 0) {
        snprintf((char *)local_114,0x103,"]%s",(pKVar15->super_KItem).m_CommonAttrib.szItemName,
                 iVar10,uVar13,iVar21);
      }
      else {
        snprintf((char *)local_114,0x103,"U%lu]%s",uVar18,
                 (pKVar15->super_KItem).m_CommonAttrib.szItemName);
      }
    }
    else if (uVar18 == 0) {
      if ((pKVar15->m_PromotionData).nExpiredData < 0x47868c01) {
        snprintf((char *)local_114,0x103,"E%lu]%s",uVar16,
                 (pKVar15->super_KItem).m_CommonAttrib.szItemName);
      }
      else {
        snprintf((char *)local_114,0x103,"ED%lu]%s",uVar16,
                 (pKVar15->super_KItem).m_CommonAttrib.szItemName,uVar13,iVar21);
      }
    }
    else if ((pKVar15->m_PromotionData).nExpiredData < 0x47868c01) {
      snprintf((char *)local_114,0x103,"E%luU%lu]%s",uVar16,uVar18,
               (pKVar15->super_KItem).m_CommonAttrib.szItemName);
    }
    else {
      snprintf((char *)local_114,0x103,"ED%luU%lu]%s",uVar16,uVar18,
               (pKVar15->super_KItem).m_CommonAttrib.szItemName,iVar21);
    }
    local_11 = 0;
    puVar12 = local_114;
    do {
      uVar13 = *puVar12;
      puVar12 = puVar12 + 1;
    } while ((uVar13 + 0xfefefeff & ~uVar13 & 0x80808080) == 0);
    std::string::append((char *)psVar2,(uint)local_114);
    std::string::assign((string *)&pKVar15->m_strGoodsFullName);
    pcVar6 = (psVar2->_M_dataplus)._M_p;
    if (0x1f < *(uint *)(pcVar6 + -0xc)) {
      if (-1 < *(int *)(pcVar6 + -4)) {
        std::string::_M_leak_hard();
      }
      (psVar2->_M_dataplus)._M_p[0x1f] = '\0';
    }
  }
  KCurrencyManager::ReportCurrencyStatChanged
            (&::::g_CurrencyManager,::::Player[nPlayerIndex].m_AccountName,
             ::::Player[nPlayerIndex].m_PlayerName,(pKVar15->m_strGoodsFullName)._M_dataplus._M_p,
             "SHOP",CURRENCYTYPE_GOLDCOIN_NEW,nPrice,local_12c,uVar7,1,iVar8);
  pKVar4 = this->m_Goods;
  if ((pKVar4[nGoodsIndex].super_KItem.m_CommonAttrib.bStack != 0) &&
     (iVar8 = pKVar4[nGoodsIndex].super_KItem.m_nCurrentDur, 0 < iVar8)) {
    iVar21 = pKVar4[nGoodsIndex].super_KItem.m_nMaxDurability;
    if (iVar21 < 1) {
      iVar21 = 1;
    }
    if (iVar8 <= iVar21) goto LAB_081ff513;
  }
                    /* Unresolved local var: int nCount@[???] */
  iVar8 = 1;
LAB_081ff513:
  pKVar4[nGoodsIndex].m_dwSaleStats[9][0] = pKVar4[nGoodsIndex].m_dwSaleStats[9][0] + iVar8;
  pDVar3 = pKVar4[nGoodsIndex].m_dwSaleStats[9] + 1;
  *pDVar3 = *pDVar3 + iVar8;
  bVar19 = CARRY4((uint)::::g_i64BuySellTotal_GoldCoin,nPrice);
  ::::g_i64BuySellTotal_GoldCoin._0_4_ = (uint)::::g_i64BuySellTotal_GoldCoin + nPrice;
  ::::g_i64BuySellTotal_GoldCoin._4_4_ =
       ::::g_i64BuySellTotal_GoldCoin._4_4_ + (nPrice >> 0x1f) + (uint)bVar19;
  return 1;
}

// ============================================================================
// KBuySell::OnNotifyGoldCoinChangeResult
// Address : 0x081ffd80  |  Size: 2789 bytes
// Symbol  : _ZN8KBuySell28OnNotifyGoldCoinChangeResultEiiii
// ============================================================================
/* DWARF original prototype: BOOL OnNotifyGoldCoinChangeResult(KBuySell * this, int nPlayerIdx, int
   nChangeValue, int nParam, BOOL bNewGoldCoin) */

BOOL __thiscall
KBuySell::OnNotifyGoldCoinChangeResult
          (KBuySell *this,int nPlayerIdx,int nChangeValue,int nParam,BOOL bNewGoldCoin)

{
  int *piVar1;
  BuySellInfo *pBVar2;
  string *psVar3;
  DWORD *pDVar4;
  int iVar5;
  KGoods *pKVar6;
  uint uVar7;
  uint uVar8;
  char *pcVar9;
  KPlayer *pKVar10;
  BOOL BVar11;
  int iVar12;
  int iVar13;
  uint *puVar14;
  KGoods *pKVar15;
  ulong uVar16;
  uint uVar17;
  bool bVar18;
  int param4;
  int iVar19;
  int iVar20;
  int iVar21;
  int local_144;
  int local_13c;
  uint local_114 [64];
  undefined1 local_11;
  
  pKVar10 = ::::Player;
  if (nChangeValue < 0) {
                    /* Unresolved local var: BOOL bResult@[???]
                       Unresolved local var: BuySellInfo * pInfo@[???]
                       Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nItemIdx@[???] */
    pBVar2 = &::::Player[nPlayerIdx].m_BuyInfo;
    if ((::::Player[nPlayerIdx].m_BuyInfo.m_nConsumeNewGoldCoin == 0) ||
       (::::Player[nPlayerIdx].m_BuyInfo.m_nConsumeOldGoldCoin == 0)) {
      iVar5 = ::::Player[nPlayerIdx].m_BuyInfo.m_nPrice;
joined_r0x081ffe1a:
      if (nChangeValue + iVar5 == 0) {
        iVar5 = this->m_ShopGoods[pBVar2->m_nBuyIdx][::::Player[nPlayerIdx].m_BuyInfo.m_nCurGoodIdx]
        ;
        iVar19 = 0;
        iVar20 = 0;
        iVar12 = AddGoodsToPlayer(this,nPlayerIdx,this->m_Goods + iVar5,CURRENCYTYPE_GOLDCOIN,
                                  ::::Player[nPlayerIdx].m_BuyInfo.m_nPrice,0,
                                  ::::Player[nPlayerIdx].m_BuyInfo.m_nPlace,
                                  ::::Player[nPlayerIdx].m_BuyInfo.m_nX,
                                  ::::Player[nPlayerIdx].m_BuyInfo.m_nY);
        if (iVar12 < 1) {
          iVar12 = pBVar2->m_nBuyIdx;
          pKVar6 = this->m_Goods;
          pKVar15 = pKVar6 + iVar5;
          iVar5 = pKVar15->m_nRetScore_GoldCoin;
                    /* Unresolved local var: int nCount@[???] */
          if (((pKVar6->super_KItem).m_CommonAttrib.bStack != 0) &&
             (local_144 = (pKVar6->super_KItem).m_nCurrentDur, 0 < local_144)) {
            iVar21 = (pKVar6->super_KItem).m_nMaxDurability;
            if (iVar21 < 1) {
              iVar21 = 1;
            }
            if (local_144 <= iVar21) goto LAB_0820026f;
          }
          local_144 = 1;
LAB_0820026f:
          iVar21 = ::::Player[nPlayerIdx].m_BuyInfo.m_nPrice;
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
          psVar3 = &pKVar15->m_strGoodsName;
          if (*(int *)((pKVar15->m_strGoodsName)._M_dataplus._M_p + -0xc) == 0) {
            uVar7 = (pKVar15->m_PromotionData).nExpiredData;
            if ((int)uVar7 < 0x47868c01) {
              uVar16 = uVar7 / 0xe10;
            }
            else {
              uVar16 = uVar7 / 0x3c;
            }
            uVar7 = (pKVar15->super_KItem).m_CommonAttrib.nItemQuality;
            uVar17 = (uint)(pKVar15->m_PromotionData).nMaxUsedTime / 0xe10;
            if ((uVar7 == 1) && ((pKVar15->super_KItem).m_CommonAttrib.nItemGenre == 0)) {
              iVar13 = (pKVar15->super_KItem).m_CommonAttrib.nRecordIndex;
              snprintf((char *)local_114,0x103,"[%d-%d",0x10,iVar13);
            }
            else {
              uVar8 = (pKVar15->super_KItem).m_CommonAttrib.nItemGenre;
              if (uVar8 == 0) {
                iVar19 = (pKVar15->super_KItem).m_CommonAttrib.nParticularType;
                iVar13 = (pKVar15->super_KItem).m_CommonAttrib.nDetailType;
                snprintf((char *)local_114,0x103,"[%d-%d-%d",(uVar7 & 0xff) << 4,iVar13,iVar19);
              }
              else {
                iVar20 = (pKVar15->super_KItem).m_CommonAttrib.nLevel;
                iVar19 = (pKVar15->super_KItem).m_CommonAttrib.nParticularType;
                iVar13 = (pKVar15->super_KItem).m_CommonAttrib.nDetailType;
                snprintf((char *)local_114,0x103,"[%d-%d-%d-%d",
                         (uVar7 & 0xff) * 0x10 + (uVar8 & 0xff),iVar13,iVar19,iVar20);
              }
            }
            puVar14 = local_114;
            do {
              uVar7 = *puVar14;
              puVar14 = puVar14 + 1;
            } while ((uVar7 + 0xfefefeff & ~uVar7 & 0x80808080) == 0);
            std::string::assign((char *)psVar3,(uint)local_114);
            if (uVar16 == 0) {
              if (uVar17 == 0) {
                snprintf((char *)local_114,0x103,"]%s",
                         (pKVar15->super_KItem).m_CommonAttrib.szItemName,iVar13,iVar19,iVar20);
              }
              else {
                snprintf((char *)local_114,0x103,"U%lu]%s",uVar17,
                         (pKVar15->super_KItem).m_CommonAttrib.szItemName);
              }
            }
            else if (uVar17 == 0) {
              if ((pKVar15->m_PromotionData).nExpiredData < 0x47868c01) {
                snprintf((char *)local_114,0x103,"E%lu]%s",uVar16,
                         (pKVar15->super_KItem).m_CommonAttrib.szItemName);
              }
              else {
                snprintf((char *)local_114,0x103,"ED%lu]%s",uVar16,
                         (pKVar15->super_KItem).m_CommonAttrib.szItemName,iVar19,iVar20);
              }
            }
            else if ((pKVar15->m_PromotionData).nExpiredData < 0x47868c01) {
              snprintf((char *)local_114,0x103,"E%luU%lu]%s",uVar16,uVar17,
                       (pKVar15->super_KItem).m_CommonAttrib.szItemName);
            }
            else {
              snprintf((char *)local_114,0x103,"ED%luU%lu]%s",uVar16,uVar17,
                       (pKVar15->super_KItem).m_CommonAttrib.szItemName,iVar20);
            }
            local_11 = 0;
            puVar14 = local_114;
            do {
              uVar7 = *puVar14;
              puVar14 = puVar14 + 1;
            } while ((uVar7 + 0xfefefeff & ~uVar7 & 0x80808080) == 0);
            std::string::append((char *)psVar3,(uint)local_114);
            std::string::assign((string *)&pKVar15->m_strGoodsFullName);
            pcVar9 = (psVar3->_M_dataplus)._M_p;
            if (0x1f < *(uint *)(pcVar9 + -0xc)) {
              if (-1 < *(int *)(pcVar9 + -4)) {
                std::string::_M_leak_hard();
              }
              (psVar3->_M_dataplus)._M_p[0x1f] = '\0';
            }
          }
          KCurrencyManager::ReportCurrencyStatChanged
                    (&::::g_CurrencyManager,::::Player[nPlayerIdx].m_AccountName,
                     ::::Player[nPlayerIdx].m_PlayerName,
                     (pKVar15->m_strGoodsFullName)._M_dataplus._M_p,"SHOP",CURRENCYTYPE_GOLDCOIN,
                     iVar21,local_144,iVar12 + 1,3,iVar5);
          return 0;
        }
        piVar1 = &pKVar10[nPlayerIdx].m_BuyInfo.m_nRestGoodCount;
        *piVar1 = *piVar1 + -1;
        iVar21 = 0;
        iVar12 = pBVar2->m_nBuyIdx + 1;
        WriteLog(this,nPlayerIdx,this->m_Goods + iVar5,::::Player[nPlayerIdx].m_BuyInfo.m_nPrice,
                 CURRENCYTYPE_GOLDCOIN,iVar12,BUY,0);
        iVar19 = pBVar2->m_nBuyIdx;
        pKVar6 = this->m_Goods;
        pKVar15 = pKVar6 + iVar5;
        iVar20 = pKVar15->m_nRetScore_GoldCoin;
                    /* Unresolved local var: int nCount@[???] */
        if (((pKVar6->super_KItem).m_CommonAttrib.bStack == 0) ||
           (local_13c = (pKVar6->super_KItem).m_nCurrentDur, local_13c < 1)) {
LAB_081fff38:
          local_13c = 1;
        }
        else {
          iVar13 = (pKVar6->super_KItem).m_nMaxDurability;
          if (iVar13 < 1) {
            iVar13 = 1;
          }
          if (iVar13 < local_13c) goto LAB_081fff38;
        }
        iVar13 = ::::Player[nPlayerIdx].m_BuyInfo.m_nPrice;
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
        psVar3 = &pKVar15->m_strGoodsName;
        if (*(int *)((pKVar15->m_strGoodsName)._M_dataplus._M_p + -0xc) == 0) {
          uVar7 = (pKVar15->m_PromotionData).nExpiredData;
          if ((int)uVar7 < 0x47868c01) {
            uVar16 = uVar7 / 0xe10;
          }
          else {
            uVar16 = uVar7 / 0x3c;
          }
          uVar7 = (pKVar15->super_KItem).m_CommonAttrib.nItemQuality;
          uVar17 = (uint)(pKVar15->m_PromotionData).nMaxUsedTime / 0xe10;
          if ((uVar7 == 1) && ((pKVar15->super_KItem).m_CommonAttrib.nItemGenre == 0)) {
            param4 = (pKVar15->super_KItem).m_CommonAttrib.nRecordIndex;
            snprintf((char *)local_114,0x103,"[%d-%d",0x10,param4);
          }
          else {
            uVar8 = (pKVar15->super_KItem).m_CommonAttrib.nItemGenre;
            if (uVar8 == 0) {
              iVar12 = (pKVar15->super_KItem).m_CommonAttrib.nParticularType;
              param4 = (pKVar15->super_KItem).m_CommonAttrib.nDetailType;
              snprintf((char *)local_114,0x103,"[%d-%d-%d",(uVar7 & 0xff) << 4,param4,iVar12);
            }
            else {
              iVar21 = (pKVar15->super_KItem).m_CommonAttrib.nLevel;
              iVar12 = (pKVar15->super_KItem).m_CommonAttrib.nParticularType;
              param4 = (pKVar15->super_KItem).m_CommonAttrib.nDetailType;
              snprintf((char *)local_114,0x103,"[%d-%d-%d-%d",(uVar7 & 0xff) * 0x10 + (uVar8 & 0xff)
                       ,param4,iVar12,iVar21);
            }
          }
          puVar14 = local_114;
          do {
            uVar7 = *puVar14;
            puVar14 = puVar14 + 1;
          } while ((uVar7 + 0xfefefeff & ~uVar7 & 0x80808080) == 0);
          std::string::assign((char *)psVar3,(uint)local_114);
          if (uVar16 == 0) {
            if (uVar17 == 0) {
              snprintf((char *)local_114,0x103,"]%s",
                       (pKVar15->super_KItem).m_CommonAttrib.szItemName,param4,iVar12,iVar21);
            }
            else {
              snprintf((char *)local_114,0x103,"U%lu]%s",uVar17,
                       (pKVar15->super_KItem).m_CommonAttrib.szItemName);
            }
          }
          else if (uVar17 == 0) {
            if ((pKVar15->m_PromotionData).nExpiredData < 0x47868c01) {
              snprintf((char *)local_114,0x103,"E%lu]%s",uVar16,
                       (pKVar15->super_KItem).m_CommonAttrib.szItemName);
            }
            else {
              snprintf((char *)local_114,0x103,"ED%lu]%s",uVar16,
                       (pKVar15->super_KItem).m_CommonAttrib.szItemName,iVar12,iVar21);
            }
          }
          else if ((pKVar15->m_PromotionData).nExpiredData < 0x47868c01) {
            snprintf((char *)local_114,0x103,"E%luU%lu]%s",uVar16,uVar17,
                     (pKVar15->super_KItem).m_CommonAttrib.szItemName);
          }
          else {
            snprintf((char *)local_114,0x103,"ED%luU%lu]%s",uVar16,uVar17,
                     (pKVar15->super_KItem).m_CommonAttrib.szItemName,iVar21);
          }
          local_11 = 0;
          puVar14 = local_114;
          do {
            uVar7 = *puVar14;
            puVar14 = puVar14 + 1;
          } while ((uVar7 + 0xfefefeff & ~uVar7 & 0x80808080) == 0);
          std::string::append((char *)psVar3,(uint)local_114);
          std::string::assign((string *)&pKVar15->m_strGoodsFullName);
          pcVar9 = (psVar3->_M_dataplus)._M_p;
          if (0x1f < *(uint *)(pcVar9 + -0xc)) {
            if (-1 < *(int *)(pcVar9 + -4)) {
              std::string::_M_leak_hard();
            }
            (psVar3->_M_dataplus)._M_p[0x1f] = '\0';
          }
        }
        KCurrencyManager::ReportCurrencyStatChanged
                  (&::::g_CurrencyManager,::::Player[nPlayerIdx].m_AccountName,
                   ::::Player[nPlayerIdx].m_PlayerName,
                   (pKVar15->m_strGoodsFullName)._M_dataplus._M_p,"SHOP",CURRENCYTYPE_GOLDCOIN,
                   iVar13,local_13c,iVar19 + 1,1,iVar20);
        pKVar6 = this->m_Goods;
                    /* Unresolved local var: int nCount@[???] */
        if ((pKVar6[iVar5].super_KItem.m_CommonAttrib.bStack == 0) ||
           (iVar19 = pKVar6[iVar5].super_KItem.m_nCurrentDur, iVar19 < 1)) {
LAB_082001dd:
          iVar19 = 1;
        }
        else {
          iVar20 = pKVar6[iVar5].super_KItem.m_nMaxDurability;
          if (iVar20 < 1) {
            iVar20 = 1;
          }
          if (iVar20 < iVar19) goto LAB_082001dd;
        }
        pKVar6[iVar5].m_dwSaleStats[5][0] = pKVar6[iVar5].m_dwSaleStats[5][0] + iVar19;
        pDVar4 = pKVar6[iVar5].m_dwSaleStats[5] + 1;
        *pDVar4 = *pDVar4 + iVar19;
        uVar7 = ::::Player[nPlayerIdx].m_BuyInfo.m_nPrice;
        bVar18 = CARRY4((uint)::::g_i64BuySellTotal_GoldCoin,uVar7);
        ::::g_i64BuySellTotal_GoldCoin._0_4_ = (uint)::::g_i64BuySellTotal_GoldCoin + uVar7;
        ::::g_i64BuySellTotal_GoldCoin._4_4_ =
             ::::g_i64BuySellTotal_GoldCoin._4_4_ + ((int)uVar7 >> 0x1f) + (uint)bVar18;
        goto LAB_081ffda8;
      }
    }
    else if (bNewGoldCoin != 0) {
      iVar5 = ::::Player[nPlayerIdx].m_BuyInfo.m_nConsumeNewGoldCoin;
      goto joined_r0x081ffe1a;
    }
    BVar11 = 0;
  }
  else {
LAB_081ffda8:
    KPlayer::SyncGoldCoin(::::Player + nPlayerIdx,::::Player[nPlayerIdx].m_BuyInfo.m_nPrice);
    BVar11 = 1;
  }
  return BVar11;
}

// ============================================================================
// KBuySell::ExportGoodsInfo
// Address : 0x08200870  |  Size: 4191 bytes
// Symbol  : _ZN8KBuySell15ExportGoodsInfoEv
// ============================================================================
/* DWARF original prototype: void ExportGoodsInfo(KBuySell * this) */

void __thiscall KBuySell::ExportGoodsInfo(KBuySell *this)

{
  _Rb_tree_node_base *p_Var1;
  string *psVar2;
  char *pcVar3;
  tm *ptVar4;
  BOOL BVar5;
  time_t tVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  uint *puVar10;
  int iVar11;
  uint uVar12;
  uint *puVar13;
  uint uVar14;
  uint uVar15;
  _Rb_tree_iterator<std::pair<const_int,_int>_> _Var16;
  ulong uVar17;
  KGoods *this_00;
  _Rb_tree_node<std::pair<const_int,_int>_> *param0;
  int local_7a0;
  int local_79c;
  int local_798;
  char *local_790;
  ulong local_784;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_77c;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_778;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_774 [3];
  uint local_768 [125];
  uint local_574 [125];
  uint local_380 [64];
  undefined1 local_27d;
  _Rb_tree_node<std::pair<const_int,_int>_> local_27c [10];
  char local_178 [256];
  tm local_78;
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  local_4c;
  KFile local_34;
  pair<const_int,int> local_24;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: KFile File@[???]
                       Unresolved local var: char[260] szFileName@[???]
                       Unresolved local var: char[256] str@[???]
                       Unresolved local var: tm * pStm@[???]
                       Unresolved local var: time_t tt@[???]
                       Unresolved local var: tm _tempTm@[???]
                       Unresolved local var: char[500] szStrHead@[???]
                       Unresolved local var:
                       map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       mapGoods@[???] */
  KFile::KFile(&local_34);
                    /* Unresolved local var: DWORD dwCurTime@[???] */
  local_1c = 0;
  if (::::g_ServerTime.m_dwServerStartTime != 0) {
    tVar6 = time((time_t *)0x0);
    local_1c = tVar6 + ::::g_ServerTime.m_nLocalTimeDelta;
  }
                    /* Unresolved local var: time_t curTime@[???]
                       Unresolved local var: tm * pTempTm@[???] */
  ptVar4 = localtime(&local_1c);
  if (ptVar4->tm_isdst == 1) {
    local_1c = local_1c + -0xe10;
    ptVar4 = localtime(&local_1c);
    ptVar4->tm_isdst = 0;
  }
  local_78.tm_sec = ptVar4->tm_sec;
  local_78.tm_min = ptVar4->tm_min;
  local_78.tm_hour = ptVar4->tm_hour;
  local_78.tm_mday = ptVar4->tm_mday;
  local_78.tm_mon = ptVar4->tm_mon;
  local_78.tm_year = ptVar4->tm_year;
  local_78.tm_wday = ptVar4->tm_wday;
  local_78.tm_yday = ptVar4->tm_yday;
  local_78.tm_isdst = ptVar4->tm_isdst;
  local_78.tm_gmtoff = ptVar4->tm_gmtoff;
  local_78.tm_zone = ptVar4->tm_zone;
  strftime(local_178,0x100,"%m%d-%H%M",&local_78);
  param0 = local_27c;
  sprintf((char *)param0,"\\GOODS_INFO_%s.txt",local_178);
                    /* try { // try from 0820093b to 08200953 has its CatchHandler @ 08201885 */
  BVar5 = KFile::Create(&local_34,(LPCSTR)param0);
  if (BVar5 == 0) {
    printf("CreateFile Goods_info.txt mistaked! %s\n",(char *)param0);
  }
  else {
    memcpy(local_574,&DAT_082631e4,0x51);
    puVar10 = local_574;
    do {
      puVar13 = puVar10;
      puVar10 = puVar13 + 1;
      uVar14 = *puVar13 + 0xfefefeff & ~*puVar13;
      uVar15 = uVar14 & 0x80808080;
    } while (uVar15 == 0);
    if ((uVar14 & 0x8080) == 0) {
      uVar15 = uVar15 >> 0x10;
      puVar10 = (uint *)((int)puVar13 + 6);
    }
                    /* try { // try from 082009d8 to 082009dc has its CatchHandler @ 08201885 */
    KFile::Write(&local_34,local_574,
                 (int)puVar10 + ((-3 - (uint)CARRY1((byte)uVar15,(byte)uVar15)) - (int)local_574));
                    /* Unresolved local var: int t@[???] */
    p_Var1 = &local_4c._M_impl._M_header;
    local_4c._M_impl._M_node_count = 0;
    local_4c._M_impl._M_header._M_color = _S_red;
    local_4c._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
    local_4c._M_impl._M_header._M_left = p_Var1;
    local_4c._M_impl._M_header._M_right = p_Var1;
    if (0 < ms_ItemBusinessShopSetting.m_Height + -1) {
      local_7a0 = 0;
      do {
                    /* Unresolved local var: int nShopId@[???] */
        local_14 = -1;
                    /* try { // try from 08200a4d to 08201730 has its CatchHandler @ 082018b7 */
        KTabFile::GetInteger(&ms_ItemBusinessShopSetting,local_7a0 + 2,2,-1,&local_14);
                    /* Unresolved local var: int m@[???] */
        if ((0 < local_14) && (0 < this->m_Width)) {
          local_79c = 0;
          do {
                    /* Unresolved local var: int nGoodID@[???]
                       Unresolved local var: KGoods * pGoods@[???]
                       Unresolved local var: int nDetailType@[???]
                       Unresolved local var: int nID@[???]
                       Unresolved local var: char * pItemName@[???]
                       Unresolved local var: char[500] szStr@[???] */
            local_18 = this->m_ShopGoods[local_14 + -1][local_79c];
            if (-1 < local_18) {
              std::
              _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
              ::find(local_774,&local_4c,&local_18);
              _Var16._M_node = local_774[0]._M_node;
              if (local_774[0]._M_node == p_Var1) {
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
                std::
                _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                ::lower_bound(&local_778,&local_4c,&local_18);
                if ((_Var16._M_node == local_778._M_node) ||
                   (_Var16._M_node = local_778._M_node,
                   local_18 < (int)local_778._M_node[1]._M_color)) {
                  local_24.second = 0;
                  local_24.first = local_18;
                  std::
                  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                  ::insert_unique(&local_77c,&local_4c,local_778,&local_24);
                  _Var16._M_node = local_77c._M_node;
                }
                _Var16._M_node[1]._M_parent = (_Rb_tree_node_base *)&DAT_00000001;
                this_00 = this->m_Goods + local_18;
                uVar14 = (this_00->super_KItem).m_CommonAttrib.nItemQuality;
                if (uVar14 == 1) {
                  local_798 = (this_00->super_KItem).m_CommonAttrib.nRecordIndex;
                }
                else {
                  local_798 = (this_00->super_KItem).m_CommonAttrib.nDetailType;
                }
                uVar15 = (this_00->super_KItem).m_CommonAttrib.nItemGenre;
                iVar11 = (uVar14 & 0xff) * 0x10;
                iVar8 = (this_00->super_KItem).m_CommonAttrib.nParticularType;
                iVar7 = (uVar15 & 0xff) + iVar11;
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
                psVar2 = &this_00->m_strGoodsName;
                if (*(int *)((this_00->m_strGoodsName)._M_dataplus._M_p + -0xc) == 0) {
                  local_784 = (this_00->m_PromotionData).nExpiredData;
                  if ((int)local_784 < 0x47868c01) {
                    local_784 = local_784 / 0xe10;
                  }
                  else {
                    local_784 = local_784 / 0x3c;
                  }
                  uVar12 = (this_00->m_PromotionData).nMaxUsedTime;
                  if (uVar14 == 1) {
                    if (uVar15 != 0) goto LAB_08201262;
                    iVar9 = (this_00->super_KItem).m_CommonAttrib.nRecordIndex;
                    snprintf((char *)local_380,0x103,"[%d-%d",0x10,iVar9);
                  }
                  else if (uVar15 == 0) {
                    iVar9 = (this_00->super_KItem).m_CommonAttrib.nDetailType;
                    snprintf((char *)local_380,0x103,"[%d-%d-%d",iVar11,iVar9,iVar8);
                  }
                  else {
LAB_08201262:
                    iVar9 = (this_00->super_KItem).m_CommonAttrib.nDetailType;
                    snprintf((char *)local_380,0x103,"[%d-%d-%d-%d",iVar7,iVar9,iVar8,
                             (this_00->super_KItem).m_CommonAttrib.nLevel);
                  }
                  puVar10 = local_380;
                  do {
                    uVar14 = *puVar10;
                    puVar10 = puVar10 + 1;
                  } while ((uVar14 + 0xfefefeff & ~uVar14 & 0x80808080) == 0);
                  std::string::assign((char *)psVar2,(uint)local_380);
                  uVar12 = uVar12 / 0xe10;
                  if (local_784 == 0) {
                    if (uVar12 == 0) {
                      snprintf((char *)local_380,0x103,"]%s",
                               (this_00->super_KItem).m_CommonAttrib.szItemName,iVar9);
                    }
                    else {
                      snprintf((char *)local_380,0x103,"U%lu]%s",uVar12,
                               (this_00->super_KItem).m_CommonAttrib.szItemName);
                    }
                  }
                  else if (uVar12 == 0) {
                    if ((this_00->m_PromotionData).nExpiredData < 0x47868c01) {
                      snprintf((char *)local_380,0x103,"E%lu]%s",local_784,
                               (this_00->super_KItem).m_CommonAttrib.szItemName);
                    }
                    else {
                      snprintf((char *)local_380,0x103,"ED%lu]%s",local_784,
                               (this_00->super_KItem).m_CommonAttrib.szItemName);
                    }
                  }
                  else if ((this_00->m_PromotionData).nExpiredData < 0x47868c01) {
                    snprintf((char *)local_380,0x103,"E%luU%lu]%s",local_784,uVar12,
                             (this_00->super_KItem).m_CommonAttrib.szItemName);
                  }
                  else {
                    snprintf((char *)local_380,0x103,"ED%luU%lu]%s",local_784,uVar12,
                             (this_00->super_KItem).m_CommonAttrib.szItemName);
                  }
                  local_27d = 0;
                  puVar10 = local_380;
                  do {
                    uVar14 = *puVar10;
                    puVar10 = puVar10 + 1;
                  } while ((uVar14 + 0xfefefeff & ~uVar14 & 0x80808080) == 0);
                  std::string::append((char *)psVar2,(uint)local_380);
                  std::string::assign((string *)&this_00->m_strGoodsFullName);
                  pcVar3 = (psVar2->_M_dataplus)._M_p;
                  if (0x1f < *(uint *)(pcVar3 + -0xc)) {
                    if (-1 < *(int *)(pcVar3 + -4)) {
                      std::string::_M_leak_hard();
                    }
                    (psVar2->_M_dataplus)._M_p[0x1f] = '\0';
                  }
                }
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
                if (*(int *)((psVar2->_M_dataplus)._M_p + -0xc) == 0) {
                  uVar14 = (this_00->m_PromotionData).nExpiredData;
                  if ((int)uVar14 < 0x47868c01) {
                    uVar15 = (this_00->m_PromotionData).nMaxUsedTime;
                    uVar12 = (this_00->super_KItem).m_CommonAttrib.nItemQuality;
                    uVar17 = uVar14 / 0xe10;
                    if (uVar12 == 1) goto LAB_082010da;
LAB_08200dc9:
                    uVar14 = (this_00->super_KItem).m_CommonAttrib.nItemGenre;
                    if (uVar14 == 0) {
                      iVar11 = (this_00->super_KItem).m_CommonAttrib.nDetailType;
                      snprintf((char *)local_380,0x103,"[%d-%d-%d",(uVar12 & 0xff) << 4,iVar11,
                               (this_00->super_KItem).m_CommonAttrib.nParticularType);
                    }
                    else {
                      iVar11 = (this_00->super_KItem).m_CommonAttrib.nDetailType;
                      snprintf((char *)local_380,0x103,"[%d-%d-%d-%d",
                               (uVar12 & 0xff) * 0x10 + (uVar14 & 0xff),iVar11,
                               (this_00->super_KItem).m_CommonAttrib.nParticularType,
                               (this_00->super_KItem).m_CommonAttrib.nLevel);
                    }
                  }
                  else {
                    uVar15 = (this_00->m_PromotionData).nMaxUsedTime;
                    uVar12 = (this_00->super_KItem).m_CommonAttrib.nItemQuality;
                    uVar17 = uVar14 / 0x3c;
                    if (uVar12 != 1) goto LAB_08200dc9;
LAB_082010da:
                    if ((this_00->super_KItem).m_CommonAttrib.nItemGenre != 0) goto LAB_08200dc9;
                    iVar11 = (this_00->super_KItem).m_CommonAttrib.nRecordIndex;
                    snprintf((char *)local_380,0x103,"[%d-%d",0x10,iVar11);
                  }
                  puVar10 = local_380;
                  do {
                    uVar14 = *puVar10;
                    puVar10 = puVar10 + 1;
                  } while ((uVar14 + 0xfefefeff & ~uVar14 & 0x80808080) == 0);
                  std::string::assign((char *)psVar2,(uint)local_380);
                  uVar15 = uVar15 / 0xe10;
                  if (uVar17 == 0) {
                    if (uVar15 == 0) {
                      snprintf((char *)local_380,0x103,"]%s",
                               (this_00->super_KItem).m_CommonAttrib.szItemName,iVar11);
                    }
                    else {
                      snprintf((char *)local_380,0x103,"U%lu]%s",uVar15,
                               (this_00->super_KItem).m_CommonAttrib.szItemName);
                    }
                  }
                  else if (uVar15 == 0) {
                    if ((this_00->m_PromotionData).nExpiredData < 0x47868c01) {
                      snprintf((char *)local_380,0x103,"E%lu]%s",uVar17,
                               (this_00->super_KItem).m_CommonAttrib.szItemName);
                    }
                    else {
                      snprintf((char *)local_380,0x103,"ED%lu]%s",uVar17,
                               (this_00->super_KItem).m_CommonAttrib.szItemName);
                    }
                  }
                  else if ((this_00->m_PromotionData).nExpiredData < 0x47868c01) {
                    snprintf((char *)local_380,0x103,"E%luU%lu]%s",uVar17,uVar15,
                             (this_00->super_KItem).m_CommonAttrib.szItemName);
                  }
                  else {
                    snprintf((char *)local_380,0x103,"ED%luU%lu]%s",uVar17,uVar15,
                             (this_00->super_KItem).m_CommonAttrib.szItemName);
                  }
                  local_27d = 0;
                  puVar10 = local_380;
                  do {
                    uVar14 = *puVar10;
                    puVar10 = puVar10 + 1;
                  } while ((uVar14 + 0xfefefeff & ~uVar14 & 0x80808080) == 0);
                  std::string::append((char *)psVar2,(uint)local_380);
                  std::string::assign((string *)&this_00->m_strGoodsFullName);
                  pcVar3 = (psVar2->_M_dataplus)._M_p;
                  if (0x1f < *(uint *)(pcVar3 + -0xc)) {
                    if (-1 < *(int *)(pcVar3 + -4)) {
                      std::string::_M_leak_hard();
                    }
                    (psVar2->_M_dataplus)._M_p[0x1f] = '\0';
                  }
                }
                local_790 = strchr((this_00->m_strGoodsFullName)._M_dataplus._M_p,0x5d);
                if (local_790 == (char *)0x0) {
                    /* Unresolved local var: DWORD dwExpireTime@[???]
                       Unresolved local var: DWORD dwUseTime@[???]
                       Unresolved local var: char[260] szInfo@[???] */
                  if (*(int *)((psVar2->_M_dataplus)._M_p + -0xc) == 0) {
                    uVar14 = (this_00->m_PromotionData).nExpiredData;
                    if ((int)uVar14 < 0x47868c01) {
                      uVar15 = (this_00->m_PromotionData).nMaxUsedTime;
                      uVar12 = (this_00->super_KItem).m_CommonAttrib.nItemQuality;
                      uVar17 = uVar14 / 0xe10;
                      if (uVar12 == 1) goto LAB_08201643;
LAB_082012f0:
                      uVar14 = (this_00->super_KItem).m_CommonAttrib.nItemGenre;
                      if (uVar14 == 0) {
                        iVar11 = (this_00->super_KItem).m_CommonAttrib.nDetailType;
                        snprintf((char *)local_380,0x103,"[%d-%d-%d",(uVar12 & 0xff) << 4,iVar11,
                                 (this_00->super_KItem).m_CommonAttrib.nParticularType);
                      }
                      else {
                        iVar11 = (this_00->super_KItem).m_CommonAttrib.nDetailType;
                        snprintf((char *)local_380,0x103,"[%d-%d-%d-%d",
                                 (uVar12 & 0xff) * 0x10 + (uVar14 & 0xff),iVar11,
                                 (this_00->super_KItem).m_CommonAttrib.nParticularType,
                                 (this_00->super_KItem).m_CommonAttrib.nLevel);
                      }
                    }
                    else {
                      uVar15 = (this_00->m_PromotionData).nMaxUsedTime;
                      uVar12 = (this_00->super_KItem).m_CommonAttrib.nItemQuality;
                      uVar17 = uVar14 / 0x3c;
                      if (uVar12 != 1) goto LAB_082012f0;
LAB_08201643:
                      if ((this_00->super_KItem).m_CommonAttrib.nItemGenre != 0) goto LAB_082012f0;
                      iVar11 = (this_00->super_KItem).m_CommonAttrib.nRecordIndex;
                      snprintf((char *)local_380,0x103,"[%d-%d",0x10,iVar11);
                    }
                    puVar10 = local_380;
                    do {
                      uVar14 = *puVar10;
                      puVar10 = puVar10 + 1;
                    } while ((uVar14 + 0xfefefeff & ~uVar14 & 0x80808080) == 0);
                    std::string::assign((char *)psVar2,(uint)local_380);
                    uVar15 = uVar15 / 0xe10;
                    if (uVar17 == 0) {
                      if (uVar15 == 0) {
                        snprintf((char *)local_380,0x103,"]%s",
                                 (this_00->super_KItem).m_CommonAttrib.szItemName,iVar11);
                      }
                      else {
                        snprintf((char *)local_380,0x103,"U%lu]%s",uVar15,
                                 (this_00->super_KItem).m_CommonAttrib.szItemName);
                      }
                    }
                    else if (uVar15 == 0) {
                      if ((this_00->m_PromotionData).nExpiredData < 0x47868c01) {
                        snprintf((char *)local_380,0x103,"E%lu]%s",uVar17,
                                 (this_00->super_KItem).m_CommonAttrib.szItemName);
                      }
                      else {
                        snprintf((char *)local_380,0x103,"ED%lu]%s",uVar17,
                                 (this_00->super_KItem).m_CommonAttrib.szItemName);
                      }
                    }
                    else if ((this_00->m_PromotionData).nExpiredData < 0x47868c01) {
                      snprintf((char *)local_380,0x103,"E%luU%lu]%s",uVar17,uVar15,
                               (this_00->super_KItem).m_CommonAttrib.szItemName);
                    }
                    else {
                      snprintf((char *)local_380,0x103,"ED%luU%lu]%s",uVar17,uVar15,
                               (this_00->super_KItem).m_CommonAttrib.szItemName);
                    }
                    local_27d = 0;
                    puVar10 = local_380;
                    do {
                      uVar14 = *puVar10;
                      puVar10 = puVar10 + 1;
                    } while ((uVar14 + 0xfefefeff & ~uVar14 & 0x80808080) == 0);
                    std::string::append((char *)psVar2,(uint)local_380);
                    std::string::assign((string *)&this_00->m_strGoodsFullName);
                    pcVar3 = (psVar2->_M_dataplus)._M_p;
                    if (0x1f < *(uint *)(pcVar3 + -0xc)) {
                      if (-1 < *(int *)(pcVar3 + -4)) {
                    /* try { // try from 0820181b to 0820181f has its CatchHandler @ 082018b7 */
                        std::string::_M_leak_hard();
                      }
                      (psVar2->_M_dataplus)._M_p[0x1f] = '\0';
                    }
                  }
                  local_790 = (this_00->m_strGoodsFullName)._M_dataplus._M_p;
                }
                else {
                  local_790 = local_790 + 1;
                }
                iVar11 = this_00->m_nCurrentPrice;
                iVar8 = iVar7 * 0x1000000 + iVar8 + local_798 * 0x1000;
                if (iVar11 == 1000000000) {
                  iVar7 = (this_00->m_PromotionData).nExpiredData;
                  iVar11 = KGoods::GetOriginalPrice(this_00,CURRENCYTYPE_GOLDCOIN);
                  sprintf((char *)local_768,"%d\t%s\t%d\t%d\t%d\t%d\t%d\t\t\t%d\r\n",iVar8,local_790
                          ,(uint)(byte)(this_00->super_KItem).m_CommonAttrib.nItemQuality * 0x10 +
                           (uint)(byte)(this_00->super_KItem).m_CommonAttrib.nItemGenre,
                          (this_00->super_KItem).m_CommonAttrib.nDetailType,
                          (this_00->super_KItem).m_CommonAttrib.nParticularType,
                          (this_00->super_KItem).m_CommonAttrib.nLevel,iVar11,iVar7 / 0x3c);
                }
                else {
                  iVar7 = (this_00->m_PromotionData).nExpiredData;
                  iVar9 = KGoods::GetOriginalPrice(this_00,CURRENCYTYPE_GOLDCOIN);
                  sprintf((char *)local_768,"%d\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\r\n",iVar8,local_790
                          ,(uint)(byte)(this_00->super_KItem).m_CommonAttrib.nItemQuality * 0x10 +
                           (uint)(byte)(this_00->super_KItem).m_CommonAttrib.nItemGenre,
                          (this_00->super_KItem).m_CommonAttrib.nDetailType,
                          (this_00->super_KItem).m_CommonAttrib.nParticularType,
                          (this_00->super_KItem).m_CommonAttrib.nLevel,iVar9,iVar11,iVar7 / 0x3c);
                }
                puVar10 = local_768;
                do {
                  puVar13 = puVar10;
                  puVar10 = puVar13 + 1;
                  uVar14 = *puVar13 + 0xfefefeff & ~*puVar13;
                  uVar15 = uVar14 & 0x80808080;
                } while (uVar15 == 0);
                if ((uVar14 & 0x8080) == 0) {
                  uVar15 = uVar15 >> 0x10;
                  puVar10 = (uint *)((int)puVar13 + 6);
                }
                KFile::Write(&local_34,local_768,
                             (int)puVar10 +
                             ((-3 - (uint)CARRY1((byte)uVar15,(byte)uVar15)) - (int)local_768));
              }
            }
            local_79c = local_79c + 1;
          } while (local_79c < this->m_Width);
        }
        local_7a0 = local_7a0 + 1;
      } while (local_7a0 < ms_ItemBusinessShopSetting.m_Height + -1);
    }
    KFile::Close(&local_34);
    param0 = (_Rb_tree_node<std::pair<const_int,_int>_> *)local_4c._M_impl._M_header._M_parent;
                    /* try { // try from 0820173e to 08201742 has its CatchHandler @ 082018cd */
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::_M_erase(&local_4c,
               (_Rb_tree_node<std::pair<const_int,_int>_> *)local_4c._M_impl._M_header._M_parent);
  }
  KFile::~KFile(&local_34,(int)param0);
  return;
}
