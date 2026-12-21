/*
 * KItemDrop
 * Sinh do roi ngau nhien va bang DropRate (4 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_a9ba224ef2e3cbcb294ddf3a72953aec5fb8c11757791e1648ccc45e48911713)
 * Functions: 4/4 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x08094c40  (1391 bytes)  gGenRandomItem  [ok]
// 0x080971f0  ( 623 bytes)  g_LoseSingleItemFromSpecifyDropRate  [ok]
// 0x080ba850  (1649 bytes)  g_GenItemDropRate  [ok]
// 0x080baed0  ( 290 bytes)  g_GetItemDropRate  [ok]

// ============================================================================
// gGenRandomItem
// Address : 0x08094c40  |  Size: 1391 bytes
// Symbol  : _Z14gGenRandomItemiP13KItemDropRateiii
// ============================================================================
int gGenRandomItem(int nPlayerIndex,KItemDropRate *pDropRate,int nLevelSeed,BOOL fIgnoreLuck,
                  int nSeriesValue)

{
  int iVar1;
  UINT UVar2;
  KItemParam *pKVar3;
  uint uVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  uint nLevel;
  int local_470;
  int local_468;
  UINT local_464;
  int local_460;
  int local_45c;
  int local_44c;
  int local_448;
  int local_444;
  IItemEnv local_434;
  KPlayer *local_430;
  char *local_2c;
  uint local_28 [6];
  
                    /* Unresolved local var: int nRand@[???]
                       Unresolved local var: int nCheckRand@[???]
                       Unresolved local var: int nSelItemParamIdx@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int nGenre@[???]
                       Unresolved local var: int nQuality@[???]
                       Unresolved local var: int nSeries@[???]
                       Unresolved local var: int nLuck@[???]
                       Unresolved local var: int nDetail@[???]
                       Unresolved local var: int nParticular@[???]
                       Unresolved local var: int nLevel@[???]
                       Unresolved local var: int[6] pnMagicLevel@[???]
                       Unresolved local var: int nMinItemLevel@[???]
                       Unresolved local var: int nMaxItemLevel@[???]
                       Unresolved local var: int nEnchasableRate@[???]
                       Unresolved local var: int nMinSocket@[???]
                       Unresolved local var: int nMaxSocket@[???]
                       Unresolved local var: KPlayer * pCustomPlayer@[???]
                       Unresolved local var: KItemEnvCustom itemEnv@[???]
                       Unresolved local var: int nIdx@[???] */
  if (pDropRate == (KItemDropRate *)0x0) {
    return -1;
  }
  if ((pDropRate->nMaxItemLevelScale < 1) || (pDropRate->nMinItemLevelScale < 1)) {
    return -1;
  }
  UVar2 = g_Random(pDropRate->nMaxRandRate);
  local_470 = 0;
  iVar5 = pDropRate->nCount;
  iVar8 = -1;
  if (0 < iVar5) {
    iVar9 = 0;
    for (iVar8 = 0;
        ((int)UVar2 < iVar8 ||
        (iVar8 + *(int *)((int)pDropRate->pItemParam->arynMagicLevel + iVar9 + -0x1c) <= (int)UVar2)
        ); iVar8 = iVar8 + *(int *)((int)pDropRate->pItemParam->arynMagicLevel + iVar10)) {
      local_470 = local_470 + 1;
      iVar10 = iVar9 + -0x1c;
      iVar9 = iVar9 + 0x44;
      if (local_470 == iVar5) {
        return -1;
      }
    }
    iVar8 = local_470;
  }
  if (iVar5 == local_470) {
    return -1;
  }
  pKVar3 = pDropRate->pItemParam + iVar8;
  iVar5 = pKVar3->nGenre;
  local_468 = pKVar3->nQuality;
  local_45c = pKVar3->nDetailType;
  iVar9 = pKVar3->nParticulType;
  iVar10 = pKVar3->nMinItemLevel;
  iVar7 = pKVar3->nMaxItemLevel;
  local_464 = pKVar3->nSeries;
  if ((int)local_464 < 0) {
    local_464 = pDropRate->nSeries;
  }
  local_44c = pKVar3->nEnchasableRate;
  if (local_44c < 0) {
    local_44c = pDropRate->nEnchasableRate;
  }
  local_448 = pKVar3->nMinSocket;
  local_444 = pKVar3->nMaxSocket;
  if ((local_448 < 0) || (local_444 < 0)) {
    local_448 = pDropRate->nMinSocket;
    if (5 < local_448 - 1U) {
      local_448 = 1;
    }
    local_444 = pDropRate->nMaxSocket;
    if (5 < local_444 - 1U) {
      local_444 = 1;
    }
  }
  if (((int)local_464 < 0) && (local_464 = nSeriesValue, 4 < (uint)nSeriesValue)) {
    local_464 = g_Random(5);
  }
  if ((iVar5 == 0) && ((local_468 == 1 || (local_468 == 4)))) {
    local_45c = local_45c + -1;
  }
  if ((fIgnoreLuck == 0) && (0 < nPlayerIndex)) {
                    /* Unresolved local var: int nModifyLuck@[???] */
    if ((::::Player[nPlayerIndex].m_cTeam.m_nFlag == 0) ||
       (iVar6 = ::::Player[nPlayerIndex].m_cTeam.m_nID, iVar6 < 0)) {
      local_460 = 0;
    }
    else {
      local_460 = KTeam::GetAroundTeammateNum(::::g_Team + iVar6,nPlayerIndex);
    }
    local_460 = local_460 + ::::Player[nPlayerIndex].m_nCurLucky;
  }
  else {
    local_460 = 0;
  }
  if ((iVar10 < 0) || (iVar7 < 0)) {
                    /* Unresolved local var: int nMaxLevel@[???]
                       Unresolved local var: int nMinLevel@[???] */
    iVar10 = (nLevelSeed + -1) / pDropRate->nMaxItemLevelScale + 1;
    iVar7 = (nLevelSeed + -1) / pDropRate->nMinItemLevelScale + 1;
    iVar6 = iVar10;
    if (iVar10 < iVar7) {
      iVar6 = iVar7;
      iVar7 = iVar10;
    }
    iVar10 = pDropRate->nMaxItemLevel;
    if (iVar10 < iVar6) {
      iVar6 = iVar10;
    }
    iVar1 = pDropRate->nMinItemLevel;
    if (iVar6 < iVar1) {
      iVar6 = iVar1;
    }
    if (iVar7 < iVar1) {
      iVar7 = iVar1;
    }
    if (iVar10 < iVar7) {
      iVar7 = iVar10;
    }
    iVar10 = iVar6;
    if (iVar6 < iVar7) {
      iVar10 = iVar7;
      iVar7 = iVar6;
    }
    UVar2 = g_Random((iVar10 + 1) - iVar7);
    uVar4 = iVar7 + UVar2;
  }
  else {
    UVar2 = g_Random((iVar7 + 1) - iVar10);
    uVar4 = UVar2 + iVar10;
  }
  nLevel = 1;
  if ((0 < (int)uVar4) && (nLevel = uVar4, 10 < (int)uVar4)) {
    nLevel = 10;
  }
  local_28[0] = 0;
  local_28[1] = 0;
  local_28[2] = 0;
  local_28[3] = 0;
  local_28[4] = 0;
  local_28[5] = 0;
  if (iVar5 == 0) {
    if (local_468 == 0) {
      UVar2 = g_Random(100);
      if (local_44c <= (int)UVar2) goto LAB_08094edb;
    }
    else if (local_468 != 2) goto LAB_08094edb;
                    /* Unresolved local var: int nSocketCount@[???] */
    UVar2 = g_Random((local_444 + 1) - local_448);
                    /* Unresolved local var: int j@[???] */
    if (0 < (int)(UVar2 + local_448)) {
      iVar10 = 0;
      do {
        local_28[iVar10] = 0xffffffff;
        iVar10 = iVar10 + 1;
      } while (UVar2 + local_448 != iVar10);
    }
    local_468 = 2;
  }
  else {
LAB_08094edb:
                    /* Unresolved local var: int nItemMagicNum@[???] */
    UVar2 = g_Random(4);
    iVar10 = 0;
    do {
                    /* Unresolved local var: int j@[???] */
      local_28[iVar10] = ((int)(UVar2 + 3) < iVar10) - 1 & nLevel;
      iVar10 = iVar10 + 1;
    } while (iVar10 != 6);
  }
  pKVar3 = pDropRate->pItemParam;
  if ((((0 < pKVar3[iVar8].arynMagicLevel[0]) || (0 < pKVar3[iVar8].arynMagicLevel[1])) ||
      (0 < pKVar3[iVar8].arynMagicLevel[2])) ||
     (((0 < pKVar3[iVar8].arynMagicLevel[3] || (0 < pKVar3[iVar8].arynMagicLevel[4])) ||
      (0 < pKVar3[iVar8].arynMagicLevel[5])))) {
                    /* Unresolved local var: int j@[???] */
    local_28[1] = pKVar3[iVar8].arynMagicLevel[1];
    local_28[2] = pKVar3[iVar8].arynMagicLevel[2];
    local_28[3] = pKVar3[iVar8].arynMagicLevel[3];
    local_28[4] = pKVar3[iVar8].arynMagicLevel[4];
    local_28[5] = pKVar3[iVar8].arynMagicLevel[5];
    local_28[0] = pKVar3[iVar8].arynMagicLevel[0];
  }
  local_430 = (KPlayer *)0x0;
  if (0 < nPlayerIndex) {
    local_430 = ::::Player + nPlayerIndex;
  }
  local_434._vptr_IItemEnv = (_func_int_varargs **)&PTR_GetEnvMsg_0824d070;
  local_2c = "GenRandomItem";
  iVar5 = KItemSet::Add(&::::ItemSet,iVar5,local_468,local_464,nLevel,local_460,local_45c,iVar9,
                        (int *)local_28,::::g_SubWorldSet.m_nGameVersion,0,&local_434,'\0','\0',0);
  return iVar5;
}

// ============================================================================
// g_LoseSingleItemFromSpecifyDropRate
// Address : 0x080971f0  |  Size: 623 bytes
// Symbol  : _Z35g_LoseSingleItemFromSpecifyDropRateiiP13KItemDropRateiii
// ============================================================================
/* WARNING: Enum "enumItemConsumeMode": Some values do not have unique names */

void g_LoseSingleItemFromSpecifyDropRate
               (int nPosNpcIndex,int nBelongPlayer,KItemDropRate *pDropRate,BOOL bIsIgnoreLuck,
               int nSeries,int nLevel)

{
  KMapPos MapPos;
  KNpc *pKVar1;
  int nItemIdx;
  int iVar2;
  uint uVar3;
  char acStackY_1bc [128];
  anon_struct_dwarf_44a9d2 in_stack_fffffee4;
  anon_struct_dwarf_44a9d2 local_a4;
  int local_38;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  POINT local_20;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nX@[???]
                       Unresolved local var: int nY@[???]
                       Unresolved local var: POINT ptLocal@[???]
                       Unresolved local var: KMapPos Pos@[???]
                       Unresolved local var: KNpc * pNpc@[???]
                       Unresolved local var: int nObj@[???]
                       Unresolved local var: anon_struct.dwarf_339e37 sInfo@[???] */
  if ((pDropRate != (KItemDropRate *)0x0) && (0 < nLevel)) {
    if ((uint)nBelongPlayer < 0x4b0) {
      if (::::Player[nBelongPlayer].m_nIndex < 1) {
        return;
      }
      if (nPosNpcIndex < 1) {
        nPosNpcIndex = ::::Player[nBelongPlayer].m_nIndex;
      }
    }
    else {
      if (nPosNpcIndex < 1) {
        return;
      }
      nBelongPlayer = 0;
      if (::::g_GlobalSetting.m_nMaxNpcCount <= nPosNpcIndex) {
        return;
      }
    }
    nItemIdx = gGenRandomItem(nBelongPlayer,pDropRate,nLevel,bIsIgnoreLuck,nSeries);
    pKVar1 = ::::Npc;
    if (0 < nItemIdx) {
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nPosNpcIndex].m_SubWorldIndex,
                         ::::Npc[nPosNpcIndex].m_RegionIndex,::::Npc[nPosNpcIndex].m_MapX,
                         ::::Npc[nPosNpcIndex].m_MapY,::::Npc[nPosNpcIndex].m_OffX,
                         ::::Npc[nPosNpcIndex].m_OffY,&local_14,&local_18);
      local_20.x = local_14;
      local_20.y = local_18;
      KSubWorld::GetFreeObjPos(::::SubWorld + pKVar1[nPosNpcIndex].m_SubWorldIndex,&local_20);
      local_38 = pKVar1[nPosNpcIndex].m_SubWorldIndex;
      KSubWorld::Mps2Map(::::SubWorld + pKVar1[nPosNpcIndex].m_SubWorldIndex,local_20.x,local_20.y,
                         &local_34,&local_30,&local_2c,&local_28,&local_24);
      KObjSet::MakeObjItemInfo(nItemIdx,&local_a4);
      for (uVar3 = 0; uVar3 < 0x6c; uVar3 = uVar3 + 1) {
        acStackY_1bc[uVar3 + 0xa0] = local_a4.m_szName[uVar3 - 0x1c];
      }
      MapPos.nRegion = local_34;
      MapPos.nSubWorld = local_38;
      MapPos.nMapX = local_30;
      MapPos.nMapY = local_2c;
      MapPos.nOffX = local_28;
      MapPos.nOffY = local_24;
      iVar2 = KObjSet::Add(&::::ObjSet,::::Item[nItemIdx].m_CommonAttrib.nObjIdx,MapPos,
                           in_stack_fffffee4);
      if (iVar2 == -1) {
        KItemSet::Remove(&::::ItemSet,nItemIdx,0,enumItemCMode_Normal,1);
      }
      else if (nBelongPlayer < 1) {
        KObj::SetItemBelong(::::Object + iVar2,-1);
      }
      else {
        KObj::SetItemBelong(::::Object + iVar2,nBelongPlayer);
      }
    }
  }
  return;
}

// ============================================================================
// g_GenItemDropRate
// Address : 0x080ba850  |  Size: 1649 bytes
// Symbol  : _Z17g_GenItemDropRatePKc
// ============================================================================
KItemDropRate * g_GenItemDropRate(LPCSTR szDropIniFile)

{
  BOOL BVar1;
  KItemParam *pnValue;
  int param2;
  int *pnValue_00;
  KItemDropRate *local_a8;
  int local_a4;
  KIniFile local_94;
  char local_3a [32];
  char local_1a [10];
  
                    /* Unresolved local var: KIniFile IniFile@[???] */
  if ((szDropIniFile == (LPCSTR)0x0) || (*szDropIniFile == '\0')) {
    local_a8 = (KItemDropRate *)0x0;
  }
  else {
    KIniFile::KIniFile(&local_94);
                    /* try { // try from 080ba89e to 080bae77 has its CatchHandler @ 080baea9 */
    BVar1 = KIniFile::Load(&local_94,szDropIniFile);
    if (BVar1 == 0) {
      printf(::::L_NPCTEMPLATE_0);
      local_a8 = (KItemDropRate *)0x0;
    }
    else {
                    /* Unresolved local var: KItemDropRate * pnewDrop@[???]
                       Unresolved local var: char[10] szSection@[???]
                       Unresolved local var: KItemParam * pItemParam@[???] */
      local_a8 = operator_new(0x40);
      KIniFile::GetInteger(&local_94,"Main","Count",0,&local_a8->nCount);
      KIniFile::GetInteger(&local_94,"Main","RandRange",0,&local_a8->nMaxRandRate);
      KIniFile::GetInteger(&local_94,"Main","MagicRate",0,&local_a8->nMagicRate);
      KIniFile::GetInteger(&local_94,"Main","MoneyRate",0x14,&local_a8->nMoneyRate);
      KIniFile::GetInteger(&local_94,"Main","MoneyScale",0x32,&local_a8->nMoneyScale);
      KIniFile::GetInteger(&local_94,"Main","MinItemLevelScale",0x14,&local_a8->nMinItemLevelScale);
      KIniFile::GetInteger(&local_94,"Main","MaxItemLevelScale",10,&local_a8->nMaxItemLevelScale);
      KIniFile::GetInteger(&local_94,"Main","MaxItemLevel",10,&local_a8->nMaxItemLevel);
      KIniFile::GetInteger(&local_94,"Main","MinItemLevel",1,&local_a8->nMinItemLevel);
      KIniFile::GetInteger(&local_94,"Main","Series",-1,&local_a8->nSeries);
      KIniFile::GetInteger(&local_94,"Main","EnchasableRate",0,&local_a8->nEnchasableRate);
      KIniFile::GetInteger(&local_94,"Main","MinSocket",1,&local_a8->nMinSocket);
      KIniFile::GetInteger(&local_94,"Main","MaxSocket",1,&local_a8->nMaxSocket);
      KIniFile::GetInteger(&local_94,"Main","IsTeamShare",0,&local_a8->bIsTeamShare);
      szDropIniFile = "Main";
      KIniFile::GetInteger(&local_94,"Main","TeamShareRate",0,&local_a8->nTeamShareRate);
      if (local_a8->nCount < 1) {
        operator_delete(local_a8);
        local_a8 = (KItemDropRate *)0x0;
      }
      else {
        pnValue = operator_new__(local_a8->nCount * 0x44);
                    /* Unresolved local var: int i@[???] */
        local_a8->pItemParam = pnValue;
        if (0 < local_a8->nCount) {
          local_a4 = 0;
          while( true ) {
                    /* Unresolved local var: char[32] szMagicKey@[???] */
            local_a4 = local_a4 + 1;
            sprintf(local_1a,"%d",local_a4);
            KIniFile::GetInteger(&local_94,local_1a,"Genre",0,&pnValue->nGenre);
            KIniFile::GetInteger(&local_94,local_1a,"Quality",0,&pnValue->nQuality);
            KIniFile::GetInteger(&local_94,local_1a,"Detail",0,&pnValue->nDetailType);
            KIniFile::GetInteger(&local_94,local_1a,"Particular",0,&pnValue->nParticulType);
            KIniFile::GetInteger(&local_94,local_1a,"RandRate",0,&pnValue->nRate);
            KIniFile::GetInteger(&local_94,local_1a,"MinItemLevel",-1,&pnValue->nMinItemLevel);
            KIniFile::GetInteger(&local_94,local_1a,"MaxItemLevel",-1,&pnValue->nMaxItemLevel);
            KIniFile::GetInteger(&local_94,local_1a,"Series",-1,&pnValue->nSeries);
            pnValue_00 = &pnValue->nEnchasableRate;
            KIniFile::GetInteger(&local_94,local_1a,"EnchasableRate",-1,pnValue_00);
            KIniFile::GetInteger(&local_94,local_1a,"MinSocket",-1,&pnValue->nMinSocket);
            KIniFile::GetInteger(&local_94,local_1a,"MaxSocket",-1,&pnValue->nMaxSocket);
            param2 = 0;
            while( true ) {
              param2 = param2 + 1;
              sprintf(local_3a,"MagicLevel%d",param2);
              szDropIniFile = local_1a;
              KIniFile::GetInteger(&local_94,szDropIniFile,local_3a,0,pnValue_00 + 3);
              if (param2 == 6) break;
                    /* Unresolved local var: int j@[???] */
              pnValue_00 = pnValue_00 + 1;
            }
            if (local_a8->nCount <= local_a4) break;
            pnValue = pnValue + 1;
          }
        }
      }
    }
    KIniFile::~KIniFile(&local_94,(int)szDropIniFile);
  }
  return local_a8;
}

// ============================================================================
// g_GetItemDropRate
// Address : 0x080baed0  |  Size: 290 bytes
// Symbol  : _Z17g_GetItemDropRatePc
// ============================================================================
KItemDropRate * g_GetItemDropRate(char *szDropIniFile)

{
  bool bVar1;
  KItemDropRate *pKVar2;
  LPSTR pCVar3;
  KItemDropRateNode local_270;
  KItemDropRateNode local_1a4;
  char local_d8 [200];
  
                    /* Unresolved local var: char[200] szDropRateFile@[???]
                       Unresolved local var: KItemDropRateNode DropNode@[???] */
  if ((szDropIniFile != (char *)0x0) && (*szDropIniFile != '\0')) {
    g_StrCpyLen(local_d8,szDropIniFile,200);
                    /* Unresolved local var: int offset@[???]
                       Unresolved local var: char ch@[???] */
    if (local_d8[0] != '\0') {
      pCVar3 = local_d8;
      do {
        if ((byte)(local_d8[0] + 0xbfU) < 0x1a) {
          *pCVar3 = local_d8[0] + ' ';
        }
        local_d8[0] = pCVar3[1];
        pCVar3 = pCVar3 + 1;
      } while (local_d8[0] != '\0');
    }
    local_1a4.m_pItemDropRate = (KItemDropRate *)0x0;
    strcpy(local_1a4.m_szFileName,local_d8);
    bVar1 = BinSTree<KItemDropRateNode>::Find(&::::g_ItemDropRateBinTree,&local_1a4);
    if (bVar1) {
      return local_1a4.m_pItemDropRate;
    }
                    /* try { // try from 080baf7f to 080baf83 has its CatchHandler @ 080bafe2 */
    pKVar2 = g_GenItemDropRate(local_d8);
    if (pKVar2 != (KItemDropRate *)0x0) {
                    /* Unresolved local var: KItemDropRateNode newDropNode@[???] */
      local_270.m_pItemDropRate = (KItemDropRate *)0x0;
      strcpy(local_270.m_szFileName,local_d8);
      local_270.m_pItemDropRate = pKVar2;
                    /* try { // try from 080bafbd to 080bafc1 has its CatchHandler @ 080bafea */
      BinSTree<KItemDropRateNode>::Insert(&::::g_ItemDropRateBinTree,&local_270);
      return local_270.m_pItemDropRate;
    }
                    /* try { // try from 080bafd8 to 080bafdc has its CatchHandler @ 080bafe2 */
    printf("Open DropRateFile %s Error!!!!\n",local_d8);
  }
                    /* Unresolved local var: KItemDropRate * pRate@[???] */
  return (KItemDropRate *)0x0;
}
