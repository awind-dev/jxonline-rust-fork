/*
 * KNpcSet
 * Quan ly NPC, ma tran quan he PK (toan bo 27 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_4ea97b6981f3e32e96b7a66b299650cec916b94e9b52cd94b9827318576f7fd7)
 * Functions: 27/27 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080b4f60  (  30 bytes)  KNpcSet::IsNpcExist  [ok]
// 0x080b4f80  ( 178 bytes)  KNpcSet::GenOneRelation  [ok]
// 0x080b5040  ( 157 bytes)  KNpcSet::GenRelationTable  [ok]
// 0x080b50e0  (  36 bytes)  KNpcSet::FindFree  [ok]
// 0x080b5110  ( 402 bytes)  KNpcSet::GetDistanceSquare  [ok]
// 0x080b52b0  (  64 bytes)  KNpcSet::SearchID  [ok]
// 0x080b52f0  ( 484 bytes)  KNpcSet::GetDistance  [ok]
// 0x080b54e0  ( 113 bytes)  KNpcSet::SearchName  [ok]
// 0x080b5560  ( 288 bytes)  KNpcSet::LoadPlayerBaseValue  [ok]
// 0x080b5680  ( 391 bytes)  KNpcSet::SyncNpc2Player  [ok]
// 0x080b5810  (  91 bytes)  KNpcSet::ClearActivateFlagOfAllNpc  [ok]
// 0x080b5870  (  52 bytes)  KNpcSet::GetNextIdx  [ok]
// 0x080b58b0  ( 115 bytes)  KNpcSet::SearchNameID  [ok]
// 0x080b5930  ( 204 bytes)  KNpcSet::AttatchID  [ok]
// 0x080b5a00  (  67 bytes)  KNpcSet::SetID  [ok]
// 0x080b5a50  ( 458 bytes)  KNpcSet::Add  [ok]
// 0x080b5c20  ( 182 bytes)  KNpcSet::Add  [ok]
// 0x080b5ce0  ( 988 bytes)  KNpcSet::Add  [ok]
// 0x080b60c0  ( 773 bytes)  KNpcSet::Remove  [ok]
// 0x080b63d0  (1045 bytes)  KNpcSet::GetRelation  [ok]
// 0x080b67f0  ( 752 bytes)  KNpcSet::GetRelation  [ok]
// 0x080b6ae0  ( 468 bytes)  KNpcSet::RemoveAll  [ok]
// 0x080b6cc0  ( 294 bytes)  KNpcSet::GetReplaceName  [ok]
// 0x080b6df0  (  95 bytes)  KNpcSet::LoadReplaceName  [ok]
// 0x080b6e50  (1849 bytes)  KNpcSet::Init  [ok]
// 0x080b7590  ( 485 bytes)  KNpcSet::KNpcSet  [ok]
// 0x080b7780  ( 485 bytes)  KNpcSet::KNpcSet  [ok]

// ============================================================================
// KNpcSet::IsNpcExist
// Address : 0x080b4f60  |  Size: 30 bytes
// Symbol  : _ZN7KNpcSet10IsNpcExistEim
// ============================================================================
/* DWARF original prototype: BOOL IsNpcExist(KNpcSet * this, int nIdx, DWORD dwId) */

BOOL __thiscall KNpcSet::IsNpcExist(KNpcSet *this,int nIdx,DWORD dwId)

{
  return (uint)(::::Npc[nIdx].m_dwID == dwId);
}

// ============================================================================
// KNpcSet::GenOneRelation
// Address : 0x080b4f80  |  Size: 178 bytes
// Symbol  : _ZN7KNpcSet14GenOneRelationE7NPCKINDS0_7NPCCAMPS1_
// ============================================================================
/* DWARF original prototype: NPC_RELATION GenOneRelation(KNpcSet * this, NPCKIND Kind1, NPCKIND
   Kind2, NPCCAMP Camp1, NPCCAMP Camp2) */

NPC_RELATION __thiscall
KNpcSet::GenOneRelation(KNpcSet *this,NPCKIND Kind1,NPCKIND Kind2,NPCCAMP Camp1,NPCCAMP Camp2)

{
  NPC_RELATION NVar1;
  
  if ((Kind1 == kind_dialoger) || (Kind2 == kind_dialoger)) {
    NVar1 = relation_dialog;
  }
  else if ((Camp1 == camp_event) || (Camp2 == camp_event)) {
    NVar1 = relation_none;
  }
  else if ((((Camp1 == camp_begin) && (Camp2 == camp_animal)) ||
           ((Camp1 == camp_animal && (Camp2 == camp_begin)))) ||
          (((Camp1 != camp_begin && (Camp2 != camp_begin)) &&
           (((Kind1 - kind_player < 2 &&
             ((Kind2 - kind_player < 2 && ((Camp1 == camp_free || (Camp2 == camp_free)))))) ||
            (Camp1 != Camp2)))))) {
    NVar1 = relation_enemy;
  }
  else {
    NVar1 = relation_ally;
  }
  return NVar1;
}

// ============================================================================
// KNpcSet::GenRelationTable
// Address : 0x080b5040  |  Size: 157 bytes
// Symbol  : _ZN7KNpcSet16GenRelationTableEv
// ============================================================================
/* DWARF original prototype: int GenRelationTable(KNpcSet * this) */

int __thiscall KNpcSet::GenRelationTable(KNpcSet *this)

{
  NPC_RELATION NVar1;
  NPCCAMP Camp2;
  NPCCAMP NVar2;
  uchar (*pauVar3) [7];
  NPCCAMP Camp1;
  int nKind1;
  int nKind2;
  
                    /* Unresolved local var: int nCamp1@[???]
                       Unresolved local var: int nCamp2@[???] */
  nKind1 = 0;
  do {
    nKind2 = 0;
    do {
      Camp1 = camp_begin;
      do {
        pauVar3 = this->m_RelationTable[nKind1][nKind2] + Camp1;
        Camp2 = camp_begin;
        do {
          NVar2 = Camp2 + camp_justice;
          NVar1 = GenOneRelation(this,nKind1,nKind2,Camp1,Camp2);
          (*pauVar3)[0] = (uchar)NVar1;
          pauVar3 = (uchar (*) [7])(*pauVar3 + 1);
          Camp2 = NVar2;
        } while (NVar2 != camp_num);
        Camp1 = Camp1 + camp_justice;
      } while (Camp1 != camp_num);
      nKind2 = nKind2 + 1;
    } while (nKind2 != 7);
    nKind1 = nKind1 + 1;
  } while (nKind1 != 7);
  return 1;
}

// ============================================================================
// KNpcSet::FindFree
// Address : 0x080b50e0  |  Size: 36 bytes
// Symbol  : _ZN7KNpcSet8FindFreeEv
// ============================================================================
/* DWARF original prototype: int FindFree(KNpcSet * this) */

int __thiscall KNpcSet::FindFree(KNpcSet *this)

{
  KLinkNode *pKVar1;
  
  if (((this->m_FreeIdx).m_nSize < 1) ||
     (pKVar1 = (this->m_FreeIdx).pNode, pKVar1 == (KLinkNode *)0x0)) {
    return 0;
  }
  return pKVar1->nNext;
}

// ============================================================================
// KNpcSet::GetDistanceSquare
// Address : 0x080b5110  |  Size: 402 bytes
// Symbol  : _ZN7KNpcSet17GetDistanceSquareEii
// ============================================================================
int KNpcSet::GetDistanceSquare(int nIdx1,int nIdx2)

{
  int iVar1;
  uint uVar2;
  uint uVar3;
  int iVar4;
  int iVar5;
  
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nSubWorldIndex@[???] */
  if ((((0 < nIdx1) && (nIdx1 < ::::g_GlobalSetting.m_nMaxNpcCount)) && (0 < nIdx2)) &&
     (nIdx2 < ::::g_GlobalSetting.m_nMaxNpcCount)) {
    iVar4 = ::::Npc[nIdx1].m_SubWorldIndex;
    if (iVar4 != ::::Npc[nIdx2].m_SubWorldIndex) {
      return -1;
    }
    iVar5 = ::::Npc[nIdx1].m_RegionIndex;
    if ((-1 < iVar5) && (iVar1 = ::::Npc[nIdx2].m_RegionIndex, -1 < iVar1)) {
      if (iVar5 == iVar1) {
                    /* Unresolved local var: int XOff@[???]
                       Unresolved local var: int YOff@[???] */
        iVar5 = (::::Npc[nIdx1].m_OffX - ::::Npc[nIdx2].m_OffX >> 10) +
                (::::Npc[nIdx1].m_MapX - ::::Npc[nIdx2].m_MapX) * ::::SubWorld[iVar4].m_nCellWidth;
        iVar4 = (::::Npc[nIdx1].m_OffY - ::::Npc[nIdx2].m_OffY >> 10) +
                (::::Npc[nIdx1].m_MapY - ::::Npc[nIdx2].m_MapY) * ::::SubWorld[iVar4].m_nCellHeight;
        return iVar4 * iVar4 + iVar5 * iVar5;
      }
      uVar2 = ::::SubWorld[iVar4].m_Region[iVar5].m_RegionID;
      uVar3 = ::::SubWorld[iVar4].m_Region[iVar1].m_RegionID;
      iVar5 = ((::::Npc[nIdx1].m_MapX - ::::Npc[nIdx2].m_MapX) +
              ((uVar2 & 0xffff) - (uVar3 & 0xffff)) * 0x10) * ::::SubWorld[iVar4].m_nCellWidth +
              (::::Npc[nIdx1].m_OffX - ::::Npc[nIdx2].m_OffX >> 10);
      iVar4 = ((::::Npc[nIdx1].m_MapY - ::::Npc[nIdx2].m_MapY) +
              ((uVar2 >> 0x10) - (uVar3 >> 0x10)) * 0x20) * ::::SubWorld[iVar4].m_nCellHeight +
              (::::Npc[nIdx1].m_OffY - ::::Npc[nIdx2].m_OffY >> 10);
      iVar4 = iVar4 * iVar4 + iVar5 * iVar5;
      if (-1 < iVar4) {
        return iVar4;
      }
    }
  }
                    /* Unresolved local var: int dX@[???]
                       Unresolved local var: int dY@[???]
                       Unresolved local var: int region1@[???]
                       Unresolved local var: int region2@[???] */
  return -1;
}

// ============================================================================
// KNpcSet::SearchID
// Address : 0x080b52b0  |  Size: 64 bytes
// Symbol  : _ZN7KNpcSet8SearchIDEm
// ============================================================================
/* DWARF original prototype: int SearchID(KNpcSet * this, DWORD dwID) */

int __thiscall KNpcSet::SearchID(KNpcSet *this,DWORD dwID)

{
  _Rb_tree_node_base *p_Var1;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_int>_> local_c;
  
                    /* Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_long_unsigned_int,_int>_> it@[???] */
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_int>,std::_Select1st<std::pair<const_long_unsigned_int,_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_int>_>_>
  ::find(&local_c,&(this->m_mapNpcID2Index)._M_t,&dwID);
  p_Var1 = (_Rb_tree_node_base *)0x0;
  if (local_c._M_node != &(this->m_mapNpcID2Index)._M_t._M_impl._M_header) {
    p_Var1 = local_c._M_node[1]._M_parent;
  }
  return (int)p_Var1;
}

// ============================================================================
// KNpcSet::GetDistance
// Address : 0x080b52f0  |  Size: 484 bytes
// Symbol  : _ZN7KNpcSet11GetDistanceEii
// ============================================================================
int KNpcSet::GetDistance(int nIdx1,int nIdx2)

{
  int iVar1;
  int nR;
  double __x;
  double dVar2;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nRet@[???] */
  if ((((0 < nIdx1) && (nIdx1 < ::::g_GlobalSetting.m_nMaxNpcCount)) && (0 < nIdx2)) &&
     (nIdx2 < ::::g_GlobalSetting.m_nMaxNpcCount)) {
    iVar1 = ::::Npc[nIdx1].m_SubWorldIndex;
    if (iVar1 != ::::Npc[nIdx2].m_SubWorldIndex) {
      return -1;
    }
    nR = ::::Npc[nIdx1].m_RegionIndex;
    if ((-1 < nR) && (-1 < ::::Npc[nIdx2].m_RegionIndex)) {
      if (nR == ::::Npc[nIdx2].m_RegionIndex) {
                    /* Unresolved local var: int XOff@[???]
                       Unresolved local var: int YOff@[???] */
        local_1c = (::::Npc[nIdx1].m_OffX - ::::Npc[nIdx2].m_OffX >> 10) +
                   (::::Npc[nIdx1].m_MapX - ::::Npc[nIdx2].m_MapX) *
                   ::::SubWorld[iVar1].m_nCellWidth;
        local_20 = (::::Npc[nIdx1].m_OffY - ::::Npc[nIdx2].m_OffY >> 10) +
                   (::::Npc[nIdx1].m_MapY - ::::Npc[nIdx2].m_MapY) *
                   ::::SubWorld[iVar1].m_nCellHeight;
      }
      else {
        KSubWorld::Map2Mps(::::SubWorld + iVar1,nR,::::Npc[nIdx1].m_MapX,::::Npc[nIdx1].m_MapY,
                           ::::Npc[nIdx1].m_OffX,::::Npc[nIdx1].m_OffY,&local_14,&local_18);
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nIdx2].m_SubWorldIndex,
                           ::::Npc[nIdx2].m_RegionIndex,::::Npc[nIdx2].m_MapX,::::Npc[nIdx2].m_MapY,
                           ::::Npc[nIdx2].m_OffX,::::Npc[nIdx2].m_OffY,&local_1c,&local_20);
        local_1c = local_1c - local_14;
        local_20 = local_20 - local_18;
      }
      __x = (double)(local_20 * local_20 + local_1c * local_1c);
      dVar2 = SQRT(__x);
      if (NAN(dVar2)) {
        dVar2 = sqrt(__x);
      }
      return (int)ROUND(dVar2);
    }
  }
                    /* Unresolved local var: int X1@[???]
                       Unresolved local var: int Y1@[???]
                       Unresolved local var: int X2@[???]
                       Unresolved local var: int Y2@[???] */
  return -1;
}

// ============================================================================
// KNpcSet::SearchName
// Address : 0x080b54e0  |  Size: 113 bytes
// Symbol  : _ZN7KNpcSet10SearchNameEPKc
// ============================================================================
/* DWARF original prototype: int SearchName(KNpcSet * this, LPCSTR szName) */

int __thiscall KNpcSet::SearchName(KNpcSet *this,LPCSTR szName)

{
  KLinkNode *pKVar1;
  BOOL BVar2;
  int iVar3;
  
                    /* Unresolved local var: int nIdx@[???] */
  iVar3 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return 0;
    }
    BVar2 = g_StrCmp(::::Npc[iVar3].Name,szName);
    if (BVar2 != 0) break;
    if (iVar3 < 0) {
      return 0;
    }
  }
  return iVar3;
}

// ============================================================================
// KNpcSet::LoadPlayerBaseValue
// Address : 0x080b5560  |  Size: 288 bytes
// Symbol  : _ZN7KNpcSet19LoadPlayerBaseValueEPKc
// ============================================================================
/* DWARF original prototype: void LoadPlayerBaseValue(KNpcSet * this, LPCSTR szFile) */

void __thiscall KNpcSet::LoadPlayerBaseValue(KNpcSet *this,LPCSTR szFile)

{
  char *__in_chrg;
  KIniFile local_64;
  
                    /* Unresolved local var: KIniFile File@[???] */
  KIniFile::KIniFile(&local_64);
                    /* try { // try from 080b5580 to 080b565e has its CatchHandler @ 080b566e */
  KIniFile::Load(&local_64,szFile);
  KIniFile::GetInteger(&local_64,"Common","HurtFrame",0xc,&(this->m_cPlayerBaseValue).nHurtFrame);
  KIniFile::GetInteger(&local_64,"Common","RunSpeed",10,&(this->m_cPlayerBaseValue).nRunSpeed);
  KIniFile::GetInteger(&local_64,"Common","WalkSpeed",5,&(this->m_cPlayerBaseValue).nWalkSpeed);
  KIniFile::GetInteger
            (&local_64,"Common","AttackFrame",0x12,&(this->m_cPlayerBaseValue).nAttackFrame);
  __in_chrg = "Common";
  KIniFile::GetInteger(&local_64,"Common","CastFrame",0x12,&(this->m_cPlayerBaseValue).nCastFrame);
  KIniFile::Clear(&local_64);
  KIniFile::~KIniFile(&local_64,(int)__in_chrg);
  return;
}

// ============================================================================
// KNpcSet::SyncNpc2Player
// Address : 0x080b5680  |  Size: 391 bytes
// Symbol  : _ZN7KNpcSet14SyncNpc2PlayerEmii
// ============================================================================
/* DWARF original prototype: BOOL SyncNpc2Player(KNpcSet * this, DWORD dwNpcID, int nPlayerIdx, BOOL
   bOnlyState) */

BOOL __thiscall KNpcSet::SyncNpc2Player(KNpcSet *this,DWORD dwNpcID,int nPlayerIdx,BOOL bOnlyState)

{
  KNpc *this_00;
  int iVar1;
  BOOL BVar2;
  undefined1 local_20 [7];
  DWORD local_19;
  undefined1 local_15;
  DWORD local_14;
  
                    /* Unresolved local var: int nNpcIdx@[???]
                       Unresolved local var: KNpc * pNpc@[???] */
  iVar1 = SearchID(this,dwNpcID);
  if (0 < iVar1) {
    this_00 = ::::Npc + iVar1;
    BVar2 = KNpc::IsHide4Npc(this_00,::::Player[nPlayerIdx].m_nIndex);
    if (((BVar2 == 0) && (this_00->m_eDoing != do_death)) && (this_00->m_eDoing != do_revive)) {
      if (bOnlyState == 0) {
        KNpc::SendSyncData(this_00,::::Player + nPlayerIdx);
      }
      if (this_00->m_dwTmpCamp != 0) {
        KNpc::SyncTmpCamp(this_00,::::Player + nPlayerIdx);
      }
      if ((this_00->m_nStateChanged != 0) || ((bOnlyState == 0 && (5 < this_00->m_nLowestStatePos)))
         ) {
        return 1;
      }
                    /* Unresolved local var: NPC_SYNC_STATEINFO StateInfo@[???] */
      local_20[0] = 0x7a;
                    /* Unresolved local var: int i@[???] */
      iVar1 = 1;
      local_19 = this_00->m_dwID;
      do {
        while ((this_00->m_Kind != 1 || (::::Player[this_00->m_nPlayerIdx].m_bIsSyncAura == 1))) {
          local_20[iVar1] = (char)this_00->m_sStateInfo[iVar1 + -1].nStateID;
          iVar1 = iVar1 + 1;
          if (iVar1 == 7) goto LAB_080b5798;
        }
        local_20[iVar1] = 0;
        iVar1 = iVar1 + 1;
      } while (iVar1 != 7);
LAB_080b5798:
      KPlayer::SendData(::::Player + nPlayerIdx,local_20,0xb);
      return 1;
    }
  }
                    /* Unresolved local var: NPC_REQUEST_FAIL RequestFail@[???] */
  local_15 = 0x8a;
  local_14 = dwNpcID;
  KPlayer::SendData(::::Player + nPlayerIdx,&local_15,5);
  return 0;
}

// ============================================================================
// KNpcSet::ClearActivateFlagOfAllNpc
// Address : 0x080b5810  |  Size: 91 bytes
// Symbol  : _ZN7KNpcSet25ClearActivateFlagOfAllNpcEv
// ============================================================================
/* DWARF original prototype: void ClearActivateFlagOfAllNpc(KNpcSet * this) */

void __thiscall KNpcSet::ClearActivateFlagOfAllNpc(KNpcSet *this)

{
  KLinkNode *pKVar1;
  KNpc *pKVar2;
  int iVar3;
  
                    /* Unresolved local var: int nIdx@[DW_OP_reg2(EDX)] */
  pKVar2 = ::::Npc;
  if (((0 < (this->m_UseIdx).m_nSize) &&
      (pKVar1 = (this->m_UseIdx).pNode, pKVar1 != (KLinkNode *)0x0)) &&
     (iVar3 = pKVar1->nNext, iVar3 != 0)) {
    while ((pKVar2[iVar3].m_bActivateFlag = 0, -1 < iVar3 && (iVar3 < (this->m_UseIdx).m_nSize))) {
      pKVar1 = (this->m_UseIdx).pNode;
      if (pKVar1 == (KLinkNode *)0x0) {
        return;
      }
      iVar3 = pKVar1[iVar3].nNext;
      if (iVar3 == 0) {
        return;
      }
    }
  }
  return;
}

// ============================================================================
// KNpcSet::GetNextIdx
// Address : 0x080b5870  |  Size: 52 bytes
// Symbol  : _ZN7KNpcSet10GetNextIdxEi
// ============================================================================
/* DWARF original prototype: int GetNextIdx(KNpcSet * this, int nIdx) */

int __thiscall KNpcSet::GetNextIdx(KNpcSet *this,int nIdx)

{
  KLinkNode *pKVar1;
  
  if ((((nIdx < 0) || (::::g_GlobalSetting.m_nMaxNpcCount <= nIdx)) ||
      ((this->m_UseIdx).m_nSize <= nIdx)) ||
     (pKVar1 = (this->m_UseIdx).pNode, pKVar1 == (KLinkNode *)0x0)) {
    return 0;
  }
  return pKVar1[nIdx].nNext;
}

// ============================================================================
// KNpcSet::SearchNameID
// Address : 0x080b58b0  |  Size: 115 bytes
// Symbol  : _ZN7KNpcSet12SearchNameIDEm
// ============================================================================
/* DWARF original prototype: int SearchNameID(KNpcSet * this, DWORD dwID) */

int __thiscall KNpcSet::SearchNameID(KNpcSet *this,DWORD dwID)

{
  KLinkNode *pKVar1;
  DWORD DVar2;
  int iVar3;
  
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: DWORD dwNameID@[???] */
  iVar3 = 0;
  while( true ) {
    if ((this->m_UseIdx).m_nSize <= iVar3) {
      return 0;
    }
    pKVar1 = (this->m_UseIdx).pNode;
    if (pKVar1 == (KLinkNode *)0x0) {
      return 0;
    }
    iVar3 = pKVar1[iVar3].nNext;
    if (iVar3 == 0) {
      return 0;
    }
    if ((::::Npc[iVar3].m_Kind == 1) &&
       (DVar2 = g_HashString2Id(::::Npc[iVar3].Name), DVar2 == dwID)) break;
    if (iVar3 < 0) {
      return 0;
    }
  }
  return iVar3;
}

// ============================================================================
// KNpcSet::AttatchID
// Address : 0x080b5930  |  Size: 204 bytes
// Symbol  : _ZN7KNpcSet9AttatchIDEim
// ============================================================================
/* DWARF original prototype: BOOL AttatchID(KNpcSet * this, int nNpcIdx, DWORD dwID) */

BOOL __thiscall KNpcSet::AttatchID(KNpcSet *this,int nNpcIdx,DWORD dwID)

{
  BOOL BVar1;
  KNpc *__k;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_int>_> local_28;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_int>_> local_24 [3];
  pair<const_long_unsigned_int,int> local_18;
  
  if ((nNpcIdx < 1) || (::::g_GlobalSetting.m_nMaxNpcCount <= nNpcIdx)) {
    BVar1 = 0;
  }
  else {
    ::::Npc[nNpcIdx].m_dwID = dwID;
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_int>_> __i@[???] */
    __k = ::::Npc + nNpcIdx;
    std::
    _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_int>,std::_Select1st<std::pair<const_long_unsigned_int,_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_int>_>_>
    ::lower_bound(local_24,&(this->m_mapNpcID2Index)._M_t,&__k->m_dwID);
    if (&(this->m_mapNpcID2Index)._M_t._M_impl._M_header == local_24[0]._M_node) {
      local_18.first = __k->m_dwID;
    }
    else {
      local_18.first = __k->m_dwID;
      if (local_24[0]._M_node[1]._M_color <= local_18.first) {
        local_24[0]._M_node[1]._M_parent = (_Rb_tree_node_base *)nNpcIdx;
        return 1;
      }
    }
    local_18.second = 0;
    std::
    _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_int>,std::_Select1st<std::pair<const_long_unsigned_int,_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_int>_>_>
    ::insert_unique(&local_28,&(this->m_mapNpcID2Index)._M_t,local_24[0],&local_18);
    local_28._M_node[1]._M_parent = (_Rb_tree_node_base *)nNpcIdx;
    BVar1 = 1;
  }
  return BVar1;
}

// ============================================================================
// KNpcSet::SetID
// Address : 0x080b5a00  |  Size: 67 bytes
// Symbol  : _ZN7KNpcSet5SetIDEi
// ============================================================================
/* DWARF original prototype: void SetID(KNpcSet * this, int nIndex) */

void __thiscall KNpcSet::SetID(KNpcSet *this,int nIndex)

{
  if ((nIndex < 1) || (::::g_GlobalSetting.m_nMaxNpcCount <= nIndex)) {
    return;
  }
  AttatchID(this,nIndex,this->m_dwIDCreator);
  this->m_dwIDCreator = this->m_dwIDCreator + 1;
  return;
}

// ============================================================================
// KNpcSet::Add
// Address : 0x080b5a50  |  Size: 458 bytes
// Symbol  : _ZN7KNpcSet3AddEiiiiiiii7NPCKIND
// ============================================================================
/* DWARF original prototype: int Add(KNpcSet * this, int nSeries, int nNpcSettingIdxInfo, int
   nSubWorld, int nRegion, int nMapX, int nMapY, int nOffX, int nOffY, NPCKIND eNpcKind) */

int __thiscall
KNpcSet::Add(KNpcSet *this,int nSeries,int nNpcSettingIdxInfo,int nSubWorld,int nRegion,int nMapX,
            int nMapY,int nOffX,int nOffY,NPCKIND eNpcKind)

{
  KNpc *pKVar1;
  int nIdx;
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nNpcSettingIdx@[???]
                       Unresolved local var: int nLevel@[???] */
  nIdx = FindFree(this);
  if (nIdx == 0) {
    puts(::::L_NPCSET_9);
    return 0;
  }
  ::::Npc[nIdx].m_Index = nIdx;
  KNpcGold::Init(&::::Npc[nIdx].m_cGold,nIdx);
  ::::Npc[nIdx].m_SkillList.m_nNpcIndex = nIdx;
  KNpc::Load(::::Npc + nIdx,nNpcSettingIdxInfo >> 0x10,nNpcSettingIdxInfo & 0xffff,nSeries);
  pKVar1 = ::::Npc;
  if (eNpcKind < kind_num) {
    ::::Npc[nIdx].m_Kind = eNpcKind;
  }
  pKVar1[nIdx].m_SubWorldIndex = nSubWorld;
  pKVar1[nIdx].m_RegionIndex = nRegion;
  pKVar1[nIdx].m_MapX = nMapX;
  pKVar1[nIdx].m_MapY = nMapY;
  pKVar1[nIdx].m_OffX = nOffX;
  pKVar1[nIdx].m_OffY = nOffY;
  KSubWorld::Map2Mps(::::SubWorld + nSubWorld,nRegion,nMapX,nMapY,nOffX,nOffY,
                     &::::Npc[nIdx].m_OriginX,&::::Npc[nIdx].m_OriginY);
  SetID(this,nIdx);
  KLinkArray::Remove(&this->m_FreeIdx,nIdx);
  KLinkArray::Insert(&this->m_UseIdx,nIdx);
  KRegion::AddNpc(::::SubWorld[nSubWorld].m_Region + nRegion,::::SubWorld + nSubWorld,nIdx);
  KRegion::AddRef(::::SubWorld[nSubWorld].m_Region + nRegion,nMapX,nMapY,obj_npc);
  return nIdx;
}

// ============================================================================
// KNpcSet::Add
// Address : 0x080b5c20  |  Size: 182 bytes
// Symbol  : _ZN7KNpcSet3AddEiiiii7NPCKIND
// ============================================================================
/* DWARF original prototype: int Add(KNpcSet * this, int nSeries, int nNpcSettingIdxInfo, int
   nSubWorld, int nMpsX, int nMpsY, NPCKIND eNpcKind) */

int __thiscall
KNpcSet::Add(KNpcSet *this,int nSeries,int nNpcSettingIdxInfo,int nSubWorld,int nMpsX,int nMpsY,
            NPCKIND eNpcKind)

{
  int iVar1;
  int nOffY;
  int nOffX;
  int nMapY;
  int nMapX;
  int local_c;
  
                    /* Unresolved local var: int nRegion@[???] */
  if ((-1 < nSubWorld) && (nSubWorld < ::::g_GlobalSetting.m_nMaxSubWorldCount)) {
    KSubWorld::Mps2Map(::::SubWorld + nSubWorld,nMpsX,nMpsY,&local_c,&nMapX,&nMapY,&nOffX,&nOffY);
    if (-1 < local_c) {
      iVar1 = Add(this,nSeries,nNpcSettingIdxInfo,nSubWorld,local_c,nMapX,nMapY,nOffX,nOffY,eNpcKind
                 );
      return iVar1;
    }
  }
  return 0;
}

// ============================================================================
// KNpcSet::Add
// Address : 0x080b5ce0  |  Size: 988 bytes
// Symbol  : _ZN7KNpcSet3AddEiPvi
// ============================================================================
/* DWARF original prototype: int Add(KNpcSet * this, int nSubWorld, void * pNpcInfo, BOOL
   bUseMapListSetting) */

int __thiscall KNpcSet::Add(KNpcSet *this,int nSubWorld,void *pNpcInfo,BOOL bUseMapListSetting)

{
  char *lpDest;
  char cVar1;
  short sVar2;
  KNpc *pKVar3;
  int iVar4;
  DWORD DVar5;
  LPCSTR lpSrc;
  BOOL BVar6;
  int iVar7;
  KNpc *pKVar8;
  int nRet;
  SEXPORT_NPC_DATA local_7c;
  
                    /* Unresolved local var: KSPNpc * pKSNpcInfo@[???]
                       Unresolved local var: int nMpsX@[???]
                       Unresolved local var: int nMpsY@[???]
                       Unresolved local var: int nNpcSettingIdxInfo@[???] */
  iVar4 = Add(this,(uint)*(byte *)((int)pNpcInfo + 0x39),
              CONCAT22(*(undefined2 *)pNpcInfo,*(undefined2 *)((int)pNpcInfo + 0x30)),nSubWorld,
              *(int *)((int)pNpcInfo + 4),*(int *)((int)pNpcInfo + 8),
              (int)*(short *)((int)pNpcInfo + 0x36));
  pKVar8 = ::::Npc;
  if (iVar4 != 0) {
    ::::Npc[iVar4].m_TrapScriptID = 0;
    lpDest = pKVar8[iVar4].Name;
    g_StrCpyLen(lpDest,(LPCSTR)((int)pNpcInfo + 0x10),0x20);
    DVar5 = g_FileName2Id(lpDest);
    pKVar3 = ::::Npc;
    pKVar8[iVar4].m_dwNameID = DVar5;
    sVar2 = *(short *)((int)pNpcInfo + 0x36);
    pKVar3[iVar4].m_Kind = (int)sVar2;
    if ((int)sVar2 == 3) {
      iVar7 = pKVar3[iVar4].m_SubWorldIndex;
      if ((iVar7 < 0) || (::::g_GlobalSetting.m_nMaxSubWorldCount <= iVar7)) {
        iVar7 = 0;
      }
      else {
        iVar7 = ::::SubWorld[iVar7].m_SubWorldID;
      }
      DVar5 = KGlobalValue::GetNpcPermitDialogInfo(&::::g_GlobalSetting,pKVar3[iVar4].Name,iVar7);
      pKVar8 = ::::Npc;
      pKVar3[iVar4].m_dwPermitDialogInfo = DVar5;
    }
    else {
      pKVar3[iVar4].m_dwPermitDialogInfo = 0;
      pKVar8 = pKVar3;
    }
    cVar1 = *(char *)((int)pNpcInfo + 0xc);
    pKVar8[iVar4].m_Camp = (uint)*(byte *)((int)pNpcInfo + 0x38);
    pKVar8[iVar4].m_CurrentCamp = (uint)*(byte *)((int)pNpcInfo + 0x38);
    pKVar8[iVar4].m_Series = (uint)*(byte *)((int)pNpcInfo + 0x39);
    if ((cVar1 == '\0') &&
       ((bUseMapListSetting == 0 || (::::SubWorld[nSubWorld].m_dwBossRate == 0)))) {
      KNpcGold::SetGoldType(&::::Npc[iVar4].m_cGold,0);
    }
    else {
      KNpcGold::SetGoldTypeAndBackData(&::::Npc[iVar4].m_cGold);
    }
    if ((bUseMapListSetting != 0) &&
       (::::SubWorld[nSubWorld].m_pNormalNpcDropRate != (KItemDropRate *)0x0)) {
      ::::Npc[iVar4].m_pDropRate = ::::SubWorld[nSubWorld].m_pNormalNpcDropRate;
    }
    if (*(char *)((int)pNpcInfo + 0x3c) == '\0') {
      ::::Npc[iVar4].m_ActionScriptID = 0;
    }
    else {
      if (*(char *)((int)pNpcInfo + 0x3c) == '.') {
        lpSrc = (LPCSTR)((int)pNpcInfo + 0x3d);
      }
      else {
        lpSrc = (LPCSTR)((int)pNpcInfo + 0x3c);
      }
      g_StrCpyLen(::::Npc[iVar4].ActionScript,lpSrc,0x50);
      g_StrLower(::::Npc[iVar4].ActionScript);
      pKVar8 = ::::Npc;
      DVar5 = g_FileName2Id(::::Npc[iVar4].ActionScript);
      pKVar8[iVar4].m_ActionScriptID = DVar5;
      g_DebugLog(::::L_NPCSET_3,::::Npc[iVar4].ActionScript,::::Npc[iVar4].m_ActionScriptID);
    }
    BVar6 = KSubWorld::CheckExportNpcData(::::SubWorld + nSubWorld);
    if ((BVar6 != 0) && (::::Npc[iVar4].m_Kind == 0)) {
                    /* Unresolved local var: SEXPORT_NPC_DATA sData@[???] */
      local_7c.nTemplateID = *(int *)pNpcInfo;
      local_7c.nLevel = ::::Npc[iVar4].m_Level;
      local_7c.nSeries = ::::Npc[iVar4].m_Series;
      local_7c.nExp = ::::Npc[iVar4].m_CurrentExperience;
      local_7c.nLifeMax = ::::Npc[iVar4].m_CurrentLifeMax_Yin;
      if (::::Npc[iVar4].m_CurrentLifeMax_Yin < ::::Npc[iVar4].m_CurrentLifeMax_Yan) {
        local_7c.nLifeMax = ::::Npc[iVar4].m_CurrentLifeMax_Yan;
      }
      local_7c.nAttackRating = ::::Npc[iVar4].m_CurrentAttackRating;
      local_7c.nDefend = ::::Npc[iVar4].m_CurrentDefend;
      local_7c.nFireResist = ::::Npc[iVar4].m_CurrentFireResist_Yin;
      local_7c.nColdResist = ::::Npc[iVar4].m_CurrentColdResist_Yin;
      local_7c.nPoisonResist = ::::Npc[iVar4].m_CurrentPoisonResist_Yin;
      local_7c.nLightResist = ::::Npc[iVar4].m_CurrentLightResist_Yin;
      local_7c.nPhysicsResist = ::::Npc[iVar4].m_CurrentPhysicsResist_Yin;
      local_7c.nWalkSpeed = ::::Npc[iVar4].m_CurrentWalkSpeed;
      local_7c.nAttackSpeed = ::::Npc[iVar4].m_CurrentAttackSpeed_Yin;
      if (::::Npc[iVar4].m_CurrentAttackSpeed_Yin < ::::Npc[iVar4].m_CurrentAttackSpeed_Yan) {
        local_7c.nAttackSpeed = ::::Npc[iVar4].m_CurrentAttackSpeed_Yan;
      }
      local_7c.nCastSpeed = ::::Npc[iVar4].m_CurrentCastSpeed_Yin;
      if (::::Npc[iVar4].m_CurrentCastSpeed_Yin < ::::Npc[iVar4].m_CurrentCastSpeed_Yan) {
        local_7c.nCastSpeed = ::::Npc[iVar4].m_CurrentCastSpeed_Yan;
      }
      local_7c.nVisionRadius = ::::Npc[iVar4].m_CurrentVisionRadius;
      local_7c.nActiveRadius = ::::Npc[iVar4].m_CurrentActiveRadius;
      local_7c.nHitRecover = ::::Npc[iVar4].m_CurrentHitRecover_Yin;
      local_7c.nTreasure = ::::Npc[iVar4].m_CurrentTreasure;
      strcpy(local_7c.szName,::::Npc[iVar4].Name);
      KSubWorldSet::ExportNpcData(&::::g_SubWorldSet,&local_7c);
    }
  }
  return iVar4;
}

// ============================================================================
// KNpcSet::Remove
// Address : 0x080b60c0  |  Size: 773 bytes
// Symbol  : _ZN7KNpcSet6RemoveEi
// ============================================================================
/* DWARF original prototype: void Remove(KNpcSet * this, int nIdx) */

void __thiscall KNpcSet::Remove(KNpcSet *this,int nIdx)

{
  _Rb_tree_node_base *p_Var1;
  int iVar2;
  KNode *pKVar3;
  KNpc *pKVar4;
  KNpc *pKVar5;
  int iVar6;
  KNode *this_00;
  KSkillList *pKVar7;
  int iVar8;
  int iVar9;
  int local_59 [16];
  undefined1 local_19;
  DWORD local_18;
  int nMaxCount;
  
                    /* Unresolved local var: NPC_REMOVE_SYNC NetCommand@[???]
                       Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nRegion@[???] */
  if ((0 < nIdx) && (nIdx < ::::g_GlobalSetting.m_nMaxNpcCount)) {
    local_19 = 0x4f;
    pKVar5 = ::::Npc + nIdx;
    local_18 = pKVar5->m_dwID;
    iVar8 = pKVar5->m_RegionIndex;
    iVar2 = pKVar5->m_SubWorldIndex;
    if ((-1 < iVar2) && ((iVar2 <= ::::g_GlobalSetting.m_nMaxSubWorldCount && (-1 < iVar8)))) {
      if (iVar8 <= ::::SubWorld[iVar2].m_nTotalRegion) {
                    /* Unresolved local var: POINT[8] POff@[???]
                       Unresolved local var: int nConRegion@[???] */
        iVar6 = iVar8 * 0xcc4;
        local_59[0] = 0;
        iVar9 = 0;
        local_59[1] = 0x20;
        local_59[2] = 0xfffffff0;
        local_59[3] = 0x20;
        local_59[4] = 0xfffffff0;
        local_59[5] = 0;
        local_59[6] = 0xfffffff0;
        local_59[7] = 0xffffffe0;
        local_59[8] = 0;
        local_59[9] = 0xffffffe0;
        local_59[10] = 0x10;
        local_59[0xb] = 0xffffffe0;
        local_59[0xc] = 0x10;
        local_59[0xd] = 0;
        local_59[0xe] = 0x10;
        local_59[0xf] = 0x20;
        nMaxCount = 100;
        KRegion::BroadCast(::::SubWorld[iVar2].m_Region + iVar8,nIdx,&local_19,5,&nMaxCount,
                           pKVar5->m_MapX,pKVar5->m_MapY,0);
        do {
                    /* Unresolved local var: int i@[???] */
          iVar8 = *(int *)((int)(::::SubWorld[iVar2].m_Region)->m_nConnectRegion + iVar6);
          if (iVar8 != -1) {
            KRegion::BroadCast(::::SubWorld[iVar2].m_Region + iVar8,nIdx,&local_19,5,&nMaxCount,
                               ::::Npc[nIdx].m_MapX - local_59[iVar9 * 2],
                               ::::Npc[nIdx].m_MapY - local_59[iVar9 * 2 + 1],0);
          }
          iVar9 = iVar9 + 1;
          iVar6 = iVar6 + 4;
        } while (iVar9 != 8);
      }
    }
    std::
    _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_int>,std::_Select1st<std::pair<const_long_unsigned_int,_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_int>_>_>
    ::erase(&(this->m_mapNpcID2Index)._M_t,&::::Npc[nIdx].m_dwID);
    KNpc::ClearNpcState(::::Npc + nIdx);
    pKVar4 = ::::Npc;
    pKVar5 = ::::Npc + nIdx;
                    /* Unresolved local var: KSkillLevelIncNode * pNode@[???]
                       Unresolved local var: KSkillLevelIncNode * pTempNode@[???] */
    this_00 = ::::Npc[nIdx].m_SkillList.m_SkillIncreaseList.m_pHead;
    if (this_00 != (KNode *)0x0) {
      while( true ) {
        pKVar3 = this_00->m_pNext;
        KNode::Remove(this_00);
        (*this_00->_vptr_KNode[1])(this_00);
        if (pKVar3 == (KNode *)0x0) break;
        this_00 = pKVar3;
      }
    }
    pKVar7 = &pKVar5->m_SkillList;
    iVar8 = 1;
LAB_080b62fb:
    do {
      if (pKVar7->m_Skills[1].SkillId != 0) {
        iVar2 = pKVar7->m_Skills[1].CurrentSkillLevel;
        iVar6 = pKVar7->m_Skills[1].SkillLevel;
        if (iVar6 < iVar2) {
          iVar9 = iVar8 + 1;
          KSkillList::UpdateAdditionData(&pKVar5->m_SkillList,iVar8,iVar2,iVar6);
          pKVar7->m_Skills[1].CurrentSkillLevel = pKVar7->m_Skills[1].SkillLevel;
          pKVar7 = (KSkillList *)&pKVar7->m_Skills[0].CastReqLevel;
          iVar8 = iVar9;
          if (iVar9 == 0x50) break;
          goto LAB_080b62fb;
        }
      }
                    /* Unresolved local var: int i@[???] */
      iVar8 = iVar8 + 1;
      pKVar7 = (KSkillList *)&pKVar7->m_Skills[0].CastReqLevel;
    } while (iVar8 != 0x50);
    std::
    _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
    ::_M_erase(&pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t,
               (_Rb_tree_node<std::pair<const_int,_TSkillAdditionInfo>_> *)
               pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header._M_parent);
    p_Var1 = &pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header;
    pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header._M_left = p_Var1;
    pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header._M_right = p_Var1;
    pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header._M_parent =
         (_Rb_tree_node_base *)0x0;
    pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_node_count = 0;
    memset(pKVar4[nIdx].m_SkillList.m_Skills,0,0xf00);
    KNpc::Remove(::::Npc + nIdx);
    KLinkArray::Insert(&this->m_FreeIdx,nIdx);
    KLinkArray::Remove(&this->m_UseIdx,nIdx);
  }
  return;
}

// ============================================================================
// KNpcSet::GetRelation
// Address : 0x080b63d0  |  Size: 1045 bytes
// Symbol  : _ZN7KNpcSet11GetRelationEP7KPlayerS1_
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: NPC_RELATION GetRelation(KNpcSet * this, KPlayer * pPlayer1, KPlayer *
   pPlayer2) */

NPC_RELATION __thiscall KNpcSet::GetRelation(KNpcSet *this,KPlayer *pPlayer1,KPlayer *pPlayer2)

{
  byte bVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  KE_NORMALPKSTATUS KVar5;
  int iVar6;
  KE_NORMALPKSTATUS KVar7;
  KNpc *pKVar8;
  int iVar9;
  DWORD DVar10;
  DWORD DVar11;
  int iVar12;
  int iVar13;
  int nPlayerIndex1;
  int nPlayerIndex2;
  KNpc *pNpc2;
  int nTeam1;
  int nTeam2;
  KE_NORMALPKSTATUS nNormalPk1;
  KE_NORMALPKSTATUS nNormalPk2;
  _Rb_tree_const_iterator<KTongWar::KTONGWAR> local_28;
  _Rb_tree_const_iterator<KTongWar::KTONGWAR> local_24 [3];
  KTONGWAR local_18;
  
                    /* Unresolved local var: KNpc * pNpc1@[???]
                       Unresolved local var: NPC_RELATION nRelation@[???] */
  pKVar8 = ::::Npc;
  iVar13 = pPlayer1->m_nPlayerIndex;
  iVar2 = pPlayer1->m_nIndex;
  iVar12 = pPlayer2->m_nPlayerIndex;
  iVar3 = (pPlayer2->m_cTeam).m_nID;
  iVar4 = pPlayer2->m_nIndex;
  KVar5 = (pPlayer1->m_cPK).m_nNormalPKFlag;
  iVar6 = (pPlayer1->m_cTeam).m_nID;
  KVar7 = (pPlayer2->m_cPK).m_nNormalPKFlag;
  if (::::Npc[iVar2].m_FightMode == 0) goto LAB_080b6490;
  if (::::Npc[iVar4].m_FightMode == 0) goto LAB_080b6465;
  if (::::Npc[iVar2].m_CurrentCamp == 0) {
    iVar13 = 0;
    iVar12 = ::::Npc[iVar4].m_CurrentCamp;
    goto LAB_080b649f;
  }
  if (::::Npc[iVar4].m_CurrentCamp == 0) {
    iVar13 = ::::Npc[iVar2].m_CurrentCamp;
    iVar12 = 0;
    goto LAB_080b649f;
  }
  iVar9 = KPlayerPK::GetEnmityPKState(&pPlayer1->m_cPK);
  if ((iVar9 == 2) && (iVar9 = KPlayerPK::GetEnmityPKAim(&pPlayer1->m_cPK), iVar12 == iVar9)) {
    return relation_enemy;
  }
  iVar12 = KPlayerPK::GetEnmityPKState(&pPlayer2->m_cPK);
  if ((iVar12 == 2) && (iVar12 = KPlayerPK::GetEnmityPKAim(&pPlayer2->m_cPK), iVar13 == iVar12)) {
    return relation_enemy;
  }
  DVar10 = KPlayerTong::GetTongNameID(&pPlayer1->m_cTong);
  DVar11 = KPlayerTong::GetTongNameID(&pPlayer2->m_cTong);
  if (((((pPlayer1->m_cTong).m_nFlag != 0) && ((pPlayer2->m_cTong).m_nFlag != 0)) &&
      ((::::SubWorld[pKVar8[iVar2].m_SubWorldIndex].m_dwStatus & 1) == 0)) &&
     ((::::SubWorld[pKVar8[iVar4].m_SubWorldIndex].m_dwStatus & 1) == 0)) {
                    /* Unresolved local var: KTongWar * pTongWar@[???]
                       Unresolved local var: KTONGWAR sKey@[???] */
    local_18.dwTong1 = DVar10;
    local_18.dwTong2 = DVar11;
    std::
    _Rb_tree<KTongWar::KTONGWAR,KTongWar::KTONGWAR,std::_Identity<KTongWar::KTONGWAR>,KTongWar::less_tongwar,std::allocator<KTongWar::KTONGWAR>_>
    ::find(local_24,(_Rb_tree<KTongWar::KTONGWAR,KTongWar::KTONGWAR,std::_Identity<KTongWar::KTONGWAR>,KTongWar::less_tongwar,std::allocator<KTongWar::KTONGWAR>_>
                     *)&KTongWar::ms_inst,&local_18);
                    /* Unresolved local var: KTONGWAR sKey@[???] */
    if ((local_24[0]._M_node != &KTongWar::ms_inst.m_setClaimed._M_t._M_impl._M_header) ||
       (local_18.dwTong1 = DVar11, local_18.dwTong2 = DVar10,
       std::
       _Rb_tree<KTongWar::KTONGWAR,KTongWar::KTONGWAR,std::_Identity<KTongWar::KTONGWAR>,KTongWar::less_tongwar,std::allocator<KTongWar::KTONGWAR>_>
       ::find(&local_28,
              (_Rb_tree<KTongWar::KTONGWAR,KTongWar::KTONGWAR,std::_Identity<KTongWar::KTONGWAR>,KTongWar::less_tongwar,std::allocator<KTongWar::KTONGWAR>_>
               *)&KTongWar::ms_inst,&local_18),
       local_28._M_node != &KTongWar::ms_inst.m_setClaimed._M_t._M_impl._M_header)) {
      if (iVar6 < 0) {
        return relation_enemy;
      }
      if (iVar6 != iVar3) {
        return relation_enemy;
      }
    }
  }
  if (KVar5 == emNORMALPKSTAT_FIGHT) {
    if (KVar7 == emNORMALPKSTAT_FIGHT) {
      iVar13 = pKVar8[iVar2].m_CurrentCamp;
      if (2 < iVar13 - 1U) {
        return relation_enemy;
      }
      iVar12 = pKVar8[iVar4].m_CurrentCamp;
      if (2 < iVar12 - 1U) {
        return relation_enemy;
      }
      if (iVar13 != iVar12) {
        return relation_enemy;
      }
      goto LAB_080b649f;
    }
    if (KVar7 != emNORMALPKSTAT_BUTCHER) goto LAB_080b6490;
    if ((iVar6 < 0) || (iVar6 != iVar3)) goto LAB_080b665f;
    iVar13 = pKVar8[iVar2].m_CurrentCamp;
  }
  else {
    if (KVar5 != emNORMALPKSTAT_BUTCHER) {
      if (KVar5 == emNORMALPKSTAT_EXERCISE) {
        if (KVar7 != emNORMALPKSTAT_BUTCHER) goto LAB_080b6490;
        if ((iVar6 < 0) || (iVar6 != iVar3)) goto LAB_080b665f;
      }
LAB_080b6465:
      iVar13 = pKVar8[iVar2].m_CurrentCamp;
      iVar12 = pKVar8[iVar4].m_CurrentCamp;
      goto LAB_080b649f;
    }
                    /* Unresolved local var: DWORD dwTong1@[???]
                       Unresolved local var: DWORD dwTong2@[???] */
    if ((-1 < iVar6) && (iVar6 == iVar3)) {
LAB_080b6490:
      iVar13 = pKVar8[iVar2].m_CurrentCamp;
      iVar12 = pKVar8[iVar4].m_CurrentCamp;
      goto LAB_080b649f;
    }
LAB_080b665f:
    iVar13 = pKVar8[iVar2].m_CurrentCamp;
    if ((iVar13 - 1U < 3) &&
       ((iVar12 = pKVar8[iVar4].m_CurrentCamp, iVar12 - 1U < 3 && (iVar13 == iVar12))))
    goto LAB_080b649f;
    if ((pPlayer1->m_cTong).m_nFlag == 0) {
      return relation_enemy;
    }
    if ((pPlayer2->m_cTong).m_nFlag == 0) {
      return relation_enemy;
    }
    if (DVar10 != DVar11) {
      return relation_enemy;
    }
  }
  iVar12 = pKVar8[iVar4].m_CurrentCamp;
LAB_080b649f:
  bVar1 = this->m_RelationTable[pKVar8[iVar2].m_Kind][pKVar8[iVar4].m_Kind][iVar13][iVar12];
  if (bVar1 != 8) {
    return (uint)bVar1;
  }
  if (((((pKVar8[iVar2].m_FightMode == 0) || (pKVar8[iVar4].m_FightMode == 0)) ||
       (KVar5 == emNORMALPKSTAT_EXERCISE)) || (KVar7 == emNORMALPKSTAT_EXERCISE)) ||
     ((((::::SubWorld[pKVar8[iVar2].m_SubWorldIndex].m_dwStatus & 1) == 0 &&
       ((::::SubWorld[pKVar8[iVar4].m_SubWorldIndex].m_dwStatus & 1) == 0)) &&
      ((iVar13 != 4 && (iVar12 != 4)))))) {
    return relation_none;
  }
  return relation_enemy;
}

// ============================================================================
// KNpcSet::GetRelation
// Address : 0x080b67f0  |  Size: 752 bytes
// Symbol  : _ZN7KNpcSet11GetRelationEii
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: NPC_RELATION GetRelation(KNpcSet * this, int nId1, int nId2) */

NPC_RELATION __thiscall KNpcSet::GetRelation(KNpcSet *this,int nId1,int nId2)

{
  byte bVar1;
  DWORD DVar2;
  DWORD DVar3;
  KPlayer *pKVar4;
  int iVar5;
  NPC_RELATION NVar6;
  KNpc *pNpc2;
  int local_30;
  
                    /* Unresolved local var: KNpc * pNpc1@[???]
                       Unresolved local var: KPlayer * pPlayer1@[???]
                       Unresolved local var: KPlayer * pPlayer2@[???] */
  if (nId1 == nId2) {
    return relation_self;
  }
  pNpc2 = ::::Npc + nId2;
  local_30 = pNpc2->m_nPlayerIdx;
  if ((((::::Npc[nId1].m_eDoing != do_death) && (::::Npc[nId1].m_eDoing != do_revive)) &&
      (pNpc2->m_eDoing != do_death)) && (pNpc2->m_eDoing != do_revive)) {
    DVar2 = ::::Npc[nId1].m_Kind;
    if ((DVar2 == 3) || (DVar3 = pNpc2->m_Kind, DVar3 == 3)) {
      return relation_dialog;
    }
    if (DVar2 - 4 < 3) {
      return relation_none;
    }
    if (DVar3 - 4 < 3) {
      return relation_none;
    }
    if ((DVar2 == 1) && (0 < ::::Player[::::Npc[nId1].m_nPlayerIdx].m_nProtectTime)) {
      return relation_none;
    }
    if ((DVar3 == 1) && (0 < ::::Player[local_30].m_nProtectTime)) {
      return relation_none;
    }
    if ((DVar2 != 1) || (::::Npc[nId1].m_FightMode != 0)) {
                    /* Unresolved local var: NPC_RELATION nRelation@[???] */
      if (((DVar3 != 1) || (pNpc2->m_FightMode != 0)) &&
         ((::::Npc[nId1].m_dwTmpCamp != 0 && (pNpc2->m_dwTmpCamp != 0)))) {
        if (::::Npc[nId1].m_dwTmpCamp == pNpc2->m_dwTmpCamp) {
          return relation_ally;
        }
        return relation_enemy;
      }
                    /* Unresolved local var: KPlayer * pPlayer@[???] */
      if ((((DVar2 == 2) && (::::Npc[nId1].m_pPartner != (KPartner *)0x0)) &&
          (pKVar4 = (::::Npc[nId1].m_pPartner)->m_pPlayer, pKVar4 != (KPlayer *)0x0)) &&
         (nId1 = pKVar4->m_nIndex, nId1 == nId2)) {
        return relation_ally;
      }
    }
                    /* Unresolved local var: KPlayer * pPlayer@[???] */
    if (((DVar3 == 2) && (pNpc2->m_pPartner != (KPartner *)0x0)) &&
       (pKVar4 = pNpc2->m_pPartner->m_pPlayer, pKVar4 != (KPlayer *)0x0)) {
      iVar5 = pKVar4->m_nIndex;
      if (iVar5 == nId1) {
        return relation_ally;
      }
      pNpc2 = ::::Npc + iVar5;
      local_30 = pNpc2->m_nPlayerIdx;
    }
    else if (nId1 == nId2) {
      return relation_self;
    }
    DVar2 = ::::Npc[nId1].m_Kind;
    if ((DVar2 == 1) && (pNpc2->m_Kind == 1)) {
      NVar6 = GetRelation(this,::::Player + ::::Npc[nId1].m_nPlayerIdx,::::Player + local_30);
      return NVar6;
    }
                    /* Unresolved local var: NPC_RELATION nRelation@[???] */
    bVar1 = this->m_RelationTable[DVar2][pNpc2->m_Kind][::::Npc[nId1].m_CurrentCamp]
            [pNpc2->m_CurrentCamp];
    if (bVar1 != 8) {
      return (uint)bVar1;
    }
    if (((DVar2 != 1) || (::::Npc[nId1].m_FightMode != 0)) &&
       ((pNpc2->m_Kind != 1 || (pNpc2->m_FightMode != 0)))) {
      return relation_enemy;
    }
  }
  return relation_none;
}

// ============================================================================
// KNpcSet::RemoveAll
// Address : 0x080b6ae0  |  Size: 468 bytes
// Symbol  : _ZN7KNpcSet9RemoveAllEv
// ============================================================================
/* DWARF original prototype: void RemoveAll(KNpcSet * this) */

void __thiscall KNpcSet::RemoveAll(KNpcSet *this)

{
  KLinkNode *pKVar1;
  KNode *pKVar2;
  int nOldLevel;
  int nNewLevel;
  KNpc *pKVar3;
  KNpc *pKVar4;
  _Rb_tree_node_base *p_Var5;
  KNode *this_00;
  KSkillList *pKVar6;
  int nIdx_00;
  int iVar7;
  int nIdx;
  int nIdx1;
  
  if (0 < (this->m_UseIdx).m_nSize) {
    pKVar1 = (this->m_UseIdx).pNode;
    if ((pKVar1 != (KLinkNode *)0x0) && (nIdx = pKVar1->nNext, nIdx != 0)) {
      do {
        nIdx1 = 0;
        if (((-1 < nIdx) && (nIdx < (this->m_UseIdx).m_nSize)) &&
           (pKVar1 = (this->m_UseIdx).pNode, pKVar1 != (KLinkNode *)0x0)) {
          nIdx1 = pKVar1[nIdx].nNext;
        }
        KNpc::ClearNpcState(::::Npc + nIdx);
        pKVar4 = ::::Npc;
        pKVar3 = ::::Npc + nIdx;
                    /* Unresolved local var: KSkillLevelIncNode * pNode@[???]
                       Unresolved local var: KSkillLevelIncNode * pTempNode@[???] */
        this_00 = ::::Npc[nIdx].m_SkillList.m_SkillIncreaseList.m_pHead;
        if (this_00 != (KNode *)0x0) {
          while( true ) {
            pKVar2 = this_00->m_pNext;
            KNode::Remove(this_00);
            (*this_00->_vptr_KNode[1])(this_00);
            if (pKVar2 == (KNode *)0x0) break;
            this_00 = pKVar2;
          }
        }
        pKVar6 = &pKVar3->m_SkillList;
        nIdx_00 = 1;
LAB_080b6bb2:
        do {
          if (pKVar6->m_Skills[1].SkillId != 0) {
            nOldLevel = pKVar6->m_Skills[1].CurrentSkillLevel;
            nNewLevel = pKVar6->m_Skills[1].SkillLevel;
            if (nNewLevel < nOldLevel) {
              iVar7 = nIdx_00 + 1;
              KSkillList::UpdateAdditionData(&pKVar3->m_SkillList,nIdx_00,nOldLevel,nNewLevel);
              pKVar6->m_Skills[1].CurrentSkillLevel = pKVar6->m_Skills[1].SkillLevel;
              pKVar6 = (KSkillList *)&pKVar6->m_Skills[0].CastReqLevel;
              nIdx_00 = iVar7;
              if (iVar7 == 0x50) break;
              goto LAB_080b6bb2;
            }
          }
                    /* Unresolved local var: int i@[???] */
          nIdx_00 = nIdx_00 + 1;
          pKVar6 = (KSkillList *)&pKVar6->m_Skills[0].CastReqLevel;
        } while (nIdx_00 != 0x50);
        std::
        _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
        ::_M_erase(&pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t,
                   (_Rb_tree_node<std::pair<const_int,_TSkillAdditionInfo>_> *)
                   pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header._M_parent);
        p_Var5 = &pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header;
        pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header._M_left = p_Var5;
        pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header._M_right = p_Var5;
        pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header._M_parent =
             (_Rb_tree_node_base *)0x0;
        pKVar4[nIdx].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_node_count = 0;
        memset(pKVar4[nIdx].m_SkillList.m_Skills,0,0xf00);
        KNpc::Remove(::::Npc + nIdx);
        KLinkArray::Insert(&this->m_FreeIdx,nIdx);
        KLinkArray::Remove(&this->m_UseIdx,nIdx);
        nIdx = nIdx1;
      } while (nIdx1 != 0);
    }
  }
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_int>,std::_Select1st<std::pair<const_long_unsigned_int,_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_int>_>_>
  ::_M_erase(&(this->m_mapNpcID2Index)._M_t,
             (_Rb_tree_node<std::pair<const_long_unsigned_int,_int>_> *)
             (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_parent);
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_node_count = 0;
  p_Var5 = &(this->m_mapNpcID2Index)._M_t._M_impl._M_header;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_left = p_Var5;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_right = p_Var5;
  return;
}

// ============================================================================
// KNpcSet::GetReplaceName
// Address : 0x080b6cc0  |  Size: 294 bytes
// Symbol  : _ZN7KNpcSet14GetReplaceNameEPKc
// ============================================================================
/* WARNING: Enum "KE_PRODUCT_LANGUAGE": Some values do not have unique names */
/* DWARF original prototype: LPCSTR GetReplaceName(KNpcSet * this, LPCSTR lpszSourceName) */

LPCSTR __thiscall KNpcSet::GetReplaceName(KNpcSet *this,LPCSTR lpszSourceName)

{
  _Rb_tree_node_base *p_Var1;
  int iVar2;
  _Rb_tree_iterator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
  local_24 [3];
  int local_18;
  allocator local_12 [2];
  
                    /* Unresolved local var: LPCSTR szValue@[???] */
                    /* Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
                       it@[???] */
  if ((lpszSourceName == (LPCSTR)0x0) || (*lpszSourceName == '\0')) {
    p_Var1 = (_Rb_tree_node_base *)0x82498fa;
  }
  else if ((this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_node_count == 0) {
    p_Var1 = (_Rb_tree_node_base *)0x82498fa;
    if ((this->m_tabReplaceNames).m_bTryLoadStringTable == 0) {
      printf("Please Load StirngTable, First! [%s]\r\n",lpszSourceName);
      puts("Maybe you are wrong: used string as GlobalValue. Don\'t Do it!\r");
      p_Var1 = (_Rb_tree_node_base *)0x82498fa;
    }
  }
  else {
                    /* try { // try from 080b6d54 to 080b6d58 has its CatchHandler @ 080b6ddc */
    std::string::string((string *)&local_18,lpszSourceName,local_12);
    std::
    _Rb_tree<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::_Select1st<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>,std::less<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::allocator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>_>
    ::find(local_24,(_Rb_tree<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::_Select1st<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>,std::less<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>,std::allocator<std::pair<const_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,_std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>_>
                     *)&this->m_tabReplaceNames,
           (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_18);
    if ((allocator *)(local_18 + -0xc) != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
                    /* try { // try from 080b6dc2 to 080b6dc6 has its CatchHandler @ 080b6de4 */
      iVar2 = __gnu_cxx::__exchange_and_add((int *)(local_18 + -4),-1);
      if (iVar2 < 1) {
        std::string::_Rep::_M_destroy((allocator *)(local_18 + -0xc));
      }
    }
    if (&(this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header == local_24[0]._M_node) {
      KResStringTable::WriteLog
                (&this->m_tabReplaceNames,"[%s] not match string, fail!\r\n",lpszSourceName);
      p_Var1 = (_Rb_tree_node_base *)0x82498fa;
    }
    else {
      p_Var1 = local_24[0]._M_node[1]._M_parent;
    }
  }
  if (((::::g_coreVersionCfg.m_eLanguage != emKPRODUCT_LANGUAGE_END) ||
      (p_Var1 == (_Rb_tree_node_base *)0x0)) || ((char)p_Var1->_M_color == _S_red)) {
    p_Var1 = (_Rb_tree_node_base *)lpszSourceName;
  }
  return (LPCSTR)p_Var1;
}

// ============================================================================
// KNpcSet::LoadReplaceName
// Address : 0x080b6df0  |  Size: 95 bytes
// Symbol  : _ZN7KNpcSet15LoadReplaceNameEv
// ============================================================================
/* WARNING: Enum "KE_PRODUCT_LANGUAGE": Some values do not have unique names */
/* DWARF original prototype: BOOL LoadReplaceName(KNpcSet * this) */

BOOL __thiscall KNpcSet::LoadReplaceName(KNpcSet *this)

{
  BOOL BVar1;
  char *param2;
  char local_10c [260];
  
                    /* Unresolved local var: char[260] szFileName@[???] */
  param2 = "?";
  if ((int)::::g_coreVersionCfg.m_eLanguage < 0x18) {
    param2 = (&KVersionCfg::_GetSymbolByLanguage(int)::LANG_TYPE)[::::g_coreVersionCfg.m_eLanguage];
  }
  sprintf(local_10c,"\\lang\\%s\\replacename_npc.txt",param2);
  BVar1 = KResStringTable::AddStringsFromFile(&this->m_tabReplaceNames,local_10c,1);
  return BVar1;
}

// ============================================================================
// KNpcSet::Init
// Address : 0x080b6e50  |  Size: 1849 bytes
// Symbol  : _ZN7KNpcSet4InitEv
// ============================================================================
/* DWARF original prototype: void Init(KNpcSet * this) */

void __thiscall KNpcSet::Init(KNpcSet *this)

{
  int iVar1;
  BOOL BVar2;
  int nIdx;
  char *pnValue;
  char *__in_chrg;
  int local_148;
  int local_144;
  KIniFile local_138;
  KIniFile local_e0;
  KIniFile local_88;
  char local_30 [32];
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KIniFile cPKIni@[???]
                       Unresolved local var: KIniFile cStaminaIni@[???]
                       Unresolved local var: KIniFile cChatCostIni@[???] */
  GenRelationTable(this);
  KLinkArray::Init(&this->m_FreeIdx,::::g_GlobalSetting.m_nMaxNpcCount);
  KLinkArray::Init(&this->m_UseIdx,::::g_GlobalSetting.m_nMaxNpcCount);
  nIdx = ::::g_GlobalSetting.m_nMaxNpcCount + -1;
  if (0 < nIdx) {
    iVar1 = ::::g_GlobalSetting.m_nMaxNpcCount * 0x1924;
    do {
      KLinkArray::Insert(&this->m_FreeIdx,nIdx);
      *(int *)((int)::::Npc[-1].m_sStateInfo + iVar1 + -0x2c) = nIdx;
      KNpcGold::Init((KNpcGold *)((int)::::Npc[-1].m_cGold.m_AiParam + iVar1 + -0x48),nIdx);
      KNpcDeathCalcExp::Init
                ((KNpcDeathCalcExp *)((int)::::Npc[-1].m_cDeathCalcExp.m_sCalcInfo + iVar1 + -4),
                 nIdx);
      nIdx = nIdx + -1;
      iVar1 = iVar1 + -0x1924;
    } while (nIdx != 0);
  }
  LoadPlayerBaseValue(this,"\\settings\\npc\\player\\BaseValue.ini");
  KIniFile::KIniFile(&local_88);
                    /* try { // try from 080b6f34 to 080b7174 has its CatchHandler @ 080b7585 */
  BVar2 = KIniFile::Load(&local_88,"\\settings\\npc\\PKRate.ini");
  if (BVar2 == 0) {
                    /* try { // try from 080b746b to 080b746f has its CatchHandler @ 080b7585 */
    printf(::::L_NPCSET_0,"\\settings\\npc\\PKRate.ini");
    this->m_nPKDamageRate = 0x14;
    this->m_nFactionPKFactionAddPKValue = 1;
    this->m_nKillerPKFactionAddPKValue = 1;
    this->m_nEnmityAddPKValue = 2;
    this->m_nBeKilledAddPKValue = -1;
    this->m_nLevelDistance = 0x19;
    this->m_nButcherPKExerciseAddPKValue = 1;
    this->m_nNotSubPKExpPercent = -0x32;
    this->m_nNotEnmityExpPercent = -0x32;
    this->m_nNotFightExpPercent = -0x50;
    this->m_nKillPartnerAddPkValue = 1;
  }
  else {
    KIniFile::GetInteger(&local_88,"PK","rate",0x14,&this->m_nPKDamageRate);
    KIniFile::GetInteger(&local_88,"PK","FactionPKFaction",1,&this->m_nFactionPKFactionAddPKValue);
    KIniFile::GetInteger(&local_88,"PK","KillerPKFaction",1,&this->m_nKillerPKFactionAddPKValue);
    KIniFile::GetInteger(&local_88,"PK","EnmityPK",2,&this->m_nEnmityAddPKValue);
    KIniFile::GetInteger(&local_88,"PK","BeKilled",-1,&this->m_nBeKilledAddPKValue);
    KIniFile::GetInteger(&local_88,"PK","LevelDistance",0x19,&this->m_nLevelDistance);
    KIniFile::GetInteger(&local_88,"PK","ButcherPKExercise",1,&this->m_nButcherPKExerciseAddPKValue)
    ;
    KIniFile::GetInteger(&local_88,"PK","NotSubPKExpPercent",-0x32,&this->m_nNotSubPKExpPercent);
    KIniFile::GetInteger(&local_88,"PK","NotEnmityExpPercent",-0x32,&this->m_nNotEnmityExpPercent);
    KIniFile::GetInteger(&local_88,"PK","NotFightExpPercent",-0x50,&this->m_nNotFightExpPercent);
    KIniFile::GetInteger(&local_88,"PK","KillPartnerPK",1,&this->m_nKillPartnerAddPkValue);
  }
  KIniFile::KIniFile(&local_e0);
                    /* try { // try from 080b7186 to 080b729a has its CatchHandler @ 080b7581 */
  BVar2 = KIniFile::Load(&local_e0,"\\settings\\npc\\player\\stamina.ini");
  if (BVar2 == 0) {
                    /* try { // try from 080b741c to 080b7420 has its CatchHandler @ 080b7581 */
    printf(::::L_NPCSET_1,"\\settings\\npc\\player\\stamina.ini");
    this->m_nStaminaNormalAdd = 1;
    this->m_nStaminaExerciseRunSub = 6;
    this->m_nStaminaFightRunSub = 6;
    this->m_nStaminaKillRunSub = 6;
    this->m_nStaminaSitAdd = 3;
  }
  else {
    KIniFile::GetInteger(&local_e0,"stamina","NormalAdd",1,&this->m_nStaminaNormalAdd);
    KIniFile::GetInteger(&local_e0,"stamina","SitAdd",3,&this->m_nStaminaSitAdd);
    KIniFile::GetInteger(&local_e0,"stamina","ExerciseRunSub",6,&this->m_nStaminaExerciseRunSub);
    KIniFile::GetInteger(&local_e0,"stamina","FightRunSub",6,&this->m_nStaminaFightRunSub);
    KIniFile::GetInteger(&local_e0,"stamina","KillRunSub",6,&this->m_nStaminaKillRunSub);
  }
  KIniFile::KIniFile(&local_138);
  memset(this->m_sChatCost,0,0x50);
  this->m_sChatCost[1].nMoney = 10;
                    /* try { // try from 080b72d3 to 080b73dc has its CatchHandler @ 080b7553 */
  BVar2 = KIniFile::Load(&local_138,"\\settings\\npc\\player\\chatcost.ini");
  if (BVar2 == 0) {
    __in_chrg = "\\settings\\npc\\player\\chatcost.ini";
                    /* try { // try from 080b74f6 to 080b74fa has its CatchHandler @ 080b7553 */
    printf(::::L_NPCSET_1);
    this->m_sChatCost[2].nLevelLimit = 10;
    this->m_sChatCost[2].nManaPercent = 0x32;
    this->m_sChatCost[2].nStaminaPercent = 0x32;
    this->m_sChatCost[3].nManaPercent = 10;
    this->m_sChatCost[3].nStaminaPercent = 10;
    this->m_sChatCost[4].nLevelLimit = 0x14;
    this->m_sChatCost[4].nManaPercent = 0x50;
    this->m_sChatCost[4].nStaminaPercent = 0x50;
  }
  else {
    local_144 = 2;
    local_148 = 0x1460;
    do {
                    /* Unresolved local var: char[32] szSect@[???]
                       Unresolved local var: int i@[???] */
      sprintf(local_30,"%d",local_144);
      pnValue = (this->m_cGoldTemplate).m_sInfo[0].m_szSkill5Level + local_148 + -0x34;
      KIniFile::GetInteger(&local_138,local_30,"Level",0,(int *)pnValue);
      KIniFile::GetInteger(&local_138,local_30,"Money",0,(int *)(pnValue + 4));
      KIniFile::GetInteger(&local_138,local_30,"ManaPercent",0,(int *)(pnValue + 8));
      __in_chrg = local_30;
      KIniFile::GetInteger(&local_138,local_30,"StaminaPercent",0,(int *)(pnValue + 0xc));
      local_144 = local_144 + 1;
      local_148 = local_148 + 0x10;
    } while (local_144 != 5);
  }
  this->m_nPartnerCount = 0;
  this->m_nPartnerCallOutCount = 0;
  LoadReplaceName(this);
                    /* try { // try from 080b73e0 to 080b73e4 has its CatchHandler @ 080b7581 */
  KIniFile::~KIniFile(&local_138,(int)__in_chrg);
                    /* try { // try from 080b73ee to 080b73f2 has its CatchHandler @ 080b7585 */
  KIniFile::~KIniFile(&local_e0,(int)__in_chrg);
  KIniFile::~KIniFile(&local_88,(int)__in_chrg);
  return;
}

// ============================================================================
// KNpcSet::KNpcSet
// Address : 0x080b7590  |  Size: 485 bytes
// Symbol  : _ZN7KNpcSetC2Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: void KNpcSet(KNpcSet * this) */

void __thiscall KNpcSet::KNpcSet(KNpcSet *this)

{
  _Rb_tree_node_base *p_Var1;
  
  KNpcGoldTemplate::KNpcGoldTemplate(&this->m_cGoldTemplate);
  (this->m_FreeIdx).m_nCount = 0;
  (this->m_FreeIdx).m_nSize = 0;
  p_Var1 = &(this->m_mapNpcID2Index)._M_t._M_impl._M_header;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_right = p_Var1;
  p_Var1 = &(this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_UseIdx).m_nCount = 0;
  (this->m_UseIdx).m_nSize = 0;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_node_count = 0;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_tabReplaceNames).m_arKeys.
  super__Vector_base<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::allocator<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
  ._M_impl._M_finish = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
  (this->m_tabReplaceNames).m_arKeys.
  super__Vector_base<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::allocator<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
  ._M_impl._M_end_of_storage =
       (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
  (this->m_FreeIdx).pNode = (KLinkNode *)0x0;
  (this->m_UseIdx).pNode = (KLinkNode *)0x0;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_node_count = 0;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header._M_parent =
       (_Rb_tree_node_base *)0x0;
  (this->m_tabReplaceNames).m_arKeys.
  super__Vector_base<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::allocator<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
  ._M_impl._M_start = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
                    /* try { // try from 080b766c to 080b7670 has its CatchHandler @ 080b76b0 */
  KSG_LogFile::KSG_LogFile(&(this->m_tabReplaceNames).m_LogFile,(LPCSTR)0x0);
  (this->m_tabReplaceNames).m_bInitLogFile = 0;
  (this->m_tabReplaceNames).m_bTryLoadStringTable = 0;
  this->m_dwIDCreator = 1000;
  this->m_nPartnerCount = 0;
  this->m_nPartnerCallOutCount = 0;
  return;
}

// ============================================================================
// KNpcSet::KNpcSet
// Address : 0x080b7780  |  Size: 485 bytes
// Symbol  : _ZN7KNpcSetC1Ev
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: void KNpcSet(KNpcSet * this) */

void __thiscall KNpcSet::KNpcSet(KNpcSet *this)

{
  _Rb_tree_node_base *p_Var1;
  
  KNpcGoldTemplate::KNpcGoldTemplate(&this->m_cGoldTemplate);
  (this->m_FreeIdx).m_nCount = 0;
  (this->m_FreeIdx).m_nSize = 0;
  p_Var1 = &(this->m_mapNpcID2Index)._M_t._M_impl._M_header;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_right = p_Var1;
  p_Var1 = &(this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_UseIdx).m_nCount = 0;
  (this->m_UseIdx).m_nSize = 0;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_node_count = 0;
  (this->m_mapNpcID2Index)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_tabReplaceNames).m_arKeys.
  super__Vector_base<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::allocator<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
  ._M_impl._M_finish = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
  (this->m_tabReplaceNames).m_arKeys.
  super__Vector_base<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::allocator<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
  ._M_impl._M_end_of_storage =
       (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
  (this->m_FreeIdx).pNode = (KLinkNode *)0x0;
  (this->m_UseIdx).pNode = (KLinkNode *)0x0;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_node_count = 0;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_tabReplaceNames).m_mapStrings._M_t._M_impl._M_header._M_parent =
       (_Rb_tree_node_base *)0x0;
  (this->m_tabReplaceNames).m_arKeys.
  super__Vector_base<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>,std::allocator<std::basic_string<char,_std::char_traits<char>,_std::allocator<char>_>_>_>
  ._M_impl._M_start = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
                    /* try { // try from 080b785c to 080b7860 has its CatchHandler @ 080b78a0 */
  KSG_LogFile::KSG_LogFile(&(this->m_tabReplaceNames).m_LogFile,(LPCSTR)0x0);
  (this->m_tabReplaceNames).m_bInitLogFile = 0;
  (this->m_tabReplaceNames).m_bTryLoadStringTable = 0;
  this->m_dwIDCreator = 1000;
  this->m_nPartnerCount = 0;
  this->m_nPartnerCallOutCount = 0;
  return;
}
