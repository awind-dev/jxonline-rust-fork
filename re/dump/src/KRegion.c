/*
 * KRegion
 * Quan ly Region / o ban do / sync (toan bo 50 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_7b6ee2b15c75d556e59248c5a720b3672e9c264e8f6d2701d01bce68756e1b27)
 * Functions: 50/50 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080f8ae0  ( 168 bytes)  KRegion::Load  [ok]
// 0x080f8b90  ( 197 bytes)  KRegion::GetBarrier  [ok]
// 0x080f8c60  (  84 bytes)  KRegion::GetRef  [ok]
// 0x080f8cc0  (  69 bytes)  KRegion::AddObstacle  [ok]
// 0x080f8d10  (  54 bytes)  KRegion::ClearObstacle  [ok]
// 0x080f8d50  (  14 bytes)  KRegion::GetTrapCount  [ok]
// 0x080f8d60  (  76 bytes)  KRegion::DecActiveCount  [ok]
// 0x080f8db0  (  68 bytes)  KRegion::DecZoneActiveCount  [ok]
// 0x080f8e00  (  59 bytes)  KRegion::IncActiveCount  [ok]
// 0x080f8e40  (  68 bytes)  KRegion::IncZoneActiveCount  [ok]
// 0x080f8ec0  (  81 bytes)  KRegion::Init  [ok]
// 0x080f8f20  ( 137 bytes)  KRegion::RemoveNpc  [ok]
// 0x080f8fb0  ( 136 bytes)  KRegion::DecRef  [ok]
// 0x080f9040  ( 154 bytes)  KRegion::RemoveObj  [ok]
// 0x080f90e0  ( 136 bytes)  KRegion::AddRef  [ok]
// 0x080f9170  (  16 bytes)  KRegion::LoadServerObj  [ok]
// 0x080f9180  (  96 bytes)  KRegion::LoadServerObstacle  [ok]
// 0x080f91e0  ( 375 bytes)  KRegion::LoadServerNpc  [ok]
// 0x080f9360  (  95 bytes)  KRegion::ClearAllObj  [ok]
// 0x080f93c0  (  36 bytes)  KRegion::GetObjNode  [ok]
// 0x080f93f0  (  49 bytes)  KRegion::CheckPlayerIn  [ok]
// 0x080f9430  ( 110 bytes)  KRegion::FindPlayer  [ok]
// 0x080f94a0  ( 109 bytes)  KRegion::SendSyncData  [ok]
// 0x080f9510  (  89 bytes)  KRegion::FindEquip  [ok]
// 0x080f9570  (  79 bytes)  KRegion::FindObject  [ok]
// 0x080f95c0  (  78 bytes)  KRegion::FindObject  [ok]
// 0x080f9610  (  72 bytes)  KRegion::FindAPlayer  [ok]
// 0x080f9660  ( 109 bytes)  KRegion::SearchNpc  [ok]
// 0x080f97e0  ( 205 bytes)  KRegion::ClearAllNpcWithName  [ok]
// 0x080f98b0  ( 160 bytes)  KRegion::ClearAllNpc  [ok]
// 0x080f9950  ( 261 bytes)  KRegion::FindNpc  [ok]
// 0x080f9a60  ( 558 bytes)  KRegion::BroadCast  [ok]
// 0x080f9c90  (  80 bytes)  KRegion::RemoveMissle  [ok]
// 0x080f9ce0  ( 423 bytes)  KRegion::Close  [ok]
// 0x080f9e90  (  89 bytes)  KRegion::RemovePlayer  [ok]
// 0x080f9ef0  ( 284 bytes)  KRegion::OutputTrapInfo  [ok]
// 0x080fa010  ( 159 bytes)  KRegion::AddPlayer  [ok]
// 0x080fa0b0  ( 768 bytes)  KRegion::BroadCast  [ok]
// 0x080fa3b0  ( 390 bytes)  KRegion::Activate  [ok]
// 0x080fa540  ( 245 bytes)  KRegion::GetBarrierMin  [ok]
// 0x080fa640  ( 152 bytes)  KRegion::GetNpcWithName  [ok]
// 0x080fa6e0  (  99 bytes)  KRegion::GetTrap  [ok]
// 0x080fa780  ( 445 bytes)  KRegion::LoadServerTrap  [ok]
// 0x080fa940  ( 582 bytes)  KRegion::LoadObject  [ok]
// 0x080faca0  (  65 bytes)  KRegion::DelTrap  [ok]
// 0x080facf0  (  72 bytes)  KRegion::ClearAllTrap  [ok]
// 0x080fad40  ( 226 bytes)  KRegion::AddTrap  [ok]
// 0x080fae30  ( 221 bytes)  KRegion::AddNpc  [ok]
// 0x080faf10  ( 196 bytes)  KRegion::AddObj  [ok]
// 0x080fafe0  ( 154 bytes)  KRegion::AddMissle  [ok]

// ============================================================================
// KRegion::Load
// Address : 0x080f8ae0  |  Size: 168 bytes
// Symbol  : _ZN7KRegion4LoadEP9KSubWorldii
// ============================================================================
/* DWARF original prototype: BOOL Load(KRegion * this, KSubWorld * pWorld, int nX, int nY) */

BOOL __thiscall KRegion::Load(KRegion *this,KSubWorld *pWorld,int nX,int nY)

{
  uint uVar1;
  uint uVar2;
  uint uVar3;
  uint uVar4;
  uint uVar5;
  
  uVar4 = nX & 0xffff;
  this->m_nRegionY = nY << 10;
  uVar1 = nY << 0x10;
  this->m_RegionID = uVar1 | uVar4;
  this->m_nRegionX = nX << 9;
  uVar3 = ((nY & 0xffffU) + 1) * 0x10000;
  this->m_nConRegionID[0] = uVar3 | uVar4;
  uVar2 = nX - 1U & 0xffff;
  uVar5 = nX + 1U & 0xffff;
  this->m_nConRegionID[1] = uVar3 | uVar2;
  this->m_nConRegionID[2] = uVar1 | uVar2;
  this->m_nConRegionID[7] = uVar3 | uVar5;
  uVar3 = ((nY & 0xffffU) - 1) * 0x10000;
  this->m_nConRegionID[5] = uVar3 | uVar5;
  this->m_nConRegionID[3] = uVar2 | uVar3;
  this->m_nConRegionID[4] = uVar4 | uVar3;
  this->m_nConRegionID[6] = uVar1 | uVar5;
  return 1;
}

// ============================================================================
// KRegion::GetBarrier
// Address : 0x080f8b90  |  Size: 197 bytes
// Symbol  : _ZN7KRegion10GetBarrierEiiiii
// ============================================================================
/* DWARF original prototype: BYTE GetBarrier(KRegion * this, int nFightMode, int nMapX, int nMapY,
   int nDx, int nDy) */

BYTE __thiscall
KRegion::GetBarrier(KRegion *this,int nFightMode,int nMapX,int nMapY,int nDx,int nDy)

{
  uint uVar1;
  uint uVar2;
  BYTE BVar3;
  
                    /* Unresolved local var: long lType@[???]
                       Unresolved local var: long lInfo@[???]
                       Unresolved local var: long lRet@[???] */
  uVar2 = this->m_Obstacle[nMapX][nMapY];
  uVar1 = (int)uVar2 >> 4 & 0xf;
  if (uVar1 == 3) {
    if (nDx < nDy) goto LAB_080f8c02;
  }
  else if (uVar1 < 4) {
    if ((uVar1 == 2) && (0x20 < nDy + nDx)) goto LAB_080f8c02;
  }
  else if (uVar1 == 4) {
    if (nDy < nDx) goto LAB_080f8c02;
  }
  else if ((uVar1 == 5) && (nDy + nDx < 0x20)) goto LAB_080f8c02;
  uVar2 = uVar2 & 0xf;
  if (uVar2 != 0) {
    return (BYTE)uVar2;
  }
LAB_080f8c02:
  if (((nFightMode == 0) && (::::g_GlobalSetting.m_bIsCheckNpcBarrier != 1)) ||
     (BVar3 = '\x04', this->m_pNpcRef[nMapX + nMapY * 0x10] == '\0')) {
    BVar3 = '\0';
  }
  return BVar3;
}

// ============================================================================
// KRegion::GetRef
// Address : 0x080f8c60  |  Size: 84 bytes
// Symbol  : _ZN7KRegion6GetRefEii13MOVE_OBJ_KIND
// ============================================================================
/* DWARF original prototype: int GetRef(KRegion * this, int nMapX, int nMapY, MOVE_OBJ_KIND nType)
    */

int __thiscall KRegion::GetRef(KRegion *this,int nMapX,int nMapY,MOVE_OBJ_KIND nType)

{
                    /* Unresolved local var: int nRet@[???] */
  if ((nMapX < 0x10) && (nMapY < 0x20)) {
    if (nType == obj_npc) {
      return (uint)this->m_pNpcRef[nMapX + nMapY * 0x10];
    }
    if (nType == obj_object) {
      return (uint)this->m_pObjRef[nMapX + nMapY * 0x10];
    }
  }
  return 0;
}

// ============================================================================
// KRegion::AddObstacle
// Address : 0x080f8cc0  |  Size: 69 bytes
// Symbol  : _ZN7KRegion11AddObstacleEiii
// ============================================================================
/* DWARF original prototype: BOOL AddObstacle(KRegion * this, int nX, int nY, int nObstacleKind) */

BOOL __thiscall KRegion::AddObstacle(KRegion *this,int nX,int nY,int nObstacleKind)

{
  if (((((uint)nX < 0x10) && (-1 < nY)) && (nY < 0x20)) &&
     ((-1 < nObstacleKind && (nObstacleKind < 5)))) {
    this->m_Obstacle[nX][nY] = nObstacleKind + 0x10;
    return 1;
  }
  return 0;
}

// ============================================================================
// KRegion::ClearObstacle
// Address : 0x080f8d10  |  Size: 54 bytes
// Symbol  : _ZN7KRegion13ClearObstacleEii
// ============================================================================
/* DWARF original prototype: BOOL ClearObstacle(KRegion * this, int nX, int nY) */

BOOL __thiscall KRegion::ClearObstacle(KRegion *this,int nX,int nY)

{
  if ((((uint)nX < 0x10) && (-1 < nY)) && (nY < 0x20)) {
    this->m_Obstacle[nX][nY] = 0;
    return 1;
  }
  return 0;
}

// ============================================================================
// KRegion::GetTrapCount
// Address : 0x080f8d50  |  Size: 14 bytes
// Symbol  : _ZN7KRegion12GetTrapCountEv
// ============================================================================
/* DWARF original prototype: int GetTrapCount(KRegion * this) */

int __thiscall KRegion::GetTrapCount(KRegion *this)

{
  return (this->m_mapTraps)._M_t._M_impl._M_node_count;
}

// ============================================================================
// KRegion::DecActiveCount
// Address : 0x080f8d60  |  Size: 76 bytes
// Symbol  : _ZN7KRegion14DecActiveCountEP9KSubWorld
// ============================================================================
/* DWARF original prototype: void DecActiveCount(KRegion * this, KSubWorld * pWorld) */

void __thiscall KRegion::DecActiveCount(KRegion *this,KSubWorld *pWorld)

{
  int iVar1;
  
  iVar1 = this->m_nActiveCount + -1;
  this->m_nActiveCount = iVar1;
  if (iVar1 < 1) {
    KSubWorld::ActivateRegion(pWorld,this->m_nIndex,0);
    this->m_nActiveCount = 0;
    return;
  }
  return;
}

// ============================================================================
// KRegion::DecZoneActiveCount
// Address : 0x080f8db0  |  Size: 68 bytes
// Symbol  : _ZN7KRegion18DecZoneActiveCountEP9KSubWorld
// ============================================================================
/* DWARF original prototype: void DecZoneActiveCount(KRegion * this, KSubWorld * pWorld) */

void __thiscall KRegion::DecZoneActiveCount(KRegion *this,KSubWorld *pWorld)

{
  int iVar1;
  
  iVar1 = 0;
  DecActiveCount(this,pWorld);
  do {
                    /* Unresolved local var: int i@[???] */
    if (this->m_pConRegion[iVar1] != (KRegion *)0x0) {
      DecActiveCount(this->m_pConRegion[iVar1],pWorld);
    }
    iVar1 = iVar1 + 1;
  } while (iVar1 != 8);
  return;
}

// ============================================================================
// KRegion::IncActiveCount
// Address : 0x080f8e00  |  Size: 59 bytes
// Symbol  : _ZN7KRegion14IncActiveCountEP9KSubWorld
// ============================================================================
/* DWARF original prototype: void IncActiveCount(KRegion * this, KSubWorld * pWorld) */

void __thiscall KRegion::IncActiveCount(KRegion *this,KSubWorld *pWorld)

{
  int iVar1;
  
  iVar1 = this->m_nActiveCount + 1;
  this->m_nActiveCount = iVar1;
  if (iVar1 == 1) {
    KSubWorld::ActivateRegion(pWorld,this->m_nIndex,1);
    return;
  }
  return;
}

// ============================================================================
// KRegion::IncZoneActiveCount
// Address : 0x080f8e40  |  Size: 68 bytes
// Symbol  : _ZN7KRegion18IncZoneActiveCountEP9KSubWorld
// ============================================================================
/* DWARF original prototype: void IncZoneActiveCount(KRegion * this, KSubWorld * pWorld) */

void __thiscall KRegion::IncZoneActiveCount(KRegion *this,KSubWorld *pWorld)

{
  int iVar1;
  
  iVar1 = 0;
  IncActiveCount(this,pWorld);
  do {
                    /* Unresolved local var: int i@[???] */
    if (this->m_pConRegion[iVar1] != (KRegion *)0x0) {
      IncActiveCount(this->m_pConRegion[iVar1],pWorld);
    }
    iVar1 = iVar1 + 1;
  } while (iVar1 != 8);
  return;
}

// ============================================================================
// KRegion::Init
// Address : 0x080f8ec0  |  Size: 81 bytes
// Symbol  : _ZN7KRegion4InitEv
// ============================================================================
/* DWARF original prototype: BOOL Init(KRegion * this) */

BOOL __thiscall KRegion::Init(KRegion *this)

{
  memset(this->m_pNpcRef,0,0x200);
  memset(this->m_pObjRef,0,0x200);
  return 1;
}

// ============================================================================
// KRegion::RemoveNpc
// Address : 0x080f8f20  |  Size: 137 bytes
// Symbol  : _ZN7KRegion9RemoveNpcEP9KSubWorldi
// ============================================================================
/* DWARF original prototype: void RemoveNpc(KRegion * this, KSubWorld * pWorld, int nIdx) */

void __thiscall KRegion::RemoveNpc(KRegion *this,KSubWorld *pWorld,int nIdx)

{
  int *piVar1;
  KNpc *pKVar2;
  
  if ((0 < nIdx) && (nIdx < ::::g_GlobalSetting.m_nMaxNpcCount)) {
    if (0 < ::::Npc[nIdx].m_Node.m_Ref) {
      KNode::Remove(&::::Npc[nIdx].m_Node.super_KNode);
      pKVar2 = ::::Npc;
      piVar1 = &::::Npc[nIdx].m_Node.m_Ref;
      *piVar1 = *piVar1 + -1;
      if (((pKVar2[nIdx].m_Kind == 2) || (pKVar2[nIdx].m_AiMode == 9)) ||
         (pKVar2[nIdx].m_bActiveRegion == 1)) {
        DecZoneActiveCount(this,pWorld);
        return;
      }
    }
  }
  return;
}

// ============================================================================
// KRegion::DecRef
// Address : 0x080f8fb0  |  Size: 136 bytes
// Symbol  : _ZN7KRegion6DecRefEii13MOVE_OBJ_KIND
// ============================================================================
/* DWARF original prototype: BOOL DecRef(KRegion * this, int nMapX, int nMapY, MOVE_OBJ_KIND nType)
    */

BOOL __thiscall KRegion::DecRef(KRegion *this,int nMapX,int nMapY,MOVE_OBJ_KIND nType)

{
  BYTE BVar1;
  BYTE *pBVar2;
  
                    /* Unresolved local var: BYTE * pBuffer@[???]
                       Unresolved local var: int nRef@[???] */
  if ((nMapX < 0x10) && (nMapY < 0x20)) {
    pBVar2 = this->m_pNpcRef;
    if (nType != obj_npc) {
      if (nType != obj_object) {
        return 0;
      }
      pBVar2 = this->m_pObjRef;
      g_DebugLog("[OBJ]Ref--=%d",(uint)pBVar2[nMapX + nMapY * 0x10]);
    }
    if (pBVar2 != (BYTE *)0x0) {
      BVar1 = pBVar2[nMapY * 0x10 + nMapX];
      if (BVar1 != '\0') {
        pBVar2[nMapY * 0x10 + nMapX] = BVar1 + 0xff;
        return 1;
      }
    }
  }
  return 0;
}

// ============================================================================
// KRegion::RemoveObj
// Address : 0x080f9040  |  Size: 154 bytes
// Symbol  : _ZN7KRegion9RemoveObjEi
// ============================================================================
/* DWARF original prototype: void RemoveObj(KRegion * this, int nIdx) */

void __thiscall KRegion::RemoveObj(KRegion *this,int nIdx)

{
  KNode *this_00;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  this_00 = (this->m_ObjList).m_pHead;
  do {
    if (this_00 == (KNode *)0x0) {
LAB_080f9076:
      if (((-1 < ::::Object[nIdx].m_nMapX) && (-1 < ::::Object[nIdx].m_nMapY)) &&
         (DecRef(this,::::Object[nIdx].m_nMapX,::::Object[nIdx].m_nMapY,obj_object),
         0 < ::::Object[nIdx].m_nObstacleKind)) {
        ClearObstacle(this,::::Object[nIdx].m_nMapX,::::Object[nIdx].m_nMapY);
      }
      return;
    }
    if (this_00[1]._vptr_KNode == (_func_int_varargs **)nIdx) {
      KNode::Remove(this_00);
      (*this_00->_vptr_KNode[1])(this_00);
      goto LAB_080f9076;
    }
    this_00 = this_00->m_pNext;
  } while( true );
}

// ============================================================================
// KRegion::AddRef
// Address : 0x080f90e0  |  Size: 136 bytes
// Symbol  : _ZN7KRegion6AddRefEii13MOVE_OBJ_KIND
// ============================================================================
/* DWARF original prototype: BOOL AddRef(KRegion * this, int nMapX, int nMapY, MOVE_OBJ_KIND nType)
    */

BOOL __thiscall KRegion::AddRef(KRegion *this,int nMapX,int nMapY,MOVE_OBJ_KIND nType)

{
  BYTE BVar1;
  BYTE *pBVar2;
  
                    /* Unresolved local var: BYTE * pBuffer@[???]
                       Unresolved local var: int nRef@[???] */
  if ((nMapX < 0x10) && (nMapY < 0x20)) {
    pBVar2 = this->m_pNpcRef;
    if (nType != obj_npc) {
      if (nType != obj_object) {
        return 0;
      }
      pBVar2 = this->m_pObjRef;
      g_DebugLog("[OBJ]Ref++=%d",(uint)pBVar2[nMapX + nMapY * 0x10]);
    }
    if (pBVar2 != (BYTE *)0x0) {
      BVar1 = pBVar2[nMapY * 0x10 + nMapX];
      if (BVar1 != 0xff) {
        pBVar2[nMapY * 0x10 + nMapX] = BVar1 + '\x01';
        return 1;
      }
    }
  }
  return 0;
}

// ============================================================================
// KRegion::LoadServerObj
// Address : 0x080f9170  |  Size: 16 bytes
// Symbol  : _ZN7KRegion13LoadServerObjEiP8KPakFilem
// ============================================================================
/* DWARF original prototype: BOOL LoadServerObj(KRegion * this, int nSubWorld, KPakFile * pFile,
   DWORD dwDataSize) */

BOOL __thiscall KRegion::LoadServerObj(KRegion *this,int nSubWorld,KPakFile *pFile,DWORD dwDataSize)

{
  BOOL BVar1;
  
  BVar1 = KObjSet::ServerLoadRegionObj(&::::ObjSet,nSubWorld,pFile,dwDataSize);
  return BVar1;
}

// ============================================================================
// KRegion::LoadServerObstacle
// Address : 0x080f9180  |  Size: 96 bytes
// Symbol  : _ZN7KRegion18LoadServerObstacleEP8KPakFilem
// ============================================================================
/* DWARF original prototype: BOOL LoadServerObstacle(KRegion * this, KPakFile * pFile, DWORD
   dwDataSize) */

BOOL __thiscall KRegion::LoadServerObstacle(KRegion *this,KPakFile *pFile,DWORD dwDataSize)

{
  if ((pFile == (KPakFile *)0x0) || (dwDataSize != 0x800)) {
    memset(this->m_Obstacle,0,0x800);
    return 0;
  }
  KPakFile::Read(pFile,this->m_Obstacle,0x800);
  return 1;
}

// ============================================================================
// KRegion::LoadServerNpc
// Address : 0x080f91e0  |  Size: 375 bytes
// Symbol  : _ZN7KRegion13LoadServerNpcEiP8KPakFilem
// ============================================================================
/* DWARF original prototype: BOOL LoadServerNpc(KRegion * this, int nSubWorld, KPakFile * pFile,
   DWORD dwDataSize) */

BOOL __thiscall KRegion::LoadServerNpc(KRegion *this,int nSubWorld,KPakFile *pFile,DWORD dwDataSize)

{
  int iVar1;
  int iVar2;
  undefined1 local_d8 [48];
  undefined2 local_a8;
  short local_a2;
  undefined1 local_9f;
  ushort local_9e;
  undefined1 local_9c [128];
  int local_1c [3];
  
                    /* Unresolved local var: KNpcFileHead sNpcFileHead@[???]
                       Unresolved local var: KSPNpc sNpcCell@[???] */
  if ((pFile == (KPakFile *)0x0) || (dwDataSize < 0xc)) {
    return 0;
  }
  KPakFile::Read(pFile,local_1c,0xc);
                    /* Unresolved local var: int i@[???] */
  if (0 < local_1c[0]) {
    iVar2 = 0;
    do {
      KPakFile::Read(pFile,local_d8,0x3c);
      if (local_9e < 0x80) {
        KPakFile::Read(pFile,local_9c,(uint)local_9e);
        local_9c[local_9e] = 0;
      }
      else {
        local_9c[0] = 0;
        KPakFile::Seek(pFile,(uint)local_9e,1);
      }
      if (local_a2 == 0) {
        if (::::SubWorld[nSubWorld].m_nNpcAutoSeriesFlag != 0) {
          iVar1 = KSubWorld::GetNpcRandSeries(::::SubWorld + nSubWorld);
          local_9f = (undefined1)iVar1;
        }
        if (::::SubWorld[nSubWorld].m_nNpcAutoLevelFlag != 0) {
          iVar1 = KSubWorld::GetNpcRandLevel(::::SubWorld + nSubWorld);
          local_a8 = (undefined2)iVar1;
        }
      }
      iVar2 = iVar2 + 1;
      KNpcSet::Add(&::::NpcSet,nSubWorld,local_d8,1);
    } while (iVar2 < local_1c[0]);
  }
  return 1;
}

// ============================================================================
// KRegion::ClearAllObj
// Address : 0x080f9360  |  Size: 95 bytes
// Symbol  : _ZN7KRegion11ClearAllObjEv
// ============================================================================
/* DWARF original prototype: void ClearAllObj(KRegion * this) */

void __thiscall KRegion::ClearAllObj(KRegion *this)

{
  KNode *pKVar1;
  _func_int_varargs **nIdx;
  
                    /* Unresolved local var: KIndexNode * pCurNode@[???] */
  pKVar1 = (this->m_ObjList).m_pHead;
  while (pKVar1 != (KNode *)0x0) {
                    /* Unresolved local var: int nCurObjIdx@[???]
                       Unresolved local var: KIndexNode * pNextNode@[???] */
    nIdx = pKVar1[1]._vptr_KNode;
    pKVar1 = pKVar1->m_pNext;
    RemoveObj(this,(int)nIdx);
    KObj::SyncRemove(::::Object + (int)nIdx,0);
    KObjSet::Remove(&::::ObjSet,(int)nIdx);
  }
  return;
}

// ============================================================================
// KRegion::GetObjNode
// Address : 0x080f93c0  |  Size: 36 bytes
// Symbol  : _ZN7KRegion10GetObjNodeEi
// ============================================================================
/* DWARF original prototype: void * GetObjNode(KRegion * this, int nIdx) */

void * __thiscall KRegion::GetObjNode(KRegion *this,int nIdx)

{
  KNode *pKVar1;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  for (pKVar1 = (this->m_ObjList).m_pHead;
      (pKVar1 != (KNode *)0x0 && (pKVar1[1]._vptr_KNode != (_func_int_varargs **)nIdx));
      pKVar1 = pKVar1->m_pNext) {
  }
  return pKVar1;
}

// ============================================================================
// KRegion::CheckPlayerIn
// Address : 0x080f93f0  |  Size: 49 bytes
// Symbol  : _ZN7KRegion13CheckPlayerInEi
// ============================================================================
/* DWARF original prototype: BOOL CheckPlayerIn(KRegion * this, int nPlayerIdx) */

BOOL __thiscall KRegion::CheckPlayerIn(KRegion *this,int nPlayerIdx)

{
  KNode *pKVar1;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  if (0 < nPlayerIdx) {
    for (pKVar1 = (this->m_PlayerList).m_pHead; pKVar1 != (KNode *)0x0; pKVar1 = pKVar1->m_pNext) {
      if (pKVar1[1]._vptr_KNode == (_func_int_varargs **)nPlayerIdx) {
        return 1;
      }
    }
  }
  return 0;
}

// ============================================================================
// KRegion::FindPlayer
// Address : 0x080f9430  |  Size: 110 bytes
// Symbol  : _ZN7KRegion10FindPlayerEm
// ============================================================================
/* DWARF original prototype: int FindPlayer(KRegion * this, DWORD dwId) */

int __thiscall KRegion::FindPlayer(KRegion *this,DWORD dwId)

{
  KNode *pKVar1;
  DWORD DVar2;
  _func_int_varargs **pp_Var3;
  
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nRet@[DW_OP_reg1(ECX)] */
  pKVar1 = (this->m_PlayerList).m_pHead;
  if (pKVar1 == (KNode *)0x0) {
LAB_080f9492:
    pp_Var3 = (_func_int_varargs **)0xffffffff;
  }
  else {
    pp_Var3 = pKVar1[1]._vptr_KNode;
    DVar2 = ::::Npc[::::Player[(int)pp_Var3].m_nIndex].m_dwID;
    while (DVar2 != dwId) {
      pKVar1 = pKVar1->m_pNext;
      if (pKVar1 == (KNode *)0x0) goto LAB_080f9492;
      pp_Var3 = pKVar1[1]._vptr_KNode;
      DVar2 = ::::Npc[::::Player[(int)pp_Var3].m_nIndex].m_dwID;
    }
  }
  return (int)pp_Var3;
}

// ============================================================================
// KRegion::SendSyncData
// Address : 0x080f94a0  |  Size: 109 bytes
// Symbol  : _ZN7KRegion12SendSyncDataEP7KPlayer
// ============================================================================
/* DWARF original prototype: void SendSyncData(KRegion * this, KPlayer * pReceiver) */

void __thiscall KRegion::SendSyncData(KRegion *this,KPlayer *pReceiver)

{
  KNode *pKVar1;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  pKVar1 = (this->m_NpcList).m_pHead;
  if (pKVar1 != (KNode *)0x0) {
    do {
      KNpc::SendSyncData(::::Npc + (int)pKVar1[1]._vptr_KNode,pReceiver);
      pKVar1 = pKVar1->m_pNext;
    } while (pKVar1 != (KNode *)0x0);
  }
  pKVar1 = (this->m_ObjList).m_pHead;
  if (pKVar1 != (KNode *)0x0) {
    do {
      KObj::SyncAdd(::::Object + (int)pKVar1[1]._vptr_KNode,pReceiver);
      pKVar1 = pKVar1->m_pNext;
    } while (pKVar1 != (KNode *)0x0);
  }
  return;
}

// ============================================================================
// KRegion::FindEquip
// Address : 0x080f9510  |  Size: 89 bytes
// Symbol  : _ZN7KRegion9FindEquipEii
// ============================================================================
/* DWARF original prototype: int FindEquip(KRegion * this, int nMapX, int nMapY) */

int __thiscall KRegion::FindEquip(KRegion *this,int nMapX,int nMapY)

{
  _func_int_varargs **pp_Var1;
  KNode *pKVar2;
  
                    /* Unresolved local var: KIndexNode * pNode@[DW_OP_reg2(EDX)] */
  pKVar2 = (this->m_ObjList).m_pHead;
  if (pKVar2 != (KNode *)0x0) {
    do {
      pp_Var1 = pKVar2[1]._vptr_KNode;
      if (((::::Object[(int)pp_Var1].m_nMapX == nMapX) &&
          (::::Object[(int)pp_Var1].m_nMapY == nMapY)) && (::::Object[(int)pp_Var1].m_nKind == 3)) {
        return (int)pp_Var1;
      }
      pKVar2 = pKVar2->m_pNext;
    } while (pKVar2 != (KNode *)0x0);
  }
  return 0;
}

// ============================================================================
// KRegion::FindObject
// Address : 0x080f9570  |  Size: 79 bytes
// Symbol  : _ZN7KRegion10FindObjectEi
// ============================================================================
/* DWARF original prototype: int FindObject(KRegion * this, int nObjID) */

int __thiscall KRegion::FindObject(KRegion *this,int nObjID)

{
  KNode *pKVar1;
  int iVar2;
  _func_int_varargs **pp_Var3;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  pKVar1 = (this->m_ObjList).m_pHead;
  if (pKVar1 == (KNode *)0x0) {
LAB_080f95b7:
    pp_Var3 = (_func_int_varargs **)0x0;
  }
  else {
    pp_Var3 = pKVar1[1]._vptr_KNode;
    iVar2 = ::::Object[(int)pp_Var3].m_nID;
    while (iVar2 != nObjID) {
      pKVar1 = pKVar1->m_pNext;
      if (pKVar1 == (KNode *)0x0) goto LAB_080f95b7;
      pp_Var3 = pKVar1[1]._vptr_KNode;
      iVar2 = ::::Object[(int)pp_Var3].m_nID;
    }
  }
  return (int)pp_Var3;
}

// ============================================================================
// KRegion::FindObject
// Address : 0x080f95c0  |  Size: 78 bytes
// Symbol  : _ZN7KRegion10FindObjectEii
// ============================================================================
/* DWARF original prototype: int FindObject(KRegion * this, int nMapX, int nMapY) */

int __thiscall KRegion::FindObject(KRegion *this,int nMapX,int nMapY)

{
  _func_int_varargs **pp_Var1;
  KNode *pKVar2;
  
                    /* Unresolved local var: KIndexNode * pNode@[DW_OP_reg2(EDX)] */
  pKVar2 = (this->m_ObjList).m_pHead;
  if (pKVar2 != (KNode *)0x0) {
    do {
      pp_Var1 = pKVar2[1]._vptr_KNode;
      if ((::::Object[(int)pp_Var1].m_nMapX == nMapX) && (::::Object[(int)pp_Var1].m_nMapY == nMapY)
         ) {
        return (int)pp_Var1;
      }
      pKVar2 = pKVar2->m_pNext;
    } while (pKVar2 != (KNode *)0x0);
  }
  return 0;
}

// ============================================================================
// KRegion::FindAPlayer
// Address : 0x080f9610  |  Size: 72 bytes
// Symbol  : _ZN7KRegion11FindAPlayerEv
// ============================================================================
/* DWARF original prototype: int FindAPlayer(KRegion * this) */

int __thiscall KRegion::FindAPlayer(KRegion *this)

{
  KNode *pKVar1;
  DWORD DVar2;
  _func_int_varargs **pp_Var3;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  pKVar1 = (this->m_NpcList).m_pHead;
  if (pKVar1 == (KNode *)0x0) {
LAB_080f9651:
    pp_Var3 = (_func_int_varargs **)0x0;
  }
  else {
    pp_Var3 = pKVar1[1]._vptr_KNode;
    DVar2 = ::::Npc[(int)pp_Var3].m_Kind;
    while (DVar2 != 1) {
      pKVar1 = pKVar1->m_pNext;
      if (pKVar1 == (KNode *)0x0) goto LAB_080f9651;
      pp_Var3 = pKVar1[1]._vptr_KNode;
      DVar2 = ::::Npc[(int)pp_Var3].m_Kind;
    }
  }
  return (int)pp_Var3;
}

// ============================================================================
// KRegion::SearchNpc
// Address : 0x080f9660  |  Size: 109 bytes
// Symbol  : _ZN7KRegion9SearchNpcEim
// ============================================================================
/* DWARF original prototype: int SearchNpc(KRegion * this, int nFromNpcIdx, DWORD dwNpcID) */

int __thiscall KRegion::SearchNpc(KRegion *this,int nFromNpcIdx,DWORD dwNpcID)

{
  KNpc *this_00;
  KNode *pKVar1;
  DWORD DVar2;
  BOOL BVar3;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  pKVar1 = (this->m_NpcList).m_pHead;
  if (pKVar1 != (KNode *)0x0) {
    this_00 = ::::Npc + (int)pKVar1[1]._vptr_KNode;
    DVar2 = this_00->m_dwID;
    while (DVar2 != dwNpcID) {
      pKVar1 = pKVar1->m_pNext;
      if (pKVar1 == (KNode *)0x0) {
        return 0;
      }
      this_00 = ::::Npc + (int)pKVar1[1]._vptr_KNode;
      DVar2 = this_00->m_dwID;
    }
    BVar3 = KNpc::IsHide4Npc(this_00,nFromNpcIdx);
    if (BVar3 == 0) {
      return (int)pKVar1[1]._vptr_KNode;
    }
  }
  return 0;
}

// ============================================================================
// KRegion::ClearAllNpcWithName
// Address : 0x080f97e0  |  Size: 205 bytes
// Symbol  : _ZN7KRegion19ClearAllNpcWithNameEP9KSubWorldPKc
// ============================================================================
/* DWARF original prototype: void ClearAllNpcWithName(KRegion * this, KSubWorld * pWorld, LPCSTR
   pszName) */

void __thiscall KRegion::ClearAllNpcWithName(KRegion *this,KSubWorld *pWorld,LPCSTR pszName)

{
  _func_int_varargs **nIdx;
  KNode *pKVar1;
  int iVar2;
  
                    /* Unresolved local var: KIndexNode * pCurNode@[???] */
  if (pszName != (LPCSTR)0x0) {
    pKVar1 = (this->m_NpcList).m_pHead;
    while (pKVar1 != (KNode *)0x0) {
      while( true ) {
        nIdx = pKVar1[1]._vptr_KNode;
        pKVar1 = pKVar1->m_pNext;
        if (((::::Npc[(int)nIdx].m_Kind != 1) && (::::Npc[(int)nIdx].m_Kind != 2)) &&
           (iVar2 = strcmp(pszName,::::Npc[(int)nIdx].Name), iVar2 == 0)) break;
                    /* Unresolved local var: int nCurNpcIdx@[???]
                       Unresolved local var: KIndexNode * pNextNode@[???] */
        if (pKVar1 == (KNode *)0x0) {
          return;
        }
      }
      RemoveNpc(this,pWorld,(int)nIdx);
      DecRef(this,::::Npc[(int)nIdx].m_MapX,::::Npc[(int)nIdx].m_MapY,obj_npc);
      KNpcSet::Remove(&::::NpcSet,(int)nIdx);
    }
  }
  return;
}

// ============================================================================
// KRegion::ClearAllNpc
// Address : 0x080f98b0  |  Size: 160 bytes
// Symbol  : _ZN7KRegion11ClearAllNpcEP9KSubWorld
// ============================================================================
/* DWARF original prototype: void ClearAllNpc(KRegion * this, KSubWorld * pWorld) */

void __thiscall KRegion::ClearAllNpc(KRegion *this,KSubWorld *pWorld)

{
  _func_int_varargs **nIdx;
  KNode *pKVar1;
  
                    /* Unresolved local var: KIndexNode * pCurNode@[???] */
  pKVar1 = (this->m_NpcList).m_pHead;
  do {
    if (pKVar1 == (KNode *)0x0) {
      return;
    }
    while( true ) {
      nIdx = pKVar1[1]._vptr_KNode;
      pKVar1 = pKVar1->m_pNext;
      if ((::::Npc[(int)nIdx].m_Kind == 1) || (::::Npc[(int)nIdx].m_Kind == 2)) break;
      RemoveNpc(this,pWorld,(int)nIdx);
      DecRef(this,::::Npc[(int)nIdx].m_MapX,::::Npc[(int)nIdx].m_MapY,obj_npc);
      KNpcSet::Remove(&::::NpcSet,(int)nIdx);
      if (pKVar1 == (KNode *)0x0) {
        return;
      }
    }
  } while( true );
}

// ============================================================================
// KRegion::FindNpc
// Address : 0x080f9950  |  Size: 261 bytes
// Symbol  : _ZN7KRegion7FindNpcEiiii
// ============================================================================
/* DWARF original prototype: int FindNpc(KRegion * this, int nMapX, int nMapY, int nNpcIdx, int
   nRelation) */

int __thiscall KRegion::FindNpc(KRegion *this,int nMapX,int nMapY,int nNpcIdx,int nRelation)

{
  KNode *pKVar1;
  _func_int_varargs **nId2;
  NPC_RELATION NVar2;
  BOOL BVar3;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  if (this->m_pNpcRef[nMapX + nMapY * 0x10] != '\0') {
    for (pKVar1 = (this->m_NpcList).m_pHead; pKVar1 != (KNode *)0x0; pKVar1 = pKVar1->m_pNext) {
      nId2 = pKVar1[1]._vptr_KNode;
      if ((((::::Npc[(int)nId2].m_Kind != 2) || ((nRelation & 4U) == 0)) &&
          (::::Npc[(int)nId2].m_MapX == nMapX)) && (::::Npc[(int)nId2].m_MapY == nMapY)) {
        if (((nRelation & 2U) != 0) && (nId2 == (_func_int_varargs **)nNpcIdx)) {
          return nNpcIdx;
        }
        NVar2 = KNpcSet::GetRelation(&::::NpcSet,nNpcIdx,(int)nId2);
        if ((((nRelation & NVar2) != 0) &&
            (((nRelation & 0x20U) == 0 || (::::Npc[(int)pKVar1[1]._vptr_KNode].m_Kind == 1)))) &&
           (((nRelation & 0x40U) != 0 ||
            (BVar3 = KNpc::IsHide4Npc(::::Npc + (int)pKVar1[1]._vptr_KNode,nNpcIdx), BVar3 == 0))))
        {
          return (int)pKVar1[1]._vptr_KNode;
        }
      }
    }
  }
  return 0;
}

// ============================================================================
// KRegion::BroadCast
// Address : 0x080f9a60  |  Size: 558 bytes
// Symbol  : _ZN7KRegion9BroadCastEiPvmRii
// ============================================================================
/* DWARF original prototype: void BroadCast(KRegion * this, int nFromNpcIdx, void * pBuffer, DWORD
   dwSize, int * nMaxCount, BOOL bForce) */

void __thiscall
KRegion::BroadCast(KRegion *this,int nFromNpcIdx,void *pBuffer,DWORD dwSize,int *nMaxCount,
                  BOOL bForce)

{
  _func_int_varargs **nIndex;
  BOOL BVar1;
  KNode *pKVar2;
  BYTE m_btSomeFlag;
  WORD m_wTitleID;
  
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nPlayerIndex@[???]
                       Unresolved local var: BOOL bIsPlayerNpcNormalSync@[???] */
  pKVar2 = (this->m_PlayerList).m_pHead;
  if ((pKVar2 == (KNode *)0x0) || (*nMaxCount < 1)) {
    return;
  }
  do {
    nIndex = pKVar2[1]._vptr_KNode;
    if ((::::Player[(int)nIndex].m_nNetConnectIdx < 0) ||
       ((bForce == 0 && (::::Player[(int)nIndex].m_bSleepMode != 0)))) {
LAB_080f9b41:
      *nMaxCount = *nMaxCount + -1;
      pKVar2 = pKVar2->m_pNext;
    }
    else {
      if ((nFromNpcIdx == 0) ||
         (BVar1 = KNpc::IsHide4Npc(::::Npc + nFromNpcIdx,::::Player[(int)nIndex].m_nIndex),
         BVar1 == 0)) {
        if ((::::Player[(int)nIndex].m_nIndex == nFromNpcIdx) ||
           (::::Npc[nFromNpcIdx].m_bIsSyncName == 1)) {
LAB_080f9ace:
          m_btSomeFlag = '\0';
          m_wTitleID = 0;
        }
        else if (*(char *)pBuffer == 'J') {
          m_wTitleID = *(WORD *)((int)pBuffer + 0x12);
          m_btSomeFlag = *(byte *)((int)pBuffer + 0xe);
          *(byte *)((int)pBuffer + 0xe) = m_btSomeFlag & 0xdf;
          *(undefined2 *)((int)pBuffer + 0x12) = 0;
        }
        else {
          if (*(char *)pBuffer != 'K') goto LAB_080f9ace;
          m_btSomeFlag = *(byte *)((int)pBuffer + 0x10);
          m_wTitleID = *(WORD *)((int)pBuffer + 0x11);
          *(byte *)((int)pBuffer + 0x10) = m_btSomeFlag & 0xdf;
          *(undefined2 *)((int)pBuffer + 0x11) = 0;
        }
        BVar1 = CSpectatorMap::IsSpectator(&CSpectatorMap::ms_inst,(int)nIndex);
        if (BVar1 == 0) {
          KPlayer::SendData(::::Player + (int)nIndex,pBuffer,dwSize);
        }
        BVar1 = CSpectatorMap::IsActor(&CSpectatorMap::ms_inst,(int)nIndex);
        if (BVar1 != 0) {
          CSpectatorMap::BroadCast(&CSpectatorMap::ms_inst,(int)nIndex,::::g_pServer,pBuffer,dwSize)
          ;
        }
        if ((::::Player[(int)nIndex].m_nIndex != nFromNpcIdx) &&
           (::::Npc[nFromNpcIdx].m_bIsSyncName != 1)) {
          if (*(char *)pBuffer == 'J') {
            *(BYTE *)((int)pBuffer + 0xe) = m_btSomeFlag;
            *(WORD *)((int)pBuffer + 0x12) = m_wTitleID;
          }
          else if (*(char *)pBuffer == 'K') {
            *(BYTE *)((int)pBuffer + 0x10) = m_btSomeFlag;
            *(WORD *)((int)pBuffer + 0x11) = m_wTitleID;
          }
        }
        goto LAB_080f9b41;
      }
      pKVar2 = pKVar2->m_pNext;
    }
    if (pKVar2 == (KNode *)0x0) {
      return;
    }
    if (*nMaxCount < 1) {
      return;
    }
  } while( true );
}

// ============================================================================
// KRegion::RemoveMissle
// Address : 0x080f9c90  |  Size: 80 bytes
// Symbol  : _ZN7KRegion12RemoveMissleEi
// ============================================================================
/* DWARF original prototype: void RemoveMissle(KRegion * this, int nId) */

void __thiscall KRegion::RemoveMissle(KRegion *this,int nId)

{
  int *piVar1;
  
  if ((0 < nId) && (nId < ::::g_GlobalSetting.m_nMaxMissleCount)) {
    if (0 < ::::Missle[nId].m_Node.m_Ref) {
      KNode::Remove(&::::Missle[nId].m_Node.super_KNode);
      piVar1 = &::::Missle[nId].m_Node.m_Ref;
      *piVar1 = *piVar1 + -1;
    }
  }
  return;
}

// ============================================================================
// KRegion::Close
// Address : 0x080f9ce0  |  Size: 423 bytes
// Symbol  : _ZN7KRegion5CloseEP9KSubWorld
// ============================================================================
/* DWARF original prototype: void Close(KRegion * this, KSubWorld * pWorld) */

void __thiscall KRegion::Close(KRegion *this,KSubWorld *pWorld)

{
  KNode *pKVar1;
  KNode *pKVar2;
  int iVar3;
  KRegion **ppKVar4;
  
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: KIndexNode * pTempNode@[???] */
  memset(this->m_pNpcRef,0,0x200);
  memset(this->m_pObjRef,0,0x200);
  pKVar2 = (this->m_NpcList).m_pHead;
  if (pKVar2 != (KNode *)0x0) {
    while( true ) {
      pKVar1 = pKVar2->m_pNext;
      ::::Npc[(int)pKVar2[1]._vptr_KNode].m_RegionIndex = -1;
      RemoveNpc(this,pWorld,(int)pKVar2[1]._vptr_KNode);
      if (pKVar1 == (KNode *)0x0) break;
      pKVar2 = pKVar1;
    }
  }
  pKVar2 = (this->m_MissleList).m_pHead;
  if (pKVar2 != (KNode *)0x0) {
    while( true ) {
      pKVar1 = pKVar2->m_pNext;
      KMissleSet::Remove(&::::MissleSet,(int)pKVar2[1]._vptr_KNode);
      ::::Missle[(int)pKVar2[1]._vptr_KNode].super_KMissleDataStruct.m_nRegionId = -1;
      KNode::Remove(pKVar2);
      pKVar2[1].m_pNext = (KNode *)((int)&pKVar2[1].m_pNext[-1].m_pList + 3);
      if (pKVar1 == (KNode *)0x0) break;
      pKVar2 = pKVar1;
    }
  }
  pKVar2 = (this->m_ObjList).m_pHead;
  if (pKVar2 != (KNode *)0x0) {
    while( true ) {
      pKVar1 = pKVar2->m_pNext;
      KObjSet::Remove(&::::ObjSet,(int)pKVar2[1]._vptr_KNode);
      ::::Object[(int)pKVar2[1]._vptr_KNode].m_nRegionIdx = -1;
      KNode::Remove(pKVar2);
      (*pKVar2->_vptr_KNode[1])(pKVar2);
      if (pKVar1 == (KNode *)0x0) break;
      pKVar2 = pKVar1;
    }
  }
  pKVar2 = (this->m_PlayerList).m_pHead;
  if (pKVar2 != (KNode *)0x0) {
    while( true ) {
      pKVar1 = pKVar2->m_pNext;
      KNode::Remove(pKVar2);
      pKVar2[1].m_pNext = (KNode *)((int)&pKVar2[1].m_pNext[-1].m_pList + 3);
      if (pKVar1 == (KNode *)0x0) break;
      pKVar2 = pKVar1;
    }
  }
  this->m_RegionID = -1;
  this->m_nIndex = -1;
  this->m_nActiveCount = 0;
  memset(this->m_nConnectRegion,-1,0x20);
  memset(this->m_nConRegionID,-1,0x20);
  ppKVar4 = this->m_pConRegion;
  for (iVar3 = 8; iVar3 != 0; iVar3 = iVar3 + -1) {
    *ppKVar4 = (KRegion *)0x0;
    ppKVar4 = ppKVar4 + 1;
  }
  return;
}

// ============================================================================
// KRegion::RemovePlayer
// Address : 0x080f9e90  |  Size: 89 bytes
// Symbol  : _ZN7KRegion12RemovePlayerEi
// ============================================================================
/* DWARF original prototype: BOOL RemovePlayer(KRegion * this, int nIdx) */

BOOL __thiscall KRegion::RemovePlayer(KRegion *this,int nIdx)

{
  int *piVar1;
  
  if (nIdx - 1U < 0x4af) {
    if (0 < ::::Player[nIdx].m_Node.m_Ref) {
      KNode::Remove(&::::Player[nIdx].m_Node.super_KNode);
      piVar1 = &::::Player[nIdx].m_Node.m_Ref;
      *piVar1 = *piVar1 + -1;
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KRegion::OutputTrapInfo
// Address : 0x080f9ef0  |  Size: 284 bytes
// Symbol  : _ZN7KRegion14OutputTrapInfoEP9KSubWorldP8_IO_FILE
// ============================================================================
/* DWARF original prototype: void OutputTrapInfo(KRegion * this, KSubWorld * pWorld, FILE * pFile)
    */

void __thiscall KRegion::OutputTrapInfo(KRegion *this,KSubWorld *pWorld,FILE *pFile)

{
  _Rb_tree_node_base *dwScriptId;
  KLuaScript *pKVar1;
  _Rb_tree_node_base *p_Var2;
  int nY;
  int nX;
  
                    /* Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> it@[???] */
  p_Var2 = (this->m_mapTraps)._M_t._M_impl._M_header._M_left;
  do {
    while( true ) {
      if (p_Var2 == &(this->m_mapTraps)._M_t._M_impl._M_header) {
        return;
      }
                    /* Unresolved local var: KPOS * pPos@[???]
                       Unresolved local var: DWORD dwScriptId@[???] */
      dwScriptId = p_Var2[1]._M_parent;
      if (dwScriptId != (_Rb_tree_node_base *)0x0) break;
LAB_080f9f13:
                    /* Unresolved local var: void anon_var.dwarf_6d889f@[???] */
      p_Var2 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var2);
    }
                    /* Unresolved local var: KLuaScript * pScript@[???] */
    nX = 0;
    nY = 0;
    KSubWorld::Map2Mps(pWorld,this->m_nIndex,(uint)(byte)(char)p_Var2[1]._M_color,
                       (uint)*(byte *)((int)&p_Var2[1]._M_color + 1),10,10,&nX,&nY);
    pKVar1 = g_GetScript((DWORD)dwScriptId);
    if (pKVar1 == (KLuaScript *)0x0) {
      fprintf((FILE *)pFile,"%d\t%lu\t%d\t%d\t\n",pWorld->m_SubWorldID,(ulong)dwScriptId,nX,nY);
      goto LAB_080f9f13;
    }
    fprintf((FILE *)pFile,"%d\t%s\t%d\t%d\t\n",pWorld->m_SubWorldID,pKVar1->m_szScriptName,nX,nY);
    p_Var2 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var2);
  } while( true );
}

// ============================================================================
// KRegion::AddPlayer
// Address : 0x080fa010  |  Size: 159 bytes
// Symbol  : _ZN7KRegion9AddPlayerEi
// ============================================================================
/* DWARF original prototype: BOOL AddPlayer(KRegion * this, int nIdx) */

BOOL __thiscall KRegion::AddPlayer(KRegion *this,int nIdx)

{
  int *piVar1;
  KList *this_00;
  KPlayer *pKVar2;
  
  if (nIdx - 1U < 0x4af) {
    if (::::Player[nIdx].m_Node.m_Ref == 0) {
      pKVar2 = ::::Player + nIdx;
      this_00 = ::::Player[nIdx].m_Node.super_KNode.m_pList;
      if (this_00 != (KList *)0x0) {
        KList::Remove(this_00,::::Player[nIdx].m_Node.super_KNode.m_pPrev,
                      ::::Player[nIdx].m_Node.super_KNode.m_pNext,&(pKVar2->m_Node).super_KNode);
      }
      KList::Insert(&this->m_PlayerList,(this->m_PlayerList).m_pTail,(KNode *)0x0,
                    &(pKVar2->m_Node).super_KNode);
      piVar1 = &::::Player[nIdx].m_Node.m_Ref;
      *piVar1 = *piVar1 + 1;
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KRegion::BroadCast
// Address : 0x080fa0b0  |  Size: 768 bytes
// Symbol  : _ZN7KRegion9BroadCastEiPvmRiiii
// ============================================================================
/* DWARF original prototype: void BroadCast(KRegion * this, int nFromNpcIdx, void * pBuffer, DWORD
   dwSize, int * nMaxCount, int nOX, int nOY, BOOL bForce) */

void __thiscall
KRegion::BroadCast(KRegion *this,int nFromNpcIdx,void *pBuffer,DWORD dwSize,int *nMaxCount,int nOX,
                  int nOY,BOOL bForce)

{
  _func_int_varargs **nPlayerIndex;
  BOOL BVar1;
  int iVar2;
  byte bVar3;
  undefined2 uVar4;
  KNode *pKVar5;
  bool bVar6;
  
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: int nPlayerIndex@[???]
                       Unresolved local var: int nNpcIndex@[???]
                       Unresolved local var: int nDX@[???]
                       Unresolved local var: int nDY@[???]
                       Unresolved local var: BOOL bIsPlayerNpcNormalSync@[???] */
  bVar6 = false;
  if (*(char *)pBuffer == 'M') {
    bVar6 = ::::Npc[nFromNpcIdx].m_Kind == 1;
  }
  pKVar5 = (this->m_PlayerList).m_pHead;
  if ((pKVar5 == (KNode *)0x0) || (*nMaxCount < 1)) {
    return;
  }
  do {
    nPlayerIndex = pKVar5[1]._vptr_KNode;
    iVar2 = ::::Player[(int)nPlayerIndex].m_nIndex;
    if ((((::::Player[(int)nPlayerIndex].m_nNetConnectIdx < 0) ||
         (0x20 < ::::Npc[iVar2].m_MapX - nOX)) || (0x20 < ::::Npc[iVar2].m_MapY - nOY)) ||
       (((bForce == 0 && (::::Player[(int)nPlayerIndex].m_bSleepMode != 0)) &&
        ((::::Npc[nFromNpcIdx].m_bIsSyncName == 1 || (*(char *)pBuffer != 'J')))))) {
LAB_080fa240:
      *nMaxCount = *nMaxCount + -1;
    }
    else if ((nFromNpcIdx == 0) ||
            (BVar1 = KNpc::IsHide4Npc(::::Npc + nFromNpcIdx,iVar2), BVar1 == 0)) {
                    /* Unresolved local var: int nNowPlayer@[???] */
      if ((bVar6) &&
         (((::::Player[(int)nPlayerIndex].m_bShowPersonInfo != 0 &&
           (::::Npc[nFromNpcIdx].m_Kind == 1)) &&
          (iVar2 = KNpc::GetPlayerIdx(::::Npc + nFromNpcIdx), 0 < iVar2)))) {
        KPlayer::ShowPersonInfo(::::Player + iVar2,(int)nPlayerIndex);
      }
      if ((::::Player[(int)nPlayerIndex].m_nIndex == nFromNpcIdx) ||
         (::::Npc[nFromNpcIdx].m_bIsSyncName == 1)) {
LAB_080fa1c7:
        bVar3 = 0;
        uVar4 = 0;
      }
      else if (*(char *)pBuffer == 'J') {
        bVar3 = *(byte *)((int)pBuffer + 0xe);
        uVar4 = *(undefined2 *)((int)pBuffer + 0x12);
        *(undefined2 *)((int)pBuffer + 0x12) = 0;
        *(byte *)((int)pBuffer + 0xe) = bVar3 & 0xdf;
      }
      else {
        if (*(char *)pBuffer != 'K') goto LAB_080fa1c7;
        bVar3 = *(byte *)((int)pBuffer + 0x10);
        uVar4 = *(undefined2 *)((int)pBuffer + 0x11);
        *(undefined2 *)((int)pBuffer + 0x11) = 0;
        *(byte *)((int)pBuffer + 0x10) = bVar3 & 0xdf;
      }
      BVar1 = CSpectatorMap::IsSpectator(&CSpectatorMap::ms_inst,(int)nPlayerIndex);
      if (BVar1 == 0) {
        KPlayer::SendData(::::Player + (int)nPlayerIndex,pBuffer,dwSize);
      }
      BVar1 = CSpectatorMap::IsActor(&CSpectatorMap::ms_inst,(int)nPlayerIndex);
      if (BVar1 != 0) {
        CSpectatorMap::BroadCast
                  (&CSpectatorMap::ms_inst,(int)nPlayerIndex,::::g_pServer,pBuffer,dwSize);
      }
      if ((::::Player[(int)nPlayerIndex].m_nIndex != nFromNpcIdx) &&
         (::::Npc[nFromNpcIdx].m_bIsSyncName != 1)) {
        if (*(char *)pBuffer == 'J') {
          *(byte *)((int)pBuffer + 0xe) = bVar3;
          *(undefined2 *)((int)pBuffer + 0x12) = uVar4;
        }
        else if (*(char *)pBuffer == 'K') {
          *(byte *)((int)pBuffer + 0x10) = bVar3;
          *(undefined2 *)((int)pBuffer + 0x11) = uVar4;
        }
      }
      goto LAB_080fa240;
    }
    pKVar5 = pKVar5->m_pNext;
    if (pKVar5 == (KNode *)0x0) {
      return;
    }
    if (*nMaxCount < 1) {
      return;
    }
  } while( true );
}

// ============================================================================
// KRegion::Activate
// Address : 0x080fa3b0  |  Size: 390 bytes
// Symbol  : _ZN7KRegion8ActivateEv
// ============================================================================
/* DWARF original prototype: void Activate(KRegion * this) */

void __thiscall KRegion::Activate(KRegion *this)

{
  KNode *pKVar1;
  _func_int_varargs **pp_Var2;
  KNode *pKVar3;
  int iVar4;
  
                    /* Unresolved local var: KIndexNode * pNode@[???]
                       Unresolved local var: KIndexNode * pTmpNode@[???]
                       Unresolved local var: int nCounter@[???] */
  pKVar3 = (this->m_NpcList).m_pHead;
  if (pKVar3 != (KNode *)0x0) {
    iVar4 = 0;
    while( true ) {
      pKVar1 = pKVar3->m_pNext;
      pp_Var2 = pKVar3[1]._vptr_KNode;
      if (iVar4 * 2 == this->m_nNpcSyncCounter) {
        KNpc::NormalSync(::::Npc + (int)pp_Var2,(KPlayer *)0x0);
      }
      KNpc::Activate(::::Npc + (int)pp_Var2);
      if (pKVar1 == (KNode *)0x0) break;
      iVar4 = iVar4 + 1;
      pKVar3 = pKVar1;
    }
  }
  iVar4 = this->m_nNpcSyncCounter + 1;
  this->m_nNpcSyncCounter = iVar4;
  if ((this->m_NpcList).m_nCount * 2 < iVar4) {
    this->m_nNpcSyncCounter = 0;
  }
  pKVar3 = (this->m_ObjList).m_pHead;
  if (pKVar3 != (KNode *)0x0) {
    iVar4 = 0;
    while( true ) {
      pKVar1 = pKVar3->m_pNext;
      if (iVar4 * 2 == this->m_nObjSyncCounter) {
        KObj::SyncState(::::Object + (int)pKVar3[1]._vptr_KNode);
      }
      KObj::Activate(::::Object + (int)pKVar3[1]._vptr_KNode);
      if (pKVar1 == (KNode *)0x0) break;
      iVar4 = iVar4 + 1;
      pKVar3 = pKVar1;
    }
  }
  iVar4 = this->m_nObjSyncCounter + 1;
  this->m_nObjSyncCounter = iVar4;
  if ((this->m_ObjList).m_nCount * 2 < iVar4) {
    this->m_nObjSyncCounter = 0;
  }
  pKVar3 = (this->m_MissleList).m_pHead;
  while (pKVar3 != (KNode *)0x0) {
    pKVar1 = pKVar3->m_pNext;
    KMissle::Activate(::::Missle + (int)pKVar3[1]._vptr_KNode);
    pKVar3 = pKVar1;
  }
  pKVar3 = (this->m_PlayerList).m_pHead;
  while (pKVar3 != (KNode *)0x0) {
    pKVar1 = pKVar3->m_pNext;
    KPlayer::Active(::::Player + (int)pKVar3[1]._vptr_KNode);
    pKVar3 = pKVar1;
  }
  return;
}

// ============================================================================
// KRegion::GetBarrierMin
// Address : 0x080fa540  |  Size: 245 bytes
// Symbol  : _ZN7KRegion13GetBarrierMinEiiiiiii
// ============================================================================
/* DWARF original prototype: BYTE GetBarrierMin(KRegion * this, int nFightMode, int nGridX, int
   nGridY, int nOffX, int nOffY, BOOL bCheckNpc, int nPc) */

BYTE __thiscall
KRegion::GetBarrierMin
          (KRegion *this,int nFightMode,int nGridX,int nGridY,int nOffX,int nOffY,BOOL bCheckNpc,
          int nPc)

{
  uint uVar1;
  uint uVar2;
  long lRet;
  
                    /* Unresolved local var: int nPrecision@[???]
                       Unresolved local var: long lType@[???] */
  uVar2 = this->m_Obstacle[nGridX][nGridY];
  uVar1 = uVar2 & 0xf;
  if (uVar1 == 0) {
    if ((bCheckNpc != 0) &&
       (((nFightMode != 0 || (::::g_GlobalSetting.m_bIsCheckNpcBarrier == 1)) &&
        (this->m_pNpcRef[nGridX + nGridY * 0x10] != '\0')))) {
      return '\x04';
    }
  }
  else {
    uVar2 = (int)uVar2 >> 4 & 0xf;
    if (uVar2 == 3) {
      if (nPc * 0x400 + nOffY <= nOffX) goto LAB_080fa5e7;
    }
    else if (uVar2 < 4) {
      if ((uVar2 != 2) || (nOffY + nOffX <= nPc * -0x400 + 0x8000)) goto LAB_080fa5e7;
    }
    else if (uVar2 == 4) {
      if (nOffX <= nOffY + nPc * -0x400) goto LAB_080fa5e7;
    }
    else if ((uVar2 != 5) || (nPc * 0x400 + 0x8000 <= nOffY + nOffX)) {
LAB_080fa5e7:
      lRet._0_1_ = (BYTE)uVar1;
      return (BYTE)lRet;
    }
  }
  return '\0';
}

// ============================================================================
// KRegion::GetNpcWithName
// Address : 0x080fa640  |  Size: 152 bytes
// Symbol  : _ZN7KRegion14GetNpcWithNameERSt4listIiSaIiEEm
// ============================================================================
/* DWARF original prototype: void GetNpcWithName(KRegion * this, list<int,std::allocator<int>_> *
   listNpc, DWORD dwNameID) */

void __thiscall
KRegion::GetNpcWithName(KRegion *this,list<int,std::allocator<int>_> *listNpc,DWORD dwNameID)

{
  _List_node_base *p_Var1;
  KNode *pKVar2;
  DWORD DVar3;
  _List_node_base *p_Var4;
  
                    /* Unresolved local var: KIndexNode * pCurNode@[???] */
  if (dwNameID != 0) {
    pKVar2 = (this->m_NpcList).m_pHead;
    while (pKVar2 != (KNode *)0x0) {
      while( true ) {
        p_Var1 = (_List_node_base *)pKVar2[1]._vptr_KNode;
        pKVar2 = pKVar2->m_pNext;
        DVar3 = KNpc::GetNameID(::::Npc + (int)p_Var1);
        if ((((DVar3 == dwNameID) && (::::Npc[(int)p_Var1].m_Kind != 1)) &&
            (::::Npc[(int)p_Var1].m_Kind != 2)) &&
           ((::::Npc[(int)p_Var1].m_eDoing != do_death &&
            (::::Npc[(int)p_Var1].m_eDoing != do_revive)))) break;
                    /* Unresolved local var: int nCurNpcIdx@[???]
                       Unresolved local var: KIndexNode * pNextNode@[???]
                       Unresolved local var: _List_node<int> * __tmp@[???] */
        if (pKVar2 == (KNode *)0x0) {
          return;
        }
      }
                    /* Unresolved local var: _List_node<int> * __p@[???] */
      p_Var4 = operator_new(0xc);
      p_Var4[1]._M_next = p_Var1;
      std::_List_node_base::hook(p_Var4);
    }
  }
  return;
}

// ============================================================================
// KRegion::GetTrap
// Address : 0x080fa6e0  |  Size: 99 bytes
// Symbol  : _ZN7KRegion7GetTrapEii
// ============================================================================
/* DWARF original prototype: KTRAP * GetTrap(KRegion * this, int nMapX, int nMapY) */

KTRAP * __thiscall KRegion::GetTrap(KRegion *this,int nMapX,int nMapY)

{
  _Rb_tree_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> local_1c [4];
  KPOS local_a;
  
                    /* Unresolved local var: KPOS sPos@[???]
                       Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> it@[???] */
  if ((((-1 < nMapX) && (-1 < nMapY)) && (nMapX < 0x10)) && (nMapY < 0x20)) {
    local_a.byX = (BYTE)nMapX;
    local_a.byY = (BYTE)nMapY;
    std::
    _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
    ::find(local_1c,&(this->m_mapTraps)._M_t,&local_a);
    if (local_1c[0]._M_node != &(this->m_mapTraps)._M_t._M_impl._M_header) {
      return (KTRAP *)&local_1c[0]._M_node[1]._M_parent;
    }
  }
  return (KTRAP *)0x0;
}

// ============================================================================
// KRegion::LoadServerTrap
// Address : 0x080fa780  |  Size: 445 bytes
// Symbol  : _ZN7KRegion14LoadServerTrapEP8KPakFilem
// ============================================================================
/* DWARF original prototype: BOOL LoadServerTrap(KRegion * this, KPakFile * pFile, DWORD dwDataSize)
    */

BOOL __thiscall KRegion::LoadServerTrap(KRegion *this,KPakFile *pFile,DWORD dwDataSize)

{
  map<KRegion::KPOS,KTRAP,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
  *this_00;
  undefined1 uVar1;
  _Rb_tree_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> _Var2;
  _Rb_tree_node_base *p_Var3;
  int i;
  int local_4c;
  _Rb_tree_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> local_48;
  _Rb_tree_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> local_44 [4];
  int local_34 [3];
  pair<const_KRegion::KPOS,KTRAP> local_28;
  byte local_1c;
  byte local_1b;
  byte local_1a;
  _Rb_tree_node_base *local_18;
  KPOS local_12;
  
                    /* Unresolved local var: KTrapFileHead sTrapFileHead@[???]
                       Unresolved local var: KSPTrap sTrapCell@[???]
                       Unresolved local var: int j@[???] */
  this_00 = &this->m_mapTraps;
  p_Var3 = &(this->m_mapTraps)._M_t._M_impl._M_header;
  std::
  _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
  ::_M_erase(&this_00->_M_t,
             (_Rb_tree_node<std::pair<const_KRegion::KPOS,_KTRAP>_> *)
             (this->m_mapTraps)._M_t._M_impl._M_header._M_parent);
  (this->m_mapTraps)._M_t._M_impl._M_header._M_left = p_Var3;
  (this->m_mapTraps)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapTraps)._M_t._M_impl._M_header._M_right = p_Var3;
  (this->m_mapTraps)._M_t._M_impl._M_node_count = 0;
  if (((pFile == (KPakFile *)0x0) || (dwDataSize < 0xc)) ||
     (KPakFile::Read(pFile,local_34,0xc), local_34[0] * 8 + 0xcU != dwDataSize)) {
    return 0;
  }
  if (0 < local_34[0]) {
    i = 0;
    do {
      KPakFile::Read(pFile,&local_1c,8);
      if (((local_1b < 0x20) && ((uint)local_1a + (uint)local_1c < 0x11)) && (local_1a != 0)) {
        local_4c = 0;
        do {
          local_12.byX = (char)local_4c + local_1c;
          local_12.byY = local_1b;
          std::
          _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
          ::lower_bound(local_44,&this_00->_M_t,&local_12);
                    /* Unresolved local var: KPOS sPos@[???]
                       Unresolved local var: KTRAP * sTrap@[???]
                       Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> __i@[???] */
          if (((local_44[0]._M_node == &(this->m_mapTraps)._M_t._M_impl._M_header) ||
              (uVar1 = (undefined1)local_44[0]._M_node[1]._M_color, local_12.byX < (byte)uVar1)) ||
             ((_Var2._M_node = local_44[0]._M_node, local_12.byX <= (byte)uVar1 &&
              (local_12.byY < *(byte *)((int)&local_44[0]._M_node[1]._M_color + 1))))) {
            local_28.first.byX = local_12.byX;
            local_28.second.dwParam = 0;
            local_28.second.dwScriptId = 0;
            local_28.first.byY = local_12.byY;
            std::
            _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
            ::insert_unique(&local_48,&this_00->_M_t,local_44[0],&local_28);
            _Var2._M_node = local_48._M_node;
          }
          _Var2._M_node[1]._M_left = (_Rb_tree_node_base *)0x0;
          local_4c = local_4c + 1;
          _Var2._M_node[1]._M_parent = local_18;
        } while (local_4c < (int)(uint)local_1a);
      }
      i = i + 1;
    } while (i < local_34[0]);
  }
  return 1;
}

// ============================================================================
// KRegion::LoadObject
// Address : 0x080fa940  |  Size: 582 bytes
// Symbol  : _ZN7KRegion10LoadObjectEPKciii
// ============================================================================
/* DWARF original prototype: BOOL LoadObject(KRegion * this, LPCSTR pszPath, int nSubWorld, int nX,
   int nY) */

BOOL __thiscall KRegion::LoadObject(KRegion *this,LPCSTR pszPath,int nSubWorld,int nX,int nY)

{
  int iVar1;
  BOOL BVar2;
  DWORD DVar3;
  char local_180 [259];
  undefined1 local_7d;
  KPakFile local_7c;
  int local_44;
  DWORD local_40;
  int local_3c;
  DWORD local_38;
  int local_34;
  DWORD local_30;
  int local_2c;
  DWORD local_28;
  uint local_14;
  
                    /* Unresolved local var: char[260] szFile@[???]
                       Unresolved local var: KPakFile cData@[???] */
  snprintf(local_180,0x103,"%s\\v_%03d\\%03d_%s",pszPath,nY,nX,"Region_S.dat");
  local_7d = 0;
  KPakFile::KPakFile(&local_7c);
                    /* try { // try from 080fa9a0 to 080fab12 has its CatchHandler @ 080fab74 */
  BVar2 = KPakFile::Open(&local_7c,local_180);
  if (BVar2 == 0) {
    LoadServerObstacle(this,(KPakFile *)0x0,0);
    nSubWorld = 0;
    LoadServerTrap(this,(KPakFile *)0x0,0);
  }
  else {
                    /* Unresolved local var: DWORD dwHeadSize@[???]
                       Unresolved local var: DWORD dwMaxElemFile@[???]
                       Unresolved local var: KCombinFileSection[6] sElemFile@[???] */
    local_14 = 0;
    DVar3 = KPakFile::Size(&local_7c);
    if (DVar3 < 0x34) {
      nSubWorld = 0;
      memset(this->m_Obstacle,0,0x800);
    }
    else {
      KPakFile::Read(&local_7c,&local_14,4);
      if (local_14 < 7) {
        KPakFile::Read(&local_7c,&local_44,0x30);
      }
      else {
        KPakFile::Read(&local_7c,&local_44,0x30);
        KPakFile::Seek(&local_7c,local_14 * 8 + -0x30,1);
      }
      iVar1 = local_14 * 8 + 4;
      KPakFile::Seek(&local_7c,iVar1 + local_44,0);
      LoadServerObstacle(this,&local_7c,local_40);
      KPakFile::Seek(&local_7c,iVar1 + local_3c,0);
      LoadServerTrap(this,&local_7c,local_38);
      KPakFile::Seek(&local_7c,iVar1 + local_34,0);
      LoadServerNpc(this,nSubWorld,&local_7c,local_30);
      KPakFile::Seek(&local_7c,iVar1 + local_2c,0);
      LoadServerObj(this,nSubWorld,&local_7c,local_28);
    }
                    /* try { // try from 080fab51 to 080fab6e has its CatchHandler @ 080fab74 */
    KPakFile::Close(&local_7c);
  }
  KPakFile::~KPakFile(&local_7c,nSubWorld);
  return 1;
}

// ============================================================================
// KRegion::DelTrap
// Address : 0x080faca0  |  Size: 65 bytes
// Symbol  : _ZN7KRegion7DelTrapEii
// ============================================================================
/* DWARF original prototype: void DelTrap(KRegion * this, int nX, int nY) */

void __thiscall KRegion::DelTrap(KRegion *this,int nX,int nY)

{
  KPOS local_6;
  
  if ((((uint)nX < 0x10) && (-1 < nY)) && (nY < 0x20)) {
                    /* Unresolved local var: KPOS sPos@[???] */
    local_6.byY = (BYTE)nY;
    local_6.byX = (BYTE)nX;
    std::
    _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
    ::erase(&(this->m_mapTraps)._M_t,&local_6);
    return;
  }
  return;
}

// ============================================================================
// KRegion::ClearAllTrap
// Address : 0x080facf0  |  Size: 72 bytes
// Symbol  : _ZN7KRegion12ClearAllTrapEv
// ============================================================================
/* DWARF original prototype: void ClearAllTrap(KRegion * this) */

void __thiscall KRegion::ClearAllTrap(KRegion *this)

{
  _Rb_tree_node_base *p_Var1;
  
  p_Var1 = &(this->m_mapTraps)._M_t._M_impl._M_header;
  std::
  _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
  ::_M_erase(&(this->m_mapTraps)._M_t,
             (_Rb_tree_node<std::pair<const_KRegion::KPOS,_KTRAP>_> *)
             (this->m_mapTraps)._M_t._M_impl._M_header._M_parent);
  (this->m_mapTraps)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapTraps)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapTraps)._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_mapTraps)._M_t._M_impl._M_node_count = 0;
  return;
}

// ============================================================================
// KRegion::AddTrap
// Address : 0x080fad40  |  Size: 226 bytes
// Symbol  : _ZN7KRegion7AddTrapEiimm
// ============================================================================
/* DWARF original prototype: void AddTrap(KRegion * this, int nX, int nY, DWORD dwTrapID, DWORD
   dwParam) */

void __thiscall KRegion::AddTrap(KRegion *this,int nX,int nY,DWORD dwTrapID,DWORD dwParam)

{
  undefined1 uVar1;
  _Rb_tree_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> local_28;
  _Rb_tree_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> local_24;
  pair<const_KRegion::KPOS,KTRAP> local_20;
  KPOS local_12;
  
  if ((((uint)nX < 0x10) && (-1 < nY)) && (nY < 0x20)) {
                    /* Unresolved local var: KPOS sPos@[???]
                       Unresolved local var: KTRAP * sTrap@[???] */
    local_12.byX = (BYTE)nX;
    local_12.byY = (BYTE)nY;
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_KRegion::KPOS,_KTRAP>_> __i@[???] */
    std::
    _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
    ::lower_bound(&local_24,&(this->m_mapTraps)._M_t,&local_12);
    if (((local_24._M_node == &(this->m_mapTraps)._M_t._M_impl._M_header) ||
        (uVar1 = (undefined1)local_24._M_node[1]._M_color, local_12.byX < (byte)uVar1)) ||
       ((local_12.byX <= (byte)uVar1 &&
        (local_12.byY < *(byte *)((int)&local_24._M_node[1]._M_color + 1))))) {
      local_20.second.dwParam = 0;
      local_20.second.dwScriptId = 0;
      local_20.first.byX = local_12.byX;
      local_20.first.byY = local_12.byY;
      std::
      _Rb_tree<KRegion::KPOS,std::pair<const_KRegion::KPOS,_KTRAP>,std::_Select1st<std::pair<const_KRegion::KPOS,_KTRAP>_>,KRegion::less_pos,std::allocator<std::pair<const_KRegion::KPOS,_KTRAP>_>_>
      ::insert_unique(&local_28,&(this->m_mapTraps)._M_t,local_24,&local_20);
      local_28._M_node[1]._M_parent = (_Rb_tree_node_base *)dwTrapID;
      local_28._M_node[1]._M_left = (_Rb_tree_node_base *)dwParam;
    }
    else {
      local_24._M_node[1]._M_parent = (_Rb_tree_node_base *)dwTrapID;
      local_24._M_node[1]._M_left = (_Rb_tree_node_base *)dwParam;
    }
  }
  return;
}

// ============================================================================
// KRegion::AddNpc
// Address : 0x080fae30  |  Size: 221 bytes
// Symbol  : _ZN7KRegion6AddNpcEP9KSubWorldi
// ============================================================================
/* DWARF original prototype: void AddNpc(KRegion * this, KSubWorld * pWorld, int nIdx) */

void __thiscall KRegion::AddNpc(KRegion *this,KSubWorld *pWorld,int nIdx)

{
  int *piVar1;
  KList *this_00;
  KNpc *pKVar2;
  
  if ((0 < nIdx) && (nIdx < ::::g_GlobalSetting.m_nMaxNpcCount)) {
                    /* Unresolved local var: KNpc * pNpc@[???] */
    if (::::Npc[nIdx].m_Node.m_Ref == 0) {
      pKVar2 = ::::Npc + nIdx;
      this_00 = ::::Npc[nIdx].m_Node.super_KNode.m_pList;
      if (this_00 != (KList *)0x0) {
        KList::Remove(this_00,::::Npc[nIdx].m_Node.super_KNode.m_pPrev,
                      ::::Npc[nIdx].m_Node.super_KNode.m_pNext,&(pKVar2->m_Node).super_KNode);
      }
      KList::Insert(&this->m_NpcList,(this->m_NpcList).m_pTail,(KNode *)0x0,
                    &(pKVar2->m_Node).super_KNode);
      pKVar2 = ::::Npc;
      piVar1 = &::::Npc[nIdx].m_Node.m_Ref;
      *piVar1 = *piVar1 + 1;
      if (((pKVar2[nIdx].m_Kind == 2) || (pKVar2[nIdx].m_AiMode == 9)) ||
         (pKVar2[nIdx].m_bActiveRegion == 1)) {
        IncZoneActiveCount(this,pWorld);
        return;
      }
    }
  }
  return;
}

// ============================================================================
// KRegion::AddObj
// Address : 0x080faf10  |  Size: 196 bytes
// Symbol  : _ZN7KRegion6AddObjEi
// ============================================================================
/* DWARF original prototype: void AddObj(KRegion * this, int nIdx) */

void __thiscall KRegion::AddObj(KRegion *this,int nIdx)

{
  KNode *pNode;
  
                    /* Unresolved local var: KIndexNode * pNode@[???] */
  pNode = operator_new(0x18);
  pNode[1]._vptr_KNode = (_func_int_varargs **)nIdx;
  pNode->m_pNext = (KNode *)0x0;
  pNode->m_pPrev = (KNode *)0x0;
  pNode->m_pList = (KList *)0x0;
  pNode->_vptr_KNode = (_func_int_varargs **)&PTR__KIndexNode_0824b930;
  pNode[1].m_pNext = (KNode *)0x0;
  KList::Insert(&this->m_ObjList,(this->m_ObjList).m_pTail,(KNode *)0x0,pNode);
  if ((-1 < ::::Object[nIdx].m_nMapX) && (-1 < ::::Object[nIdx].m_nMapY)) {
    AddRef(this,::::Object[nIdx].m_nMapX,::::Object[nIdx].m_nMapY,obj_object);
    if (0 < ::::Object[nIdx].m_nObstacleKind) {
      AddObstacle(this,::::Object[nIdx].m_nMapX,::::Object[nIdx].m_nMapY,
                  ::::Object[nIdx].m_nObstacleKind);
    }
  }
  return;
}

// ============================================================================
// KRegion::AddMissle
// Address : 0x080fafe0  |  Size: 154 bytes
// Symbol  : _ZN7KRegion9AddMissleEi
// ============================================================================
/* DWARF original prototype: void AddMissle(KRegion * this, int nId) */

void __thiscall KRegion::AddMissle(KRegion *this,int nId)

{
  int *piVar1;
  KList *this_00;
  KMissle *pKVar2;
  
  if ((0 < nId) && (nId < ::::g_GlobalSetting.m_nMaxMissleCount)) {
    if (::::Missle[nId].m_Node.m_Ref == 0) {
      pKVar2 = ::::Missle + nId;
      this_00 = ::::Missle[nId].m_Node.super_KNode.m_pList;
      if (this_00 != (KList *)0x0) {
        KList::Remove(this_00,::::Missle[nId].m_Node.super_KNode.m_pPrev,
                      ::::Missle[nId].m_Node.super_KNode.m_pNext,&(pKVar2->m_Node).super_KNode);
      }
      KList::Insert(&this->m_MissleList,(this->m_MissleList).m_pTail,(KNode *)0x0,
                    &(pKVar2->m_Node).super_KNode);
      piVar1 = &::::Missle[nId].m_Node.m_Ref;
      *piVar1 = *piVar1 + 1;
    }
  }
  return;
}
