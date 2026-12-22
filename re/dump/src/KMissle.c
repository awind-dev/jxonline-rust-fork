/*
 * KMissle
 * Thuc the duong dan, quy dao bay, va cham, ProcessDamage (toan bo 31 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_36d071f3e527825f9bca1ee381b0967edef2d71e686e615bf3267e0fa1e5d521)
 * Functions: 31/31 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x0808b520  ( 949 bytes)  KMissle::GetInfoFromTabFile  [ok]
// 0x0808b8e0  (  40 bytes)  KMissle::GetInfoFromTabFile  [ok]
// 0x0808b910  (  10 bytes)  KMissle::Init  [ok]
// 0x0808b920  (   5 bytes)  KMissle::OnWait  [ok]
// 0x0808b930  (   5 bytes)  KMissle::OnCollision  [ok]
// 0x0808b940  (   5 bytes)  KMissle::OnVanish  [ok]
// 0x0808b950  (  27 bytes)  KMissle::DoFly  [ok]
// 0x0808b970  ( 299 bytes)  KMissle::GetOffsetAxis  [ok]
// 0x0808baa0  (  18 bytes)  KMissle::DoWait  [ok]
// 0x0808bb00  ( 156 bytes)  KMissle::GetNpcSearcher  [ok]
// 0x0808bba0  (  87 bytes)  KMissle::GetMpsPos  [ok]
// 0x0808bc00  ( 226 bytes)  KMissle::CheckNearestCollision  [ok]
// 0x0808bcf0  ( 354 bytes)  KMissle::operator=  [ok]
// 0x0808be60  ( 110 bytes)  KMissle::KMissle  [ok]
// 0x0808bf40  ( 118 bytes)  KMissle::Release  [ok]
// 0x0808bfc0  ( 110 bytes)  KMissle::KMissle  [ok]
// 0x0808c030  ( 413 bytes)  KMissle::GetRelativePos  [ok]
// 0x0808c1d0  ( 779 bytes)  KMissle::CheckBeyondRegion  [ok]
// 0x0808c4e0  (  28 bytes)  KMissle::~KMissle  [ok]
// 0x0808c500  (  24 bytes)  KMissle::~KMissle  [ok]
// 0x0808c520  (  24 bytes)  KMissle::~KMissle  [ok]
// 0x0808c540  ( 295 bytes)  KMissle::DoVanish  [ok]
// 0x0808c670  ( 163 bytes)  KMissle::DoCollision  [ok]
// 0x0808c720  ( 552 bytes)  KMissle::ProcessDamage  [ok]
// 0x0808c950  ( 183 bytes)  KMissle::ProcessCollision  [ok]
// 0x0808ca10  (  77 bytes)  KMissle::ProcessCollision  [ok]
// 0x0808ca60  ( 365 bytes)  KMissle::CheckCollision  [ok]
// 0x0808cbd0  (2196 bytes)  KMissle::StepFly  [ok]
// 0x0808d470  (1134 bytes)  KMissle::PrePareFly  [ok]
// 0x0808d8e0  (1349 bytes)  KMissle::OnFly  [ok]
// 0x0808de30  ( 643 bytes)  KMissle::Activate  [ok]

// ============================================================================
// KMissle::GetInfoFromTabFile
// Address : 0x0808b520  |  Size: 949 bytes
// Symbol  : _ZN7KMissle18GetInfoFromTabFileEP9KITabFilei
// ============================================================================
/* DWARF original prototype: BOOL GetInfoFromTabFile(KMissle * this, KITabFile * pMisslesSetting,
   int nMissleId) */

BOOL __thiscall KMissle::GetInfoFromTabFile(KMissle *this,KITabFile *pMisslesSetting,int nMissleId)

{
  _func_int_varargs **pp_Var1;
  BOOL bAutoExplode;
  BOOL bRangeDamage;
  BOOL bCollideVanish;
  int nTemp;
  int nHeightOld;
  
                    /* Unresolved local var: int nRow@[???] */
  if (0 < nMissleId) {
    pp_Var1 = pMisslesSetting->_vptr_KITabFile;
    (this->super_KMissleDataStruct).m_nMissleId = nMissleId;
    (*pp_Var1[0xb])(pMisslesSetting,nMissleId,"MissleHeight",0,&nHeightOld,1);
    (this->super_KMissleDataStruct).m_nHeight = nHeightOld << 10;
    nTemp = 0;
    (*pMisslesSetting->_vptr_KITabFile[0xb])(pMisslesSetting,nMissleId,"MoveKind",0,&nTemp,1);
    (this->super_KMissleDataStruct).m_eMoveKind = nTemp;
    (*pMisslesSetting->_vptr_KITabFile[0xb])(pMisslesSetting,nMissleId,"FollowKind",0,&nTemp,1);
    (this->super_KMissleDataStruct).m_eFollowKind = nTemp;
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"LifeTime",0,&(this->super_KMissleDataStruct).m_nLifeTime,1
              );
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"Speed",0,&(this->super_KMissleDataStruct).m_nSpeed,1);
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"ResponseSkill",0,
               &(this->super_KMissleDataStruct).m_nSkillId,1);
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"CollidRange",0,
               &(this->super_KMissleDataStruct).m_nCollideRange,1);
    bCollideVanish = 0;
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"ColVanish",0,&bCollideVanish,1);
    (this->super_KMissleDataStruct).m_byCollideVanish = (BYTE)bCollideVanish;
    bRangeDamage = 0;
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"IsRangeDmg",0,&bRangeDamage,1);
    (this->super_KMissleDataStruct).m_byRangeDamage = (BYTE)bRangeDamage;
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"DmgRange",0,
               &(this->super_KMissleDataStruct).m_nDamageRange,1);
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,&DAT_0824e766,0,
               &(this->super_KMissleDataStruct).m_nZAcceleration,1);
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"Zspeed",0,&(this->super_KMissleDataStruct).m_nHeightSpeed,
               1);
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"MissRate",0,&(this->super_KMissleDataStruct).m_nMissRate,1
              );
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"Param1",0,&(this->super_KMissleDataStruct).m_nParam1,1);
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"Param2",0,&(this->super_KMissleDataStruct).m_nParam2,1);
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"Param3",0,&(this->super_KMissleDataStruct).m_nParam3,1);
    bAutoExplode = 0;
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"AutoExplode",0,&bAutoExplode,1);
    (this->super_KMissleDataStruct).m_byAutoExplode = (BYTE)bAutoExplode;
    (*pMisslesSetting->_vptr_KITabFile[0xb])
              (pMisslesSetting,nMissleId,"DmgInterval",0,
               &(this->super_KMissleDataStruct).m_ulDamageInterval,1);
  }
  return (uint)(0 < nMissleId);
}

// ============================================================================
// KMissle::GetInfoFromTabFile
// Address : 0x0808b8e0  |  Size: 40 bytes
// Symbol  : _ZN7KMissle18GetInfoFromTabFileEi
// ============================================================================
/* DWARF original prototype: BOOL GetInfoFromTabFile(KMissle * this, int nMissleId) */

BOOL __thiscall KMissle::GetInfoFromTabFile(KMissle *this,int nMissleId)

{
  BOOL BVar1;
  
  BVar1 = 0;
  if (0 < nMissleId) {
    BVar1 = GetInfoFromTabFile(this,&::::g_MisslesSetting.super_KITabFile,nMissleId);
  }
  return BVar1;
}

// ============================================================================
// KMissle::Init
// Address : 0x0808b910  |  Size: 10 bytes
// Symbol  : _ZN7KMissle4InitEiiiii
// ============================================================================
/* DWARF original prototype: BOOL Init(KMissle * this, int nLauncher, int nMissleId, int nXFactor,
   int nYFactor, int nLevel) */

BOOL __thiscall
KMissle::Init(KMissle *this,int nLauncher,int nMissleId,int nXFactor,int nYFactor,int nLevel)

{
  return 1;
}

// ============================================================================
// KMissle::OnWait
// Address : 0x0808b920  |  Size: 5 bytes
// Symbol  : _ZN7KMissle6OnWaitEv
// ============================================================================
/* DWARF original prototype: void OnWait(KMissle * this) */

void __thiscall KMissle::OnWait(KMissle *this)

{
  return;
}

// ============================================================================
// KMissle::OnCollision
// Address : 0x0808b930  |  Size: 5 bytes
// Symbol  : _ZN7KMissle11OnCollisionEv
// ============================================================================
/* DWARF original prototype: void OnCollision(KMissle * this) */

void __thiscall KMissle::OnCollision(KMissle *this)

{
  return;
}

// ============================================================================
// KMissle::OnVanish
// Address : 0x0808b940  |  Size: 5 bytes
// Symbol  : _ZN7KMissle8OnVanishEv
// ============================================================================
/* DWARF original prototype: void OnVanish(KMissle * this) */

void __thiscall KMissle::OnVanish(KMissle *this)

{
  return;
}

// ============================================================================
// KMissle::DoFly
// Address : 0x0808b950  |  Size: 27 bytes
// Symbol  : _ZN7KMissle5DoFlyEv
// ============================================================================
/* DWARF original prototype: void DoFly(KMissle * this) */

void __thiscall KMissle::DoFly(KMissle *this)

{
  if ((this->super_KMissleDataStruct).m_eMissleStatus != MS_DoFly) {
    (this->super_KMissleDataStruct).m_eMissleStatus = MS_DoFly;
  }
  return;
}

// ============================================================================
// KMissle::GetOffsetAxis
// Address : 0x0808b970  |  Size: 299 bytes
// Symbol  : _ZN7KMissle13GetOffsetAxisEiiiiiiRiS0_S0_
// ============================================================================
BOOL KMissle::GetOffsetAxis
               (int nSubWorld,int nSrcRegionId,int nSrcMapX,int nSrcMapY,int nOffsetMapX,
               int nOffsetMapY,int *nDesRegionId,int *nDesMapX,int *nDesMapY)

{
  int iVar1;
  
                    /* Unresolved local var: int nSearchRegion@[???] */
  *nDesRegionId = -1;
  *nDesMapX = nOffsetMapX + nSrcMapX;
  *nDesMapY = nOffsetMapY + nSrcMapY;
  if (nSrcRegionId < 0) {
    return 0;
  }
  iVar1 = *nDesMapX;
  if (iVar1 < 0) {
    nSrcRegionId = ::::SubWorld[nSubWorld].m_Region[nSrcRegionId].m_nConnectRegion[2];
    *nDesMapX = iVar1 + 0x10;
LAB_0808ba12:
    if (nSrcRegionId < 0) {
      return 0;
    }
  }
  else if ((int)0xf < iVar1) {
    nSrcRegionId = ::::SubWorld[nSubWorld].m_Region[nSrcRegionId].m_nConnectRegion[6];
    *nDesMapX = iVar1 + -0x10;
    goto LAB_0808ba12;
  }
  iVar1 = *nDesMapY;
  if (iVar1 < 0) {
    nSrcRegionId = ::::SubWorld[nSubWorld].m_Region[nSrcRegionId].m_nConnectRegion[4];
    *nDesMapY = iVar1 + 0x20;
  }
  else {
    if (iVar1 < 0x20) goto LAB_0808b9d2;
    nSrcRegionId = ::::SubWorld[nSubWorld].m_Region[nSrcRegionId].m_nConnectRegion[0];
    *nDesMapY = iVar1 + -0x20;
  }
  if (nSrcRegionId < 0) {
    return 0;
  }
LAB_0808b9d2:
  *nDesRegionId = nSrcRegionId;
  return 1;
}

// ============================================================================
// KMissle::DoWait
// Address : 0x0808baa0  |  Size: 18 bytes
// Symbol  : _ZN7KMissle6DoWaitEv
// ============================================================================
/* DWARF original prototype: void DoWait(KMissle * this) */

void __thiscall KMissle::DoWait(KMissle *this)

{
  (this->super_KMissleDataStruct).m_eMissleStatus = MS_DoWait;
  return;
}

// ============================================================================
// KMissle::GetNpcSearcher
// Address : 0x0808bb00  |  Size: 156 bytes
// Symbol  : _ZN7KMissle14GetNpcSearcherEi
// ============================================================================
/* DWARF original prototype: KRegionSearcher GetNpcSearcher(KMissle * this, int nRange) */

KRegionSearcher * __thiscall
KMissle::GetNpcSearcher(KRegionSearcher *__return_storage_ptr__,KMissle *this,int nRange)

{
  int iVar1;
  KSubWorld *pSubWorld;
  
                    /* Unresolved local var: int nMapX@[???]
                       Unresolved local var: int nMapY@[???]
                       Unresolved local var: KSubWorld * pSubworld@[???]
                       Unresolved local var: KRegion * pRegion@[???] */
  pSubWorld = ::::SubWorld + (this->super_KMissleDataStruct).m_nSubWorldId;
  iVar1 = (this->super_KMissleDataStruct).m_nRegionId;
  KRegionSearcher::KRegionSearcher
            (__return_storage_ptr__,enum_npc,pSubWorld,
             pSubWorld->m_Region[iVar1].m_nRegionX / pSubWorld->m_nCellWidth +
             (this->super_KMissleDataStruct).m_nCurrentMapX,
             pSubWorld->m_Region[iVar1].m_nRegionY / pSubWorld->m_nCellHeight +
             (this->super_KMissleDataStruct).m_nCurrentMapY,nRange,
             (this->super_KMissleDataStruct).m_nLauncher,
             (this->super_KMissleDataStruct).m_eRelation | 0x40);
  return __return_storage_ptr__;
}

// ============================================================================
// KMissle::GetMpsPos
// Address : 0x0808bba0  |  Size: 87 bytes
// Symbol  : _ZN7KMissle9GetMpsPosEPiS0_
// ============================================================================
/* DWARF original prototype: void GetMpsPos(KMissle * this, int * pPosX, int * pPosY) */

void __thiscall KMissle::GetMpsPos(KMissle *this,int *pPosX,int *pPosY)

{
  KSubWorld::Map2Mps(::::SubWorld + (this->super_KMissleDataStruct).m_nSubWorldId,
                     (this->super_KMissleDataStruct).m_nRegionId,
                     (this->super_KMissleDataStruct).m_nCurrentMapX,
                     (this->super_KMissleDataStruct).m_nCurrentMapY,
                     (this->super_KMissleDataStruct).m_nXOffset,
                     (this->super_KMissleDataStruct).m_nYOffset,pPosX,pPosY);
  return;
}

// ============================================================================
// KMissle::CheckNearestCollision
// Address : 0x0808bc00  |  Size: 226 bytes
// Symbol  : _ZN7KMissle21CheckNearestCollisionEv
// ============================================================================
/* DWARF original prototype: int CheckNearestCollision(KMissle * this) */

int __thiscall KMissle::CheckNearestCollision(KMissle *this)

{
  int iVar1;
  int iVar2;
  KNpc *pKVar3;
  int iVar4;
  int iVar5;
  int nNpcOffsetX;
  int nNpcOffsetY;
  int nCellWidth;
  int nCellHeight;
  KRegionSearcher local_40;
  
                    /* Unresolved local var: int nSearchRegion@[???]
                       Unresolved local var: BOOL bCollision@[???]
                       Unresolved local var: int nDX@[???]
                       Unresolved local var: int nDY@[???]
                       Unresolved local var: KRegionSearcher cSearcher@[???]
                       Unresolved local var: KNpc * pNpc@[???] */
  iVar2 = (this->super_KMissleDataStruct).m_nSubWorldId;
  iVar5 = ::::SubWorld[iVar2].m_nCellWidth * 0x400;
  iVar2 = ::::SubWorld[iVar2].m_nCellHeight * 0x400;
  GetNpcSearcher(&local_40,this,2);
LAB_0808bc48:
  do {
    pKVar3 = KRegionSearcher::GetNextNpc(&local_40);
    if (pKVar3 == (KNpc *)0x0) {
      return 0;
    }
    iVar4 = (this->super_KMissleDataStruct).m_nCurrentMapX;
    iVar1 = (this->super_KMissleDataStruct).m_nCurrentMapY;
    if (iVar4 != pKVar3->m_MapX) {
      if (iVar4 - pKVar3->m_MapX < 0) {
        iVar4 = (iVar5 - (this->super_KMissleDataStruct).m_nXOffset) + pKVar3->m_OffX;
      }
      else {
        iVar4 = (iVar5 - pKVar3->m_OffX) + (this->super_KMissleDataStruct).m_nXOffset;
      }
      if (iVar5 < iVar4) goto LAB_0808bc48;
    }
    if (iVar1 == pKVar3->m_MapY) goto LAB_0808bca9;
    if (iVar1 - pKVar3->m_MapY < 0) {
      iVar4 = (iVar2 - (this->super_KMissleDataStruct).m_nYOffset) + pKVar3->m_OffY;
    }
    else {
      iVar4 = (iVar2 - pKVar3->m_OffY) + (this->super_KMissleDataStruct).m_nYOffset;
    }
    if (iVar4 <= iVar2) {
LAB_0808bca9:
      return pKVar3->m_Index;
    }
  } while( true );
}

// ============================================================================
// KMissle::operator=
// Address : 0x0808bcf0  |  Size: 354 bytes
// Symbol  : _ZN7KMissleaSERS_
// ============================================================================
/* DWARF original prototype: KMissle * operator=(KMissle * this, KMissle * Missle) */

KMissle * __thiscall KMissle::operator=(KMissle *this,KMissle *Missle)

{
  BYTE BVar1;
  int iVar2;
  anon_struct_dwarf_2d7053 *paVar3;
  
  (Missle->super_KMissleDataStruct).m_byNeedReclaim = '\0';
  (Missle->super_KMissleDataStruct).m_nTempParam1 = 0;
  (Missle->super_KMissleDataStruct).m_nTempParam2 = 0;
  (Missle->super_KMissleDataStruct).m_nMissleTotalMpsX = 0;
  (Missle->super_KMissleDataStruct).m_nMissleTotalMpsY = 0;
  (Missle->super_KMissleDataStruct).m_nDesMapX = 0;
  (Missle->super_KMissleDataStruct).m_nDesMapY = 0;
  (Missle->super_KMissleDataStruct).m_nDesRegion = 0;
  (Missle->super_KMissleDataStruct).m_nFirstReclaimTime = 0;
  (Missle->super_KMissleDataStruct).m_nEndReclaimTime = 0;
  paVar3 = (Missle->super_KMissleDataStruct).m_NeedReclaimPos;
  for (iVar2 = 0xc; iVar2 != 0; iVar2 = iVar2 + -1) {
    paVar3->nRegion = 0;
    paVar3 = (anon_struct_dwarf_2d7053 *)&paVar3->nMapX;
  }
  BVar1 = (this->super_KMissleDataStruct).m_byCollideEvent;
  (Missle->super_KMissleDataStruct).m_nCurrentLife = 0;
  (Missle->super_KMissleDataStruct).m_byCollideEvent = BVar1;
  (Missle->super_KMissleDataStruct).m_byCollideVanish =
       (this->super_KMissleDataStruct).m_byCollideVanish;
  (Missle->super_KMissleDataStruct).m_byRangeDamage =
       (this->super_KMissleDataStruct).m_byRangeDamage;
  (Missle->super_KMissleDataStruct).m_eFollowKind = (this->super_KMissleDataStruct).m_eFollowKind;
  (Missle->super_KMissleDataStruct).m_eMoveKind = (this->super_KMissleDataStruct).m_eMoveKind;
  (Missle->super_KMissleDataStruct).m_nAngle = (this->super_KMissleDataStruct).m_nAngle;
  (Missle->super_KMissleDataStruct).m_nCollideRange =
       (this->super_KMissleDataStruct).m_nCollideRange;
  (Missle->super_KMissleDataStruct).m_nDamageRange = (this->super_KMissleDataStruct).m_nDamageRange;
  iVar2 = (this->super_KMissleDataStruct).m_nHeight;
  (Missle->super_KMissleDataStruct).m_dwFollowNpcID = 0;
  (Missle->super_KMissleDataStruct).m_nFollowNpcIdx = 0;
  (Missle->super_KMissleDataStruct).m_nHeight = iVar2;
  (Missle->super_KMissleDataStruct).m_nLifeTime = (this->super_KMissleDataStruct).m_nLifeTime;
  (Missle->super_KMissleDataStruct).m_nSpeed = (this->super_KMissleDataStruct).m_nSpeed;
  (Missle->super_KMissleDataStruct).m_nParam1 = (this->super_KMissleDataStruct).m_nParam1;
  (Missle->super_KMissleDataStruct).m_nParam2 = (this->super_KMissleDataStruct).m_nParam2;
  (Missle->super_KMissleDataStruct).m_nParam3 = (this->super_KMissleDataStruct).m_nParam3;
  (Missle->super_KMissleDataStruct).m_nCurrentMapZ = (this->super_KMissleDataStruct).m_nHeight >> 10
  ;
  (Missle->super_KMissleDataStruct).m_byFlyEvent = (this->super_KMissleDataStruct).m_byFlyEvent;
  (Missle->super_KMissleDataStruct).m_nFlyEventTime =
       (this->super_KMissleDataStruct).m_nFlyEventTime;
  (Missle->super_KMissleDataStruct).m_nZAcceleration =
       (this->super_KMissleDataStruct).m_nZAcceleration;
  (Missle->super_KMissleDataStruct).m_nHeightSpeed = (this->super_KMissleDataStruct).m_nHeightSpeed;
  (Missle->super_KMissleDataStruct).m_byAutoExplode =
       (this->super_KMissleDataStruct).m_byAutoExplode;
  (Missle->super_KMissleDataStruct).m_ulDamageInterval =
       (this->super_KMissleDataStruct).m_ulDamageInterval;
  (Missle->super_KMissleDataStruct).m_nMissRate = (this->super_KMissleDataStruct).m_nMissRate;
  (Missle->super_KMissleDataStruct).m_nRestHitCount =
       (this->super_KMissleDataStruct).m_nRestHitCount;
  return Missle;
}

// ============================================================================
// KMissle::KMissle
// Address : 0x0808be60  |  Size: 110 bytes
// Symbol  : _ZN7KMissleC1Ev
// ============================================================================
/* DWARF original prototype: void KMissle(KMissle * this) */

void __thiscall KMissle::KMissle(KMissle *this)

{
  this->_vptr_KMissle = (_func_int_varargs **)&PTR__KMissle_0824e7f8;
  (this->m_Node).super_KNode.m_pNext = (KNode *)0x0;
  (this->m_Node).super_KNode.m_pPrev = (KNode *)0x0;
  (this->m_Node).super_KNode.m_pList = (KList *)0x0;
  (this->m_Node).super_KNode._vptr_KNode = (_func_int_varargs **)&PTR__KIndexNode_0824b930;
  (this->m_Node).m_nIndex = 0;
  (this->m_Node).m_Ref = 0;
                    /* Unresolved local var: KMissleDataStruct * pData@[???] */
  memset(&this->super_KMissleDataStruct,0,0x160);
  (this->super_KMissleDataStruct).m_nMissleId = -1;
  return;
}

// ============================================================================
// KMissle::Release
// Address : 0x0808bf40  |  Size: 118 bytes
// Symbol  : _ZN7KMissle7ReleaseEv
// ============================================================================
/* DWARF original prototype: void Release(KMissle * this) */

void __thiscall KMissle::Release(KMissle *this)

{
  KMissleMagicAttribsData *pKVar1;
  KMissleMagicAttribsLink *pKVar2;
  int iVar3;
  
  pKVar1 = this->m_pMagicAttribsData;
  if ((pKVar1 != (KMissleMagicAttribsData *)0x0) &&
     (iVar3 = pKVar1->nRef + -1, pKVar1->nRef = iVar3, iVar3 == 0)) {
    while (pKVar2 = pKVar1->m_pMagicAttribsFirst, pKVar2 != (KMissleMagicAttribsLink *)0x0) {
                    /* Unresolved local var: void anon_var_0@[???] */
      pKVar1->m_pMagicAttribsFirst = pKVar2->m_pNext;
      operator_delete__(pKVar2);
    }
    operator_delete(pKVar1);
  }
  this->m_pMagicAttribsData = (KMissleMagicAttribsData *)0x0;
  (this->super_KMissleDataStruct).m_nLastDamageMapX = 0;
  (this->super_KMissleDataStruct).m_nLastDamageMapY = 0;
  (this->super_KMissleDataStruct).m_nSeries = 0;
  (this->super_KMissleDataStruct).m_btOwerCamp = '\0';
  (this->super_KMissleDataStruct).m_btOwerPKFlag = '\0';
  return;
}

// ============================================================================
// KMissle::KMissle
// Address : 0x0808bfc0  |  Size: 110 bytes
// Symbol  : _ZN7KMissleC2Ev
// ============================================================================
/* DWARF original prototype: void KMissle(KMissle * this) */

void __thiscall KMissle::KMissle(KMissle *this)

{
  this->_vptr_KMissle = (_func_int_varargs **)&PTR__KMissle_0824e7f8;
  (this->m_Node).super_KNode.m_pNext = (KNode *)0x0;
  (this->m_Node).super_KNode.m_pPrev = (KNode *)0x0;
  (this->m_Node).super_KNode.m_pList = (KList *)0x0;
  (this->m_Node).super_KNode._vptr_KNode = (_func_int_varargs **)&PTR__KIndexNode_0824b930;
  (this->m_Node).m_nIndex = 0;
  (this->m_Node).m_Ref = 0;
                    /* Unresolved local var: KMissleDataStruct * pData@[???] */
  memset(&this->super_KMissleDataStruct,0,0x160);
  (this->super_KMissleDataStruct).m_nMissleId = -1;
  return;
}

// ============================================================================
// KMissle::GetRelativePos
// Address : 0x0808c030  |  Size: 413 bytes
// Symbol  : _ZN7KMissle14GetRelativePosERiS0_
// ============================================================================
/* DWARF original prototype: BOOL GetRelativePos(KMissle * this, int * nMpsX, int * nMpsY) */

BOOL __thiscall KMissle::GetRelativePos(KMissle *this,int *nMpsX,int *nMpsY)

{
  int iVar1;
  KNpc *pKVar2;
  
  *nMpsY = 0;
  *nMpsX = 0;
  iVar1 = (this->super_KMissleDataStruct).m_eRelativePosType;
  if (iVar1 != 2) {
    if (iVar1 < 3) {
      if (iVar1 == 1) {
        *nMpsX = (this->super_KMissleDataStruct).m_nRefPX;
        *nMpsY = (this->super_KMissleDataStruct).m_nRefPY;
        return 1;
      }
      return 1;
    }
    if (iVar1 == 3) {
      iVar1 = (this->super_KMissleDataStruct).m_nFollowNpcIdx;
      if (((iVar1 < 1) ||
          (pKVar2 = ::::Npc + iVar1,
          (this->super_KMissleDataStruct).m_dwFollowNpcID != pKVar2->m_dwID)) ||
         (pKVar2->m_SubWorldIndex != (this->super_KMissleDataStruct).m_nSubWorldId)) {
        return 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + pKVar2->m_SubWorldIndex,pKVar2->m_RegionIndex,pKVar2->m_MapX
                         ,pKVar2->m_MapY,pKVar2->m_OffX,pKVar2->m_OffY,nMpsX,nMpsY);
      return 1;
    }
    if (iVar1 != 4) {
      return 1;
    }
    iVar1 = (this->super_KMissleDataStruct).m_nParentMissleIndex;
    if (0 < iVar1) {
      GetMpsPos(::::Missle + iVar1,nMpsX,nMpsY);
      return 1;
    }
  }
  iVar1 = (this->super_KMissleDataStruct).m_nLauncher;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar1].m_SubWorldIndex,::::Npc[iVar1].m_RegionIndex,
                     ::::Npc[iVar1].m_MapX,::::Npc[iVar1].m_MapY,::::Npc[iVar1].m_OffX,
                     ::::Npc[iVar1].m_OffY,nMpsX,nMpsY);
  return 1;
}

// ============================================================================
// KMissle::CheckBeyondRegion
// Address : 0x0808c1d0  |  Size: 779 bytes
// Symbol  : _ZN7KMissle17CheckBeyondRegionEii
// ============================================================================
/* DWARF original prototype: BOOL CheckBeyondRegion(KMissle * this, int nDOffsetX, int nDOffsetY) */

BOOL __thiscall KMissle::CheckBeyondRegion(KMissle *this,int nDOffsetX,int nDOffsetY)

{
  int *piVar1;
  int iVar2;
  BOOL BVar3;
  int local_2c;
  int local_28;
  int nNewRegion;
  int nNewMapY;
  int nNewMapX;
  int nNewYOffset;
  int nNewXOffset;
  
                    /* Unresolved local var: int nOldRegion@[???] */
  if ((this->super_KMissleDataStruct).m_nRegionId < 0) {
    return 0;
  }
  nNewXOffset = 0;
  nNewYOffset = 0;
  nNewMapX = 0;
  nNewMapY = 0;
  nNewRegion = 0;
  if ((this->super_KMissleDataStruct).m_eRelativePosType == 0) {
                    /* Unresolved local var: DWORD nRegionHeight@[???] */
    if (nDOffsetY == 0 && nDOffsetX == 0) {
      return 1;
    }
    iVar2 = (this->super_KMissleDataStruct).m_nSubWorldId;
    if (::::SubWorld[iVar2].m_nCellWidth * 0x400 <
        (nDOffsetX >> 0x1f ^ nDOffsetX) - (nDOffsetX >> 0x1f)) {
      return 0;
    }
    if (::::SubWorld[iVar2].m_nCellHeight * 0x400 <
        (nDOffsetY >> 0x1f ^ nDOffsetY) - (nDOffsetY >> 0x1f)) {
      return 0;
    }
    nNewMapX = (this->super_KMissleDataStruct).m_nCurrentMapX;
    nNewRegion = (this->super_KMissleDataStruct).m_nRegionId;
    nNewXOffset = nDOffsetX + (this->super_KMissleDataStruct).m_nXOffset;
    nNewMapY = (this->super_KMissleDataStruct).m_nCurrentMapY;
    nNewYOffset = nDOffsetY + (this->super_KMissleDataStruct).m_nYOffset;
    if (nNewXOffset < 0) {
      nNewMapX = nNewMapX + -1;
      nNewXOffset = nNewXOffset + ::::SubWorld[iVar2].m_nCellWidth * 0x400;
    }
    else if (::::SubWorld[iVar2].m_nCellWidth * 0x400 < nNewXOffset) {
      nNewXOffset = nNewXOffset + ::::SubWorld[iVar2].m_nCellWidth * -0x400;
      nNewMapX = nNewMapX + 1;
    }
    if (nNewYOffset < 0) {
      nNewMapY = nNewMapY + -1;
      nNewYOffset = nNewYOffset + ::::SubWorld[iVar2].m_nCellHeight * 0x400;
    }
    else if (::::SubWorld[iVar2].m_nCellHeight * 0x400 < nNewYOffset) {
      nNewMapY = nNewMapY + 1;
      nNewYOffset = nNewYOffset + ::::SubWorld[iVar2].m_nCellHeight * -0x400;
    }
    if (nNewMapX < 0) {
      nNewRegion = ::::SubWorld[iVar2].m_Region[nNewRegion].m_nConnectRegion[2];
      nNewMapX = nNewMapX + 0x10;
    }
    else if (0xf < (uint)nNewMapX) {
      nNewMapX = nNewMapX + -0x10;
      nNewRegion = ::::SubWorld[iVar2].m_Region[nNewRegion].m_nConnectRegion[6];
    }
    if (nNewRegion < 0) {
      return 0;
    }
    if (nNewMapY < 0) {
      nNewMapY = nNewMapY + 0x20;
      nNewRegion = ::::SubWorld[iVar2].m_Region[nNewRegion].m_nConnectRegion[4];
    }
    else {
      if (nNewMapY < 0x20) goto LAB_0808c381;
      nNewMapY = nNewMapY + -0x20;
      nNewRegion = ::::SubWorld[iVar2].m_Region[nNewRegion].m_nConnectRegion[0];
    }
  }
  else {
    piVar1 = &(this->super_KMissleDataStruct).m_nMissleTotalMpsX;
                    /* Unresolved local var: int nLauncherMpsX@[???]
                       Unresolved local var: int nLauncherMpsY@[???] */
    *piVar1 = *piVar1 + nDOffsetX;
    piVar1 = &(this->super_KMissleDataStruct).m_nMissleTotalMpsY;
    *piVar1 = *piVar1 + nDOffsetY;
    BVar3 = GetRelativePos(this,&local_28,&local_2c);
    if (BVar3 == 0) {
      return 0;
    }
    KSubWorld::Mps2Map(::::SubWorld + (this->super_KMissleDataStruct).m_nSubWorldId,
                       ((this->super_KMissleDataStruct).m_nMissleTotalMpsX >> 10) + local_28,
                       ((this->super_KMissleDataStruct).m_nMissleTotalMpsY >> 10) + local_2c,
                       &nNewRegion,&nNewMapX,&nNewMapY,&nNewXOffset,&nNewYOffset);
  }
  if (nNewRegion < 0) {
    return 0;
  }
LAB_0808c381:
  (this->super_KMissleDataStruct).m_nRegionId = nNewRegion;
  (this->super_KMissleDataStruct).m_nCurrentMapY = nNewMapY;
  (this->super_KMissleDataStruct).m_nCurrentMapX = nNewMapX;
  (this->super_KMissleDataStruct).m_nXOffset = nNewXOffset;
  (this->super_KMissleDataStruct).m_nYOffset = nNewYOffset;
  return 1;
}

// ============================================================================
// KMissle::~KMissle
// Address : 0x0808c4e0  |  Size: 28 bytes
// Symbol  : _ZN7KMissleD0Ev
// ============================================================================
/* DWARF original prototype: void ~KMissle(KMissle * this, int __in_chrg) */

void __thiscall KMissle::~KMissle(KMissle *this,int __in_chrg)

{
  this->_vptr_KMissle = (_func_int_varargs **)&PTR__KMissle_0824e7f8;
  (this->m_Node).super_KNode._vptr_KNode = (_func_int_varargs **)&PTR__KNode_0824b970;
  operator_delete(this);
  return;
}

// ============================================================================
// KMissle::~KMissle
// Address : 0x0808c500  |  Size: 24 bytes
// Symbol  : _ZN7KMissleD1Ev
// ============================================================================
/* DWARF original prototype: void ~KMissle(KMissle * this, int __in_chrg) */

void __thiscall KMissle::~KMissle(KMissle *this,int __in_chrg)

{
  this->_vptr_KMissle = (_func_int_varargs **)&PTR__KMissle_0824e7f8;
  (this->m_Node).super_KNode._vptr_KNode = (_func_int_varargs **)&PTR__KNode_0824b970;
  return;
}

// ============================================================================
// KMissle::~KMissle
// Address : 0x0808c520  |  Size: 24 bytes
// Symbol  : _ZN7KMissleD2Ev
// ============================================================================
/* DWARF original prototype: void ~KMissle(KMissle * this, int __in_chrg) */

void __thiscall KMissle::~KMissle(KMissle *this,int __in_chrg)

{
  this->_vptr_KMissle = (_func_int_varargs **)&PTR__KMissle_0824e7f8;
  (this->m_Node).super_KNode._vptr_KNode = (_func_int_varargs **)&PTR__KNode_0824b970;
  return;
}

// ============================================================================
// KMissle::DoVanish
// Address : 0x0808c540  |  Size: 295 bytes
// Symbol  : _ZN7KMissle8DoVanishEi
// ============================================================================
/* DWARF original prototype: void DoVanish(KMissle * this, BOOL bCheckVanishEvent) */

void __thiscall KMissle::DoVanish(KMissle *this,BOOL bCheckVanishEvent)

{
  int iVar1;
  KNode *pKVar2;
  ulong ulSkillID;
  ulong ulSkillLevel;
  KSubWorld *pKVar3;
  KNode *pNode;
  KSkill *this_00;
  
  if ((this->super_KMissleDataStruct).m_eMissleStatus != MS_DoVanish) {
    if ((bCheckVanishEvent != 0) && ((this->super_KMissleDataStruct).m_bVanishedEvent != 0)) {
                    /* Unresolved local var: KSkill * pOrdinSkill@[???] */
      ulSkillID = (this->super_KMissleDataStruct).m_nSkillId;
      ulSkillLevel = (this->super_KMissleDataStruct).m_nLevel;
                    /* Unresolved local var: KSkill * pSkill@[???] */
      if (((ulSkillID - 1 < 1999) && ((0 < (int)ulSkillLevel && ((int)ulSkillLevel < 0x40)))) &&
         ((this_00 = *(KSkill **)
                      (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                      (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc), this_00 != (KSkill *)0x0 ||
          (this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
          this_00 != (KSkill *)0x0)))) {
        KSkill::Vanish(this_00,this);
      }
    }
    pKVar3 = ::::SubWorld;
    iVar1 = (this->super_KMissleDataStruct).m_nSubWorldId;
    pKVar2 = (KNode *)(this->super_KMissleDataStruct).m_nMissleId;
                    /* Unresolved local var: KWorldMsgNode * pNode@[???] */
    pNode = operator_new(0x20);
    pNode->m_pNext = (KNode *)0x0;
    pNode->m_pPrev = (KNode *)0x0;
    pNode->m_pList = (KList *)0x0;
    pNode->_vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
    pNode[1]._vptr_KNode = (_func_int_varargs **)0xfa1;
    pNode[1].m_pNext = pKVar2;
    pNode[1].m_pPrev = (KNode *)0x0;
    pNode[1].m_pList = (KList *)0x0;
    KList::Insert(&pKVar3[iVar1].m_WorldMessage.m_LocalMsgQueue,
                  pKVar3[iVar1].m_WorldMessage.m_LocalMsgQueue.m_pTail,(KNode *)0x0,pNode);
    (this->super_KMissleDataStruct).m_eMissleStatus = MS_DoVanish;
  }
  return;
}

// ============================================================================
// KMissle::DoCollision
// Address : 0x0808c670  |  Size: 163 bytes
// Symbol  : _ZN7KMissle11DoCollisionEv
// ============================================================================
/* DWARF original prototype: void DoCollision(KMissle * this) */

void __thiscall KMissle::DoCollision(KMissle *this)

{
  ulong ulSkillID;
  ulong ulSkillLevel;
  KSkill *this_00;
  
  if ((this->super_KMissleDataStruct).m_eMissleStatus != MS_DoCollision) {
    if ((this->super_KMissleDataStruct).m_byCollideEvent != '\0') {
                    /* Unresolved local var: KSkill * pOrdinSkill@[???] */
      ulSkillID = (this->super_KMissleDataStruct).m_nSkillId;
      ulSkillLevel = (this->super_KMissleDataStruct).m_nLevel;
                    /* Unresolved local var: KSkill * pSkill@[???] */
      if ((((ulSkillID - 1 < 1999) && (0 < (int)ulSkillLevel)) && ((int)ulSkillLevel < 0x40)) &&
         ((this_00 = *(KSkill **)
                      (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                      (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc), this_00 != (KSkill *)0x0 ||
          (this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
          this_00 != (KSkill *)0x0)))) {
        KSkill::Collidsion(this_00,this);
      }
    }
    if ((this->super_KMissleDataStruct).m_byCollideVanish != '\0') {
      DoVanish(this,1);
      return;
    }
    (this->super_KMissleDataStruct).m_eMissleStatus = MS_DoFly;
  }
  return;
}

// ============================================================================
// KMissle::ProcessDamage
// Address : 0x0808c720  |  Size: 552 bytes
// Symbol  : _ZN7KMissle13ProcessDamageEi
// ============================================================================
/* DWARF original prototype: BOOL ProcessDamage(KMissle * this, int nNpcIdx) */

BOOL __thiscall KMissle::ProcessDamage(KMissle *this,int nNpcIdx)

{
  KMissleMagicAttribsLink *pKVar1;
  int iVar2;
  UINT UVar3;
  BOOL BVar4;
  
  iVar2 = (this->super_KMissleDataStruct).m_nMissRate;
  if (iVar2 != 0) {
    UVar3 = g_Random(100);
    if ((int)UVar3 < iVar2) {
      g_120DBG((this->super_KMissleDataStruct).m_nLauncher,nNpcIdx,"Missle nMissRate = %d%%, Miss!",
               (this->super_KMissleDataStruct).m_nMissRate);
      return 0;
    }
    g_120DBG((this->super_KMissleDataStruct).m_nLauncher,nNpcIdx,"Missle nMissRate = %d%%, Hit!",
             (this->super_KMissleDataStruct).m_nMissRate);
  }
  BVar4 = 0;
  if (this->m_pMagicAttribsData != (KMissleMagicAttribsData *)0x0) {
                    /* Unresolved local var: KMissleMagicAttribsLink * pAttribsLink@[???] */
    for (pKVar1 = this->m_pMagicAttribsData->m_pMagicAttribsFirst;
        pKVar1 != (KMissleMagicAttribsLink *)0x0; pKVar1 = pKVar1->m_pNext) {
      BVar4 = KNpc::ReceiveDamage(::::Npc + nNpcIdx,(this->super_KMissleDataStruct).m_nLauncher,
                                  (this->super_KMissleDataStruct).m_nSeries,
                                  (uint)((this->super_KMissleDataStruct).m_byIsMelee != '\0'),
                                  pKVar1->m_sDamageAttribs,
                                  (uint)((this->super_KMissleDataStruct).m_byUseAttackRating != '\0'
                                        ),(this->super_KMissleDataStruct).m_nDoHurt,
                                  (this->super_KMissleDataStruct).m_eRelation,pKVar1->m_nSkillID);
      if (BVar4 != 0) {
        if (0 < pKVar1->m_nStateAttribsNum) {
          KNpc::SetStateSkillEffect
                    (::::Npc + nNpcIdx,(this->super_KMissleDataStruct).m_nLauncher,
                     pKVar1->m_nSkillID,pKVar1->m_nSkillLevel,pKVar1->m_sStateAttribs,
                     pKVar1->m_nStateAttribsNum,pKVar1->m_sStateAttribs[0].nValue[1],0,0,0,0,0);
        }
        if (0 < pKVar1->m_nImmediateAttribsNum) {
          KNpc::SetImmediatelySkillEffect
                    (::::Npc + nNpcIdx,(this->super_KMissleDataStruct).m_nLauncher,
                     pKVar1->m_pImmediateAttribs,pKVar1->m_nImmediateAttribsNum);
        }
      }
    }
    iVar2 = (this->super_KMissleDataStruct).m_nRestHitCount;
    BVar4 = 1;
    if (iVar2 != 0) {
      iVar2 = iVar2 + -1;
      (this->super_KMissleDataStruct).m_nRestHitCount = iVar2;
      if (iVar2 == 0) {
        DoVanish(this,1);
      }
      g_120DBG((this->super_KMissleDataStruct).m_nLauncher,nNpcIdx,"Missle nRestHitCount = %d",
               (this->super_KMissleDataStruct).m_nRestHitCount);
      BVar4 = 1;
    }
  }
  return BVar4;
}

// ============================================================================
// KMissle::ProcessCollision
// Address : 0x0808c950  |  Size: 183 bytes
// Symbol  : _ZN7KMissle16ProcessCollisionEiiiiii
// ============================================================================
/* DWARF original prototype: int ProcessCollision(KMissle * this, int nLauncherIdx, int nRegionId,
   int nMapX, int nMapY, int nRange, int eRelation) */

int __thiscall
KMissle::ProcessCollision
          (KMissle *this,int nLauncherIdx,int nRegionId,int nMapX,int nMapY,int nRange,int eRelation
          )

{
  ulong uVar1;
  KNpc *pKVar2;
  BOOL BVar3;
  int iVar4;
  KRegionSearcher local_40;
  
                    /* Unresolved local var: int nSubWorld@[???]
                       Unresolved local var: int nRegion@[???]
                       Unresolved local var: int nRet@[???]
                       Unresolved local var: KRegionSearcher cSearcher@[???]
                       Unresolved local var: KNpc * pNpc@[???] */
  uVar1 = (this->super_KMissleDataStruct).m_ulDamageInterval;
  if (uVar1 != 0) {
    if ((uint)::::g_SubWorldSet.m_nLoopRate <= (this->super_KMissleDataStruct).m_ulNextCalDamageTime
       ) {
      return -1;
    }
    (this->super_KMissleDataStruct).m_ulNextCalDamageTime = ::::g_SubWorldSet.m_nLoopRate + uVar1;
  }
  if ((nLauncherIdx < 1) || (nRange < 1)) {
    return 0;
  }
  iVar4 = 0;
  (this->super_KMissleDataStruct).m_nLastDamageMapX = (this->super_KMissleDataStruct).m_nCurrentMapX
  ;
  (this->super_KMissleDataStruct).m_nLastDamageMapY = (this->super_KMissleDataStruct).m_nCurrentMapY
  ;
  GetNpcSearcher(&local_40,this,nRange);
  do {
    do {
      pKVar2 = KRegionSearcher::GetNextNpcRound(&local_40);
      if (pKVar2 == (KNpc *)0x0) {
        return iVar4;
      }
    } while (0x14 < pKVar2->m_Height);
    BVar3 = ProcessDamage(this,pKVar2->m_Index);
    iVar4 = (iVar4 + 1) - (uint)(BVar3 == 0);
  } while ((this->super_KMissleDataStruct).m_eMissleStatus != MS_DoVanish);
  return iVar4;
}

// ============================================================================
// KMissle::ProcessCollision
// Address : 0x0808ca10  |  Size: 77 bytes
// Symbol  : _ZN7KMissle16ProcessCollisionEv
// ============================================================================
/* DWARF original prototype: int ProcessCollision(KMissle * this) */

int __thiscall KMissle::ProcessCollision(KMissle *this)

{
  int iVar1;
  
  if ((this->super_KMissleDataStruct).m_byClientSend == '\0') {
    iVar1 = ProcessCollision(this,(this->super_KMissleDataStruct).m_nLauncher,
                             (this->super_KMissleDataStruct).m_nRegionId,
                             (this->super_KMissleDataStruct).m_nCurrentMapX,
                             (this->super_KMissleDataStruct).m_nCurrentMapY,
                             (this->super_KMissleDataStruct).m_nDamageRange,
                             (this->super_KMissleDataStruct).m_eRelation);
    return iVar1;
  }
  return 0;
}

// ============================================================================
// KMissle::CheckCollision
// Address : 0x0808ca60  |  Size: 365 bytes
// Symbol  : _ZN7KMissle14CheckCollisionEv
// ============================================================================
/* DWARF original prototype: int CheckCollision(KMissle * this) */

int __thiscall KMissle::CheckCollision(KMissle *this)

{
  int iVar1;
  int iVar2;
  uint uVar3;
  KNpc *pKVar4;
  int iVar5;
  KRegionSearcher local_40;
  
                    /* Unresolved local var: int nAbsX@[???]
                       Unresolved local var: int nAbsY@[???]
                       Unresolved local var: int nCellWidth@[???]
                       Unresolved local var: int nCellHeight@[???]
                       Unresolved local var: int nRMx@[???]
                       Unresolved local var: int nRMy@[???]
                       Unresolved local var: int nSearchRegion@[???]
                       Unresolved local var: int nNpcIdx@[???]
                       Unresolved local var: int nDX@[???]
                       Unresolved local var: int nDY@[???]
                       Unresolved local var: int nNpcOffsetX@[???]
                       Unresolved local var: int nNpcOffsetY@[???]
                       Unresolved local var: BOOL bCollision@[???]
                       Unresolved local var: int nColRegion@[???]
                       Unresolved local var: int nColMapX@[???]
                       Unresolved local var: int nColMapY@[???] */
  iVar5 = (this->super_KMissleDataStruct).m_nCurrentMapZ;
  if (iVar5 < 1) {
    return -1;
  }
  if (iVar5 < 0x15) {
    iVar5 = (this->super_KMissleDataStruct).m_nRegionId;
    if (iVar5 < 0) {
      return -1;
    }
    iVar2 = (this->super_KMissleDataStruct).m_nCollideRange;
    if (iVar2 < 2) {
      if ((((this->super_KMissleDataStruct).m_byNeedReclaim == '\0') ||
          (iVar2 = (this->super_KMissleDataStruct).m_nCurrentLife,
          iVar2 < (this->super_KMissleDataStruct).m_nFirstReclaimTime)) ||
         (iVar1 = (this->super_KMissleDataStruct).m_nEndReclaimTime,
         iVar2 != iVar1 && iVar1 <= iVar2)) {
        iVar5 = KRegion::FindNpc(::::SubWorld[(this->super_KMissleDataStruct).m_nSubWorldId].
                                 m_Region + iVar5,(this->super_KMissleDataStruct).m_nCurrentMapX,
                                 (this->super_KMissleDataStruct).m_nCurrentMapY,
                                 (this->super_KMissleDataStruct).m_nLauncher,
                                 (this->super_KMissleDataStruct).m_eRelation | 0x40);
      }
      else {
        if (iVar2 == iVar1) {
          (this->super_KMissleDataStruct).m_byNeedReclaim = '\0';
        }
        iVar5 = CheckNearestCollision(this);
      }
      if ((iVar5 < 1) || (pKVar4 = ::::Npc + iVar5, 0x14 < pKVar4->m_Height)) goto LAB_0808ca83;
    }
    else {
      GetNpcSearcher(&local_40,this,iVar2);
      do {
        pKVar4 = KRegionSearcher::GetNextNpc(&local_40);
        if (pKVar4 == (KNpc *)0x0) goto LAB_0808ca83;
      } while (0x14 < pKVar4->m_Height);
    }
                    /* Unresolved local var: int nRet@[???] */
    if ((this->super_KMissleDataStruct).m_nDamageRange == 1) {
      iVar5 = ProcessCollision(this,(this->super_KMissleDataStruct).m_nLauncher,
                               pKVar4->m_RegionIndex,pKVar4->m_MapX,pKVar4->m_MapY,1,
                               (this->super_KMissleDataStruct).m_eRelation);
    }
    else {
      iVar5 = ProcessCollision(this);
    }
    uVar3 = (uint)(iVar5 != -1);
  }
  else {
LAB_0808ca83:
                    /* Unresolved local var: KRegionSearcher cSearcher@[???]
                       Unresolved local var: KNpc * pNpc@[???] */
    uVar3 = 0;
  }
  return uVar3;
}

// ============================================================================
// KMissle::StepFly
// Address : 0x0808cbd0  |  Size: 2196 bytes
// Symbol  : _ZN7KMissle7StepFlyEii
// ============================================================================
/* DWARF original prototype: BOOL StepFly(KMissle * this, int nMoveSpeed, BOOL bCheckColide) */

BOOL __thiscall KMissle::StepFly(KMissle *this,int nMoveSpeed,BOOL bCheckColide)

{
  int *piVar1;
  eMissleMoveKind eVar2;
  KNode *pKVar3;
  KNode *pKVar4;
  KList *pKVar5;
  ulong ulSkillID;
  ulong ulSkillLevel;
  double __x;
  KNpc *pKVar6;
  KSubWorld *pKVar7;
  BYTE BVar8;
  BOOL BVar9;
  INT IVar10;
  INT IVar11;
  int iVar12;
  KNode *pNode;
  KSkill *this_00;
  int iVar13;
  int iVar14;
  int iVar15;
  double dVar16;
  double dVar17;
  INT local_68;
  INT local_60;
  int *local_44;
  int local_40;
  int local_3c;
  int local_38;
  int local_24;
  int local_20 [4];
  
                    /* Unresolved local var: int nDOffsetX@[???]
                       Unresolved local var: int nDOffsetY@[???] */
  if ((nMoveSpeed == 0) && ((this->super_KMissleDataStruct).m_eMoveKind != MISSLE_MMK_Stand)) {
LAB_0808ccf8:
    BVar9 = 0;
  }
  else {
                    /* Unresolved local var: int nBarrierKind@[???] */
    BVar8 = KSubWorld::TestBarrier
                      (::::SubWorld + (this->super_KMissleDataStruct).m_nSubWorldId,-1,
                       (this->super_KMissleDataStruct).m_nRegionId,
                       (this->super_KMissleDataStruct).m_nCurrentMapX,
                       (this->super_KMissleDataStruct).m_nCurrentMapY,
                       (this->super_KMissleDataStruct).m_nXOffset,
                       (this->super_KMissleDataStruct).m_nYOffset,0,0);
    if ((BVar8 != '\x01') && (BVar8 != '\x03')) {
                    /* Unresolved local var: int nCheckResult@[???] */
      if ((bCheckColide != 0) && (iVar12 = CheckCollision(this), iVar12 != 0)) {
        if (iVar12 == -1) {
          if (((this->super_KMissleDataStruct).m_byAutoExplode != '\0') &&
             (ProcessCollision(this), (this->super_KMissleDataStruct).m_byCollideEvent != '\0')) {
                    /* Unresolved local var: KSkill * pOrdinSkill@[???] */
            ulSkillID = (this->super_KMissleDataStruct).m_nSkillId;
            ulSkillLevel = (this->super_KMissleDataStruct).m_nLevel;
                    /* Unresolved local var: KSkill * pSkill@[???] */
            if (((ulSkillID - 1 < 1999) && ((0 < (int)ulSkillLevel && ((int)ulSkillLevel < 0x40))))
               && ((this_00 = *(KSkill **)
                               (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                               (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc),
                   this_00 != (KSkill *)0x0 ||
                   (this_00 = KSkillManager::InstanceSkill
                                        (&::::g_SkillManager,ulSkillID,ulSkillLevel),
                   this_00 != (KSkill *)0x0)))) {
              KSkill::Collidsion(this_00,this);
              return 2;
            }
          }
          goto LAB_0808cc72;
        }
        if (iVar12 == 1) {
          return 1;
        }
      }
      if ((this->super_KMissleDataStruct).m_eMissleStatus == MS_DoFly) {
        eVar2 = (this->super_KMissleDataStruct).m_eMoveKind;
        if (eVar2 == MISSLE_MMK_Helix) {
                    /* Unresolved local var: int nPreAngle@[???]
                       Unresolved local var: int dx@[???]
                       Unresolved local var: int dy@[???] */
          iVar12 = (this->super_KMissleDataStruct).m_nAngle;
          local_60 = iVar12 + -1;
          if (local_60 < 0) {
            local_60 = 0x3f;
          }
          (this->super_KMissleDataStruct).m_nDir = iVar12 + 0x10;
          if (0x3f < iVar12 + 0x10) {
            (this->super_KMissleDataStruct).m_nDir = iVar12 + -0x30;
          }
          iVar13 = (this->super_KMissleDataStruct).m_nCurrentLife;
          IVar10 = g_InternalDirSinCos(::::g_nCos,iVar12,0x40);
          IVar11 = g_InternalDirSinCos(::::g_nCos,local_60,0x40);
          iVar13 = (iVar13 + 0x32 + nMoveSpeed) * (IVar10 - IVar11);
          iVar12 = (this->super_KMissleDataStruct).m_nCurrentLife;
          IVar10 = g_InternalDirSinCos(::::g_nSin,(this->super_KMissleDataStruct).m_nAngle,0x40);
          IVar11 = g_InternalDirSinCos(::::g_nSin,local_60,0x40);
          pKVar6 = ::::Npc;
          iVar12 = (IVar10 - IVar11) * (iVar12 + 0x32 + nMoveSpeed);
          if ((this->super_KMissleDataStruct).m_nParam2 == 0) {
                    /* Unresolved local var: int nOldRegion@[???]
                       Unresolved local var: KWorldMsgNode * pNode@[???] */
            pKVar3 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
            iVar14 = (this->super_KMissleDataStruct).m_nLauncher;
            pKVar4 = (KNode *)::::Npc[iVar14].m_RegionIndex;
            (this->super_KMissleDataStruct).m_nRegionId = (int)pKVar4;
            (this->super_KMissleDataStruct).m_nCurrentMapX = pKVar6[iVar14].m_MapX;
            (this->super_KMissleDataStruct).m_nCurrentMapY = pKVar6[iVar14].m_MapY;
            (this->super_KMissleDataStruct).m_nXOffset = pKVar6[iVar14].m_OffX;
            (this->super_KMissleDataStruct).m_nYOffset = pKVar6[iVar14].m_OffY;
            pKVar7 = ::::SubWorld;
            if (pKVar4 != pKVar3) {
              pKVar5 = (KList *)(this->super_KMissleDataStruct).m_nMissleId;
              iVar14 = (this->super_KMissleDataStruct).m_nSubWorldId;
              pNode = operator_new(0x20);
              pNode[1].m_pNext = pKVar3;
              pNode->m_pNext = (KNode *)0x0;
              pNode->m_pPrev = (KNode *)0x0;
              pNode->m_pList = (KList *)0x0;
              pNode->_vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
              pNode[1]._vptr_KNode = (_func_int_varargs **)0xfa2;
              pNode[1].m_pPrev = pKVar4;
              pNode[1].m_pList = pKVar5;
              KList::Insert(&pKVar7[iVar14].m_WorldMessage.m_LocalMsgQueue,
                            pKVar7[iVar14].m_WorldMessage.m_LocalMsgQueue.m_pTail,(KNode *)0x0,pNode
                           );
            }
          }
          if ((this->super_KMissleDataStruct).m_nParam1 == 0) {
            iVar14 = (this->super_KMissleDataStruct).m_nAngle + -1;
            (this->super_KMissleDataStruct).m_nAngle = iVar14;
            if (iVar14 < 0) {
              (this->super_KMissleDataStruct).m_nAngle = 0x3f;
            }
          }
          else {
            iVar14 = (this->super_KMissleDataStruct).m_nAngle + 1;
            (this->super_KMissleDataStruct).m_nAngle = iVar14;
            if (0x3f < iVar14) {
              (this->super_KMissleDataStruct).m_nAngle = 0;
            }
          }
        }
        else {
          if ((int)eVar2 < 5) {
            if (eVar2 != MISSLE_MMK_Line) {
              if (eVar2 == MISSLE_MMK_Circle) {
                    /* Unresolved local var: int nPreAngle@[???]
                       Unresolved local var: int dx@[???]
                       Unresolved local var: int dy@[???] */
                iVar12 = (this->super_KMissleDataStruct).m_nAngle;
                local_68 = iVar12 + -1;
                if (local_68 < 0) {
                  local_68 = 0x3f;
                }
                (this->super_KMissleDataStruct).m_nDir = iVar12 + 0x10;
                if (0x3f < iVar12 + 0x10) {
                  (this->super_KMissleDataStruct).m_nDir = iVar12 + -0x30;
                }
                IVar10 = g_InternalDirSinCos(::::g_nCos,iVar12,0x40);
                IVar11 = g_InternalDirSinCos(::::g_nCos,local_68,0x40);
                iVar13 = (IVar10 - IVar11) * (nMoveSpeed + 0x32);
                IVar10 = g_InternalDirSinCos(::::g_nSin,(this->super_KMissleDataStruct).m_nAngle,
                                             0x40);
                IVar11 = g_InternalDirSinCos(::::g_nSin,local_68,0x40);
                iVar12 = (IVar10 - IVar11) * (nMoveSpeed + 0x32);
                if ((this->super_KMissleDataStruct).m_nParam1 == 0) {
                  iVar14 = (this->super_KMissleDataStruct).m_nAngle + -1;
                  (this->super_KMissleDataStruct).m_nAngle = iVar14;
                  if (iVar14 < 0) {
                    (this->super_KMissleDataStruct).m_nAngle = 0x3f;
                  }
                }
                else {
                  iVar14 = (this->super_KMissleDataStruct).m_nAngle + 1;
                  (this->super_KMissleDataStruct).m_nAngle = iVar14;
                  if (0x3f < iVar14) {
                    (this->super_KMissleDataStruct).m_nAngle = 0;
                  }
                }
              }
              else {
LAB_0808ce3b:
                iVar13 = 0;
                iVar12 = 0;
              }
              goto LAB_0808cce0;
            }
          }
          else if (eVar2 != MISSLE_MMK_Parabola) {
            if (eVar2 == MISSLE_MMK_RollBack) {
              if (((this->super_KMissleDataStruct).m_nTempParam1 == 0) &&
                 ((this->super_KMissleDataStruct).m_nTempParam2 <=
                  (this->super_KMissleDataStruct).m_nCurrentLife)) {
                iVar13 = (this->super_KMissleDataStruct).m_nDir;
                piVar1 = &(this->super_KMissleDataStruct).m_nXFactor;
                *piVar1 = -*piVar1;
                piVar1 = &(this->super_KMissleDataStruct).m_nYFactor;
                *piVar1 = -*piVar1;
                iVar12 = iVar13 + -0x20;
                (this->super_KMissleDataStruct).m_nTempParam1 = 1;
                (this->super_KMissleDataStruct).m_nDir = iVar12;
                if (iVar12 < 0) {
                  (this->super_KMissleDataStruct).m_nDir = iVar13 + 0x20;
                }
              }
            }
            else {
              if (eVar2 != MISSLE_MMK_Follow) goto LAB_0808ce3b;
              iVar12 = (this->super_KMissleDataStruct).m_nParam1;
              (this->super_KMissleDataStruct).m_nParam1 = iVar12 + 1;
              if (7 < iVar12) {
                iVar12 = (this->super_KMissleDataStruct).m_nFollowNpcIdx;
                (this->super_KMissleDataStruct).m_nParam1 = 0;
                if ((0 < iVar12) &&
                   ((this->super_KMissleDataStruct).m_dwFollowNpcID == ::::Npc[iVar12].m_dwID)) {
                    /* Unresolved local var: int nSrcMpsX@[???]
                       Unresolved local var: int nSrcMpsY@[???]
                       Unresolved local var: int nDx@[???]
                       Unresolved local var: int nDy@[???]
                       Unresolved local var: int nDistance@[???] */
                  GetMpsPos(this,&local_24,local_20);
                  iVar12 = (this->super_KMissleDataStruct).m_nFollowNpcIdx;
                  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar12].m_SubWorldIndex,
                                     ::::Npc[iVar12].m_RegionIndex,::::Npc[iVar12].m_MapX,
                                     ::::Npc[iVar12].m_MapY,::::Npc[iVar12].m_OffX,
                                     ::::Npc[iVar12].m_OffY,
                                     &(this->super_KMissleDataStruct).m_nDesMapX,
                                     &(this->super_KMissleDataStruct).m_nDesMapY);
                  iVar13 = (this->super_KMissleDataStruct).m_nDesMapY - local_20[0];
                  iVar12 = (this->super_KMissleDataStruct).m_nDesMapX - local_24;
                  __x = (double)(iVar13 * iVar13 + iVar12 * iVar12);
                  dVar17 = SQRT(__x);
                  if (NAN(dVar17)) {
                    dVar16 = sqrt(__x);
                  }
                  else {
                    dVar16 = dVar17;
                  }
                  iVar14 = (int)ROUND(dVar16);
                  if (iVar14 != 0) {
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
                    local_3c = -1;
                    (this->super_KMissleDataStruct).m_nXFactor = (iVar12 * 0x400) / iVar14;
                    (this->super_KMissleDataStruct).m_nYFactor = (iVar13 * 0x400) / iVar14;
                    iVar15 = -1;
                    (this->super_KMissleDataStruct).m_nParam2 = iVar14 / nMoveSpeed + 1;
                    if (iVar13 != 0 || iVar12 != 0) {
                      if (NAN(dVar17)) {
                        dVar17 = sqrt(__x);
                      }
                      iVar15 = -1;
                      local_3c = -1;
                      if ((int)ROUND(dVar17) != 0) {
                    /* Unresolved local var: int i@[???] */
                        local_38 = -1;
                        iVar13 = (iVar13 * 0x400) / (int)ROUND(dVar17);
                        local_40 = 0;
                        for (local_3c = 0; iVar13 <= ::::g_nSin[local_3c]; local_3c = local_3c + 1)
                        {
                          if (local_3c + 1 == 0x20) goto LAB_0808d3ef;
                          local_38 = local_3c;
                          local_40 = local_40 + 4;
                        }
                        local_40 = local_38 * 4;
                        local_3c = local_38;
LAB_0808d3ef:
                        local_44 = (int *)(local_40 + (int)::::g_nSin);
                        if (*local_44 != iVar13) {
                          local_3c = local_3c +
                                     (uint)(iVar13 - *(int *)((int)::::g_nSin + local_40 + 4) <
                                           *local_44 - iVar13);
                        }
                        if ((iVar12 < 0) || (local_3c == 0)) {
                          iVar15 = (local_3c << 6) >> 6;
                        }
                        else {
                          local_3c = 0x40 - local_3c;
                          iVar15 = local_3c * 0x40 >> 6;
                        }
                      }
                    }
                    (this->super_KMissleDataStruct).m_nDir = iVar15;
                    (this->super_KMissleDataStruct).m_nDirIndex = local_3c;
                  }
                }
              }
              iVar12 = (this->super_KMissleDataStruct).m_nParam2;
              if ((iVar12 != 0) &&
                 (iVar12 = iVar12 + -1, (this->super_KMissleDataStruct).m_nParam2 = iVar12,
                 iVar12 == 0)) {
                    /* Unresolved local var: int nSrcMpsX@[???]
                       Unresolved local var: int nSrcMpsY@[???] */
                GetMpsPos(this,local_20,&local_24);
                iVar13 = ((this->super_KMissleDataStruct).m_nDesMapX - local_20[0]) * 0x400;
                iVar12 = ((this->super_KMissleDataStruct).m_nDesMapY - local_24) * 0x400;
                goto LAB_0808cce0;
              }
            }
          }
          iVar13 = nMoveSpeed * (this->super_KMissleDataStruct).m_nXFactor;
          iVar12 = nMoveSpeed * (this->super_KMissleDataStruct).m_nYFactor;
        }
LAB_0808cce0:
        BVar9 = CheckBeyondRegion(this,iVar13,iVar12);
        if (BVar9 != 0) goto LAB_0808ccf8;
      }
    }
LAB_0808cc72:
    BVar9 = 2;
  }
  return BVar9;
}

// ============================================================================
// KMissle::PrePareFly
// Address : 0x0808d470  |  Size: 1134 bytes
// Symbol  : _ZN7KMissle10PrePareFlyEv
// ============================================================================
/* DWARF original prototype: BOOL PrePareFly(KMissle * this) */

BOOL __thiscall KMissle::PrePareFly(KMissle *this)

{
  KNode *pKVar1;
  KNode *pKVar2;
  KList *pKVar3;
  KSubWorld *pKVar4;
  KSubWorld *pKVar5;
  KNode *pKVar6;
  int iVar7;
  int Ry;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  KNode *local_1c;
  uint local_18;
  int local_14;
  
  if ((this->super_KMissleDataStruct).m_eMoveKind == MISSLE_MMK_RollBack) {
    iVar7 = (this->super_KMissleDataStruct).m_nStartLifeTime;
    (this->super_KMissleDataStruct).m_nTempParam2 =
         ((this->super_KMissleDataStruct).m_nLifeTime - iVar7) / 2 + iVar7;
  }
  if (((this->super_KMissleDataStruct).m_eMoveKind == MISSLE_MMK_Circle) &&
     ((this->super_KMissleDataStruct).m_nParam2 == 0)) {
                    /* Unresolved local var: int nMpsx@[???]
                       Unresolved local var: int nMpsy@[???]
                       Unresolved local var: int nNewRegion@[???]
                       Unresolved local var: int nNewMapX@[???]
                       Unresolved local var: int nNewMapY@[???]
                       Unresolved local var: int nNewOffX@[???]
                       Unresolved local var: int nNewOffY@[???]
                       Unresolved local var: int nOldRegion@[???] */
    iVar7 = (this->super_KMissleDataStruct).m_nLauncher;
    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar7].m_SubWorldIndex,::::Npc[iVar7].m_RegionIndex,
                       ::::Npc[iVar7].m_MapX,::::Npc[iVar7].m_MapY,::::Npc[iVar7].m_OffX,
                       ::::Npc[iVar7].m_OffY,&local_14,(int *)&local_18);
    local_18 = (local_18 - 0x32) - (this->super_KMissleDataStruct).m_nSpeed;
    local_1c = (KNode *)0x0;
    local_18 = ~((int)local_18 >> 0x1f) & local_18;
    pKVar1 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
    KSubWorld::Mps2Map(::::SubWorld + (this->super_KMissleDataStruct).m_nSubWorldId,local_14,
                       local_18,(int *)&local_1c,&local_20,&local_24,&local_2c,&local_28);
    pKVar2 = local_1c;
    if (0 < (int)local_1c) {
      (this->super_KMissleDataStruct).m_nRegionId = (int)local_1c;
      (this->super_KMissleDataStruct).m_nCurrentMapX = local_20;
      (this->super_KMissleDataStruct).m_nCurrentMapY = local_24;
      (this->super_KMissleDataStruct).m_nXOffset = local_2c;
      (this->super_KMissleDataStruct).m_nYOffset = local_28;
      pKVar5 = ::::SubWorld;
      if (local_1c != pKVar1) {
        pKVar3 = (KList *)(this->super_KMissleDataStruct).m_nMissleId;
        iVar7 = (this->super_KMissleDataStruct).m_nSubWorldId;
                    /* Unresolved local var: KWorldMsgNode * pNode@[???] */
        pKVar4 = ::::SubWorld + iVar7;
        pKVar6 = operator_new(0x20);
        pKVar6[1].m_pNext = pKVar1;
        pKVar6->m_pNext = (KNode *)0x0;
        pKVar6->m_pPrev = (KNode *)0x0;
        pKVar6->m_pList = (KList *)0x0;
        pKVar6[1].m_pPrev = pKVar2;
        pKVar6->_vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
        pKVar6[1]._vptr_KNode = (_func_int_varargs **)0xfa2;
        pKVar6[1].m_pList = pKVar3;
        KList::Insert(&(pKVar4->m_WorldMessage).m_LocalMsgQueue,
                      pKVar5[iVar7].m_WorldMessage.m_LocalMsgQueue.m_pTail,(KNode *)0x0,pKVar6);
      }
    }
  }
  if ((this->super_KMissleDataStruct).m_nInteruptTypeWhenMove != 0) {
                    /* Unresolved local var: int nPX@[???]
                       Unresolved local var: int nPY@[???] */
    iVar7 = (this->super_KMissleDataStruct).m_nLauncher;
    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar7].m_SubWorldIndex,::::Npc[iVar7].m_RegionIndex,
                       ::::Npc[iVar7].m_MapX,::::Npc[iVar7].m_MapY,::::Npc[iVar7].m_OffX,
                       ::::Npc[iVar7].m_OffY,&local_28,&local_2c);
    if ((this->super_KMissleDataStruct).m_nLauncherSrcPX != local_28) {
      return 0;
    }
    if ((this->super_KMissleDataStruct).m_nLauncherSrcPY != local_2c) {
      return 0;
    }
  }
  if ((this->super_KMissleDataStruct).m_byHeelAtParent != '\0') {
                    /* Unresolved local var: int nNewPX@[???]
                       Unresolved local var: int nNewPY@[???]
                       Unresolved local var: int nOldRegion@[???] */
    iVar7 = (this->super_KMissleDataStruct).m_nParentMissleIndex;
    if (iVar7 == 0) {
                    /* Unresolved local var: int nParentPX@[???]
                       Unresolved local var: int nParentPY@[???]
                       Unresolved local var: int nSrcPX@[???]
                       Unresolved local var: int nSrcPY@[???] */
      iVar7 = (this->super_KMissleDataStruct).m_nLauncher;
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar7].m_SubWorldIndex,::::Npc[iVar7].m_RegionIndex,
                         ::::Npc[iVar7].m_MapX,::::Npc[iVar7].m_MapY,::::Npc[iVar7].m_OffX,
                         ::::Npc[iVar7].m_OffY,&local_20,&local_24);
      GetMpsPos(this,&local_28,&local_2c);
      iVar7 = (local_20 + local_28) - (this->super_KMissleDataStruct).m_nRefPX;
      Ry = (local_24 + local_2c) - (this->super_KMissleDataStruct).m_nRefPY;
    }
    else {
      if (::::Missle[iVar7].super_KMissleDataStruct.m_dwLauncherId !=
          (this->super_KMissleDataStruct).m_dwLauncherId) {
                    /* Unresolved local var: KWorldMsgNode * pNode@[???] */
        return 0;
      }
                    /* Unresolved local var: int nParentPX@[???]
                       Unresolved local var: int nParentPY@[???]
                       Unresolved local var: int nSrcPX@[???]
                       Unresolved local var: int nSrcPY@[???] */
      GetMpsPos(::::Missle + iVar7,&local_2c,&local_28);
      GetMpsPos(this,&local_24,&local_20);
      iVar7 = (local_2c + local_24) - (this->super_KMissleDataStruct).m_nRefPX;
      Ry = (local_28 + local_20) - (this->super_KMissleDataStruct).m_nRefPY;
    }
    pKVar1 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
    KSubWorld::Mps2Map(::::SubWorld + (this->super_KMissleDataStruct).m_nSubWorldId,iVar7,Ry,
                       &(this->super_KMissleDataStruct).m_nRegionId,
                       &(this->super_KMissleDataStruct).m_nCurrentMapX,
                       &(this->super_KMissleDataStruct).m_nCurrentMapY,
                       &(this->super_KMissleDataStruct).m_nXOffset,
                       &(this->super_KMissleDataStruct).m_nYOffset);
    pKVar5 = ::::SubWorld;
    pKVar2 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
    if (pKVar2 != pKVar1) {
      pKVar3 = (KList *)(this->super_KMissleDataStruct).m_nMissleId;
      iVar7 = (this->super_KMissleDataStruct).m_nSubWorldId;
      pKVar4 = ::::SubWorld + iVar7;
      pKVar6 = operator_new(0x20);
      pKVar6[1].m_pNext = pKVar1;
      pKVar6[1].m_pPrev = pKVar2;
      pKVar6->m_pNext = (KNode *)0x0;
      pKVar6->m_pPrev = (KNode *)0x0;
      pKVar6->m_pList = (KList *)0x0;
      pKVar6->_vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
      pKVar6[1]._vptr_KNode = (_func_int_varargs **)0xfa2;
      pKVar6[1].m_pList = pKVar3;
      KList::Insert(&(pKVar4->m_WorldMessage).m_LocalMsgQueue,
                    pKVar5[iVar7].m_WorldMessage.m_LocalMsgQueue.m_pTail,(KNode *)0x0,pKVar6);
      return 1;
    }
  }
  return 1;
}

// ============================================================================
// KMissle::OnFly
// Address : 0x0808d8e0  |  Size: 1349 bytes
// Symbol  : _ZN7KMissle5OnFlyEv
// ============================================================================
/* DWARF original prototype: void OnFly(KMissle * this) */

void __thiscall KMissle::OnFly(KMissle *this)

{
  int *piVar1;
  eMissleMoveKind eVar2;
  KNode *pKVar3;
  KList *pKVar4;
  bool bVar5;
  KSubWorld *pKVar6;
  KNode *pKVar7;
  int iVar8;
  BOOL BVar9;
  uint bCheckColide;
  int iVar10;
  int iVar11;
  int local_64;
  KNode *local_60;
  KNode *local_54;
  int local_4c;
  int local_48;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nOldRegion@[???]
                       Unresolved local var: int nOldMapX@[???]
                       Unresolved local var: int nOldMapY@[???]
                       Unresolved local var: BOOL bCheckColide@[???]
                       Unresolved local var: BOOL bNeverColide@[???]
                       Unresolved local var: int nStepResult@[???] */
  iVar10 = (this->super_KMissleDataStruct).m_nInteruptTypeWhenMove;
  if ((iVar10 != 0) && (iVar10 == 2)) {
                    /* Unresolved local var: int nPX@[???]
                       Unresolved local var: int nPY@[???] */
    iVar10 = (this->super_KMissleDataStruct).m_nLauncher;
    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[iVar10].m_SubWorldIndex,::::Npc[iVar10].m_RegionIndex,
                       ::::Npc[iVar10].m_MapX,::::Npc[iVar10].m_MapY,::::Npc[iVar10].m_OffX,
                       ::::Npc[iVar10].m_OffY,&local_14,&local_18);
    if (((this->super_KMissleDataStruct).m_nLauncherSrcPX != local_14) ||
       ((this->super_KMissleDataStruct).m_nLauncherSrcPY != local_18)) goto LAB_0808dc22;
  }
  if ((this->super_KMissleDataStruct).m_nZAcceleration != 0) {
    iVar10 = (this->super_KMissleDataStruct).m_nHeight +
             (this->super_KMissleDataStruct).m_nHeightSpeed;
    (this->super_KMissleDataStruct).m_nHeight = iVar10;
    if (iVar10 < 0) {
      iVar10 = 0;
      (this->super_KMissleDataStruct).m_nHeight = 0;
    }
    piVar1 = &(this->super_KMissleDataStruct).m_nHeightSpeed;
    *piVar1 = *piVar1 - (this->super_KMissleDataStruct).m_nZAcceleration;
    (this->super_KMissleDataStruct).m_nCurrentMapZ = iVar10 >> 10;
  }
  local_60 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
  local_64 = (this->super_KMissleDataStruct).m_nCurrentMapY;
  iVar10 = (this->super_KMissleDataStruct).m_nCurrentMapX;
  if ((this->super_KMissleDataStruct).m_ulDamageInterval == 0) {
LAB_0808d946:
    eVar2 = (this->super_KMissleDataStruct).m_eMoveKind;
    bCheckColide = 1;
    bVar5 = false;
  }
  else {
    bCheckColide = 0;
    bVar5 = true;
    if ((this->super_KMissleDataStruct).m_ulNextCalDamageTime < (uint)::::g_SubWorldSet.m_nLoopRate)
    goto LAB_0808d946;
    eVar2 = (this->super_KMissleDataStruct).m_eMoveKind;
  }
  if (eVar2 == MISSLE_MMK_Line) {
                    /* Unresolved local var: int nStepCount@[???] */
    iVar11 = (this->super_KMissleDataStruct).m_nSpeed;
                    /* Unresolved local var: int t@[???] */
    local_48 = 0;
    iVar8 = iVar11 / ::::MAX_MOVE_PERSTEP;
    if (0 < iVar8) {
      while( true ) {
        if ((this->super_KMissleDataStruct).m_nLastDamageMapX == iVar10) {
          bCheckColide = bCheckColide &
                         ((this->super_KMissleDataStruct).m_nLastDamageMapY ==
                         (this->super_KMissleDataStruct).m_nCurrentMapY) - 1;
        }
        BVar9 = StepFly(this,::::MAX_MOVE_PERSTEP,bCheckColide);
        pKVar6 = ::::SubWorld;
        if (BVar9 != 0) {
          pKVar3 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
          if (pKVar3 != local_60) {
            pKVar4 = (KList *)(this->super_KMissleDataStruct).m_nMissleId;
            iVar11 = (this->super_KMissleDataStruct).m_nSubWorldId;
                    /* Unresolved local var: KWorldMsgNode * pNode@[???] */
            pKVar7 = operator_new(0x20);
            pKVar7[1].m_pNext = local_60;
            pKVar7->m_pNext = (KNode *)0x0;
            pKVar7->m_pPrev = (KNode *)0x0;
            pKVar7->m_pList = (KList *)0x0;
            pKVar7[1].m_pPrev = pKVar3;
            pKVar7->_vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
            pKVar7[1]._vptr_KNode = (_func_int_varargs **)0xfa2;
            pKVar7[1].m_pList = pKVar4;
            KList::Insert(&pKVar6[iVar11].m_WorldMessage.m_LocalMsgQueue,
                          pKVar6[iVar11].m_WorldMessage.m_LocalMsgQueue.m_pTail,(KNode *)0x0,pKVar7)
            ;
          }
          if (BVar9 == 1) {
            DoCollision(this);
            if ((this->super_KMissleDataStruct).m_eMissleStatus != MS_DoFly) {
              return;
            }
          }
          else if (BVar9 == 2) goto LAB_0808dc22;
        }
        bCheckColide = 0;
        if ((!bVar5) && (bCheckColide = 1, iVar10 == (this->super_KMissleDataStruct).m_nCurrentMapX)
           ) {
          bCheckColide = (uint)((this->super_KMissleDataStruct).m_nCurrentMapY != local_64);
        }
        if (local_48 + 1 == iVar8) break;
        local_48 = local_48 + 1;
        local_64 = (this->super_KMissleDataStruct).m_nCurrentMapY;
        iVar10 = (this->super_KMissleDataStruct).m_nCurrentMapX;
      }
      local_60 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
      iVar11 = (this->super_KMissleDataStruct).m_nSpeed;
    }
    BVar9 = StepFly(this,iVar11 % ::::MAX_MOVE_PERSTEP,bCheckColide);
    pKVar6 = ::::SubWorld;
    pKVar3 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
    if (pKVar3 != local_60) {
      pKVar4 = (KList *)(this->super_KMissleDataStruct).m_nMissleId;
      iVar10 = (this->super_KMissleDataStruct).m_nSubWorldId;
                    /* Unresolved local var: KWorldMsgNode * pNode@[???] */
      pKVar7 = operator_new(0x20);
      pKVar7[1].m_pNext = local_60;
      pKVar7->m_pNext = (KNode *)0x0;
      pKVar7->m_pPrev = (KNode *)0x0;
      pKVar7->m_pList = (KList *)0x0;
      pKVar7[1].m_pPrev = pKVar3;
      pKVar7->_vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
      pKVar7[1]._vptr_KNode = (_func_int_varargs **)0xfa2;
      pKVar7[1].m_pList = pKVar4;
      KList::Insert(&pKVar6[iVar10].m_WorldMessage.m_LocalMsgQueue,
                    pKVar6[iVar10].m_WorldMessage.m_LocalMsgQueue.m_pTail,(KNode *)0x0,pKVar7);
    }
    if (BVar9 != 1) {
      if (BVar9 != 2) {
        return;
      }
      goto LAB_0808dc22;
    }
    DoCollision(this);
  }
  else {
    if ((eVar2 != MISSLE_MMK_Stand) && (iVar10 == (this->super_KMissleDataStruct).m_nLastDamageMapX)
       ) {
      bCheckColide = bCheckColide &
                     (local_64 == (this->super_KMissleDataStruct).m_nLastDamageMapY) - 1;
    }
    local_4c = StepFly(this,(this->super_KMissleDataStruct).m_nSpeed,bCheckColide);
    pKVar6 = ::::SubWorld;
    local_54 = local_60;
    if (local_4c == 1) {
      pKVar3 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
      if (pKVar3 != local_60) {
        pKVar4 = (KList *)(this->super_KMissleDataStruct).m_nMissleId;
        iVar10 = (this->super_KMissleDataStruct).m_nSubWorldId;
                    /* Unresolved local var: KWorldMsgNode * pNode@[???] */
        pKVar7 = operator_new(0x20);
        pKVar7[1].m_pNext = local_60;
        pKVar7->m_pNext = (KNode *)0x0;
        pKVar7->m_pPrev = (KNode *)0x0;
        pKVar7->m_pList = (KList *)0x0;
        pKVar7[1].m_pPrev = pKVar3;
        pKVar7->_vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
        pKVar7[1]._vptr_KNode = (_func_int_varargs **)0xfa2;
        pKVar7[1].m_pList = pKVar4;
        KList::Insert(&pKVar6[iVar10].m_WorldMessage.m_LocalMsgQueue,
                      pKVar6[iVar10].m_WorldMessage.m_LocalMsgQueue.m_pTail,(KNode *)0x0,pKVar7);
      }
      DoCollision(this);
      if ((this->super_KMissleDataStruct).m_eMissleStatus != MS_DoFly) {
        return;
      }
      local_54 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
      local_4c = StepFly(this,(this->super_KMissleDataStruct).m_nSpeed,0);
    }
    pKVar6 = ::::SubWorld;
    pKVar3 = (KNode *)(this->super_KMissleDataStruct).m_nRegionId;
    if (pKVar3 != local_54) {
      pKVar4 = (KList *)(this->super_KMissleDataStruct).m_nMissleId;
      iVar10 = (this->super_KMissleDataStruct).m_nSubWorldId;
                    /* Unresolved local var: KWorldMsgNode * pNode@[???] */
      pKVar7 = operator_new(0x20);
      pKVar7[1].m_pNext = local_54;
      pKVar7->m_pNext = (KNode *)0x0;
      pKVar7->m_pPrev = (KNode *)0x0;
      pKVar7->m_pList = (KList *)0x0;
      pKVar7[1].m_pPrev = pKVar3;
      pKVar7->_vptr_KNode = (_func_int_varargs **)&PTR__KWorldMsgNode_0824e848;
      pKVar7[1]._vptr_KNode = (_func_int_varargs **)0xfa2;
      pKVar7[1].m_pList = pKVar4;
      KList::Insert(&pKVar6[iVar10].m_WorldMessage.m_LocalMsgQueue,
                    pKVar6[iVar10].m_WorldMessage.m_LocalMsgQueue.m_pTail,(KNode *)0x0,pKVar7);
    }
    if (local_4c == 2) {
LAB_0808dc22:
      DoVanish(this,1);
      return;
    }
  }
  return;
}

// ============================================================================
// KMissle::Activate
// Address : 0x0808de30  |  Size: 643 bytes
// Symbol  : _ZN7KMissle8ActivateEv
// ============================================================================
/* DWARF original prototype: int Activate(KMissle * this) */

int __thiscall KMissle::Activate(KMissle *this)

{
  int *piVar1;
  ulong uVar2;
  ulong uVar3;
  int iVar4;
  eMissleStatus eVar5;
  BOOL BVar6;
  KSkill *pKVar7;
  KNpc *this_00;
  
                    /* Unresolved local var: KNpc * pLauncher@[???]
                       Unresolved local var: eMissleStatus eLastStatus@[???] */
  if ((this->super_KMissleDataStruct).m_nMissleId < 1) {
    return 0;
  }
  if ((this->super_KMissleDataStruct).m_nRegionId < 0) {
    return 0;
  }
  iVar4 = (this->super_KMissleDataStruct).m_nLauncher;
  if (iVar4 < 1) {
    return 0;
  }
  this_00 = ::::Npc + iVar4;
  if (((((this->super_KMissleDataStruct).m_dwLauncherId != this_00->m_dwID) ||
       (this_00->m_SubWorldIndex != (this->super_KMissleDataStruct).m_nSubWorldId)) ||
      (this_00->m_RegionIndex < 0)) ||
     ((this_00->m_Kind == 1 &&
      ((this_00->m_CurrentCamp != (uint)(this->super_KMissleDataStruct).m_btOwerCamp ||
       (iVar4 = KNpc::GetPlayerIdx(this_00),
       ::::Player[iVar4].m_cPK.m_nNormalPKFlag !=
       (uint)(this->super_KMissleDataStruct).m_btOwerPKFlag)))))) {
    DoVanish(this,0);
    return 0;
  }
  iVar4 = (this->super_KMissleDataStruct).m_nFollowNpcIdx;
  if ((0 < iVar4) &&
     (((this->super_KMissleDataStruct).m_dwFollowNpcID != ::::Npc[iVar4].m_dwID ||
      (::::Npc[iVar4].m_SubWorldIndex != (this->super_KMissleDataStruct).m_nSubWorldId)))) {
    (this->super_KMissleDataStruct).m_nFollowNpcIdx = 0;
  }
  iVar4 = (this->super_KMissleDataStruct).m_nCurrentLife;
  eVar5 = (this->super_KMissleDataStruct).m_eMissleStatus;
  if ((((this->super_KMissleDataStruct).m_nLifeTime <= iVar4) && (eVar5 != MS_DoVanish)) &&
     (eVar5 != MS_DoCollision)) {
    if (((this->super_KMissleDataStruct).m_byAutoExplode != '\0') &&
       (ProcessCollision(this), (this->super_KMissleDataStruct).m_byCollideEvent != '\0')) {
                    /* Unresolved local var: KSkill * pOrdinSkill@[???] */
      uVar2 = (this->super_KMissleDataStruct).m_nSkillId;
      uVar3 = (this->super_KMissleDataStruct).m_nLevel;
                    /* Unresolved local var: KSkill * pSkill@[???] */
      if (((uVar2 - 1 < 1999) && ((0 < (int)uVar3 && ((int)uVar3 < 0x40)))) &&
         ((pKVar7 = *(KSkill **)
                     (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                     (uVar2 * 0x40 + uVar3) * 4 + 0xc), pKVar7 != (KSkill *)0x0 ||
          (pKVar7 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar2,uVar3),
          pKVar7 != (KSkill *)0x0)))) {
        KSkill::Collidsion(pKVar7,this);
      }
    }
    DoVanish(this,1);
    piVar1 = &(this->super_KMissleDataStruct).m_nCurrentLife;
    *piVar1 = *piVar1 + 1;
    return 1;
  }
  if (iVar4 == (this->super_KMissleDataStruct).m_nStartLifeTime) {
    if (eVar5 == MS_DoVanish) goto LAB_0808df62;
    BVar6 = PrePareFly(this);
    if (BVar6 == 0) {
      DoVanish(this,1);
      eVar5 = (this->super_KMissleDataStruct).m_eMissleStatus;
    }
    else {
      DoFly(this);
      eVar5 = (this->super_KMissleDataStruct).m_eMissleStatus;
    }
  }
  if (((eVar5 == MS_DoFly) && (OnFly(this), (this->super_KMissleDataStruct).m_byFlyEvent != '\0'))
     && (((this->super_KMissleDataStruct).m_nCurrentLife -
         (this->super_KMissleDataStruct).m_nStartLifeTime) %
         (this->super_KMissleDataStruct).m_nFlyEventTime == 0)) {
                    /* Unresolved local var: KSkill * pOrdinSkill@[???] */
    uVar2 = (this->super_KMissleDataStruct).m_nLevel;
    if ((int)uVar2 < 1) {
      return 0;
    }
    uVar3 = (this->super_KMissleDataStruct).m_nSkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
    if (((uVar3 - 1 < 1999) && ((int)uVar2 < 0x40)) &&
       ((pKVar7 = *(KSkill **)
                   (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                   (uVar3 * 0x40 + uVar2) * 4 + 0xc), pKVar7 != (KSkill *)0x0 ||
        (pKVar7 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar3,uVar2),
        pKVar7 != (KSkill *)0x0)))) {
      KSkill::FlyEvent(pKVar7,this);
    }
  }
LAB_0808df62:
  piVar1 = &(this->super_KMissleDataStruct).m_nCurrentLife;
  *piVar1 = *piVar1 + 1;
  return 1;
}
