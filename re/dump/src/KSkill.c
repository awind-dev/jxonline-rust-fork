/*
 * KSkill
 * Sinh dan, CanCastSkill, Cast*, OnMissleEvent (50 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_962f0a59f50c3c4ddc9eb03eef0bcf4b6bc4ccc2a52188dda28f33ac4a4edb60)
 * Functions: 50/50 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x08100980  (  14 bytes)  KSkill::GetChildSkillNum  [ok]
// 0x08100990  ( 186 bytes)  KSkill::DelStateAttribute  [ok]
// 0x08100a50  (  92 bytes)  KSkill::AddStateAttribute  [ok]
// 0x08100ab0  ( 273 bytes)  KSkill::CastPassivitySkill  [ok]
// 0x08100bd0  ( 222 bytes)  KSkill::GetMissleGenerateTime  [ok]
// 0x08100cb0  ( 849 bytes)  KSkill::CastCreateNpc  [ok]
// 0x08101010  (1358 bytes)  KSkill::CanCastSkill  [ok]
// 0x081023e0  (1667 bytes)  KSkill::AddMagicAttribute  [ok]
// 0x08102a70  ( 245 bytes)  KSkill::ParseString2MagicAttrib  [ok]
// 0x08102b70  ( 849 bytes)  KSkill::LoadSkillLevelData  [ok]
// 0x081030b0  (1049 bytes)  KSkill::CreateMissle  [ok]
// 0x081034d0  ( 963 bytes)  KSkill::CreateMissleMagicAttribsLink  [ok]
// 0x081038a0  (  60 bytes)  KSkill::CreateMissleMagicAttribsData  [ok]
// 0x081038e0  ( 142 bytes)  KSkill::GetSkillIdFromName  [ok]
// 0x081039e0  (7667 bytes)  KSkill::CastMissles  [ok]
// 0x081057e0  ( 760 bytes)  KSkill::OnMissleEvent  [ok]
// 0x08105ae0  (  34 bytes)  KSkill::Collidsion  [ok]
// 0x08105b10  (  34 bytes)  KSkill::FlyEvent  [ok]
// 0x08105b40  (  34 bytes)  KSkill::Vanish  [ok]
// 0x08105b70  ( 576 bytes)  KSkill::Cast  [ok]
// 0x08105db0  ( 335 bytes)  KSkill::CastChildSkill  [ok]
// 0x08105f00  (1411 bytes)  KSkill::CastSpread  [ok]
// 0x08106490  ( 956 bytes)  KSkill::CastCircle  [ok]
// 0x08106850  ( 992 bytes)  KSkill::CastWall  [ok]
// 0x08106c30  ( 959 bytes)  KSkill::CastExtractiveLineMissle  [ok]
// 0x08106ff0  ( 839 bytes)  KSkill::CastLine  [ok]
// 0x08107340  (1088 bytes)  KSkill::CastZone  [ok]
// 0x08107780  ( 190 bytes)  KSkill::OnStartEvent  [ok]
// 0x08107840  ( 459 bytes)  KSkill::CastInstantMissle  [ok]
// 0x08107a10  ( 818 bytes)  KSkill::CastInitiativeSkill  [ok]
// 0x08107db0  (  11 bytes)  KSkill::IsTargetOnly  [ok]
// 0x08107dc0  (  11 bytes)  KSkill::IsTargetEnemy  [ok]
// 0x08107dd0  (  14 bytes)  KSkill::IsTargetAlly  [ok]
// 0x08107de0  (  11 bytes)  KSkill::IsTargetOther  [ok]
// 0x08107df0  (  14 bytes)  KSkill::IsTargetObj  [ok]
// 0x08107e00  (  14 bytes)  KSkill::IsTargetSelf  [ok]
// 0x08107e10  (  14 bytes)  KSkill::IsTargetNoNpc  [ok]
// 0x08107e20  (  14 bytes)  KSkill::PeaceCanUse  [ok]
// 0x08107e30  (  14 bytes)  KSkill::GetSkillLevelUpScriptId  [ok]
// 0x08107e40  (  11 bytes)  KSkill::GetSkillName  [ok]
// 0x08107e50  (  11 bytes)  KSkill::GetSkillStyle  [ok]
// 0x08107e60  (  11 bytes)  KSkill::GetAttackRadius  [ok]
// 0x08107e70  (  14 bytes)  KSkill::GetSkillCost  [ok]
// 0x08107e80  (  14 bytes)  KSkill::GetSkillCostType  [ok]
// 0x08107e90  (  29 bytes)  KSkill::GetDelayPerCast  [ok]
// 0x08107eb0  (  11 bytes)  KSkill::IsExpSkill  [ok]
// 0x08107ec0  (  11 bytes)  KSkill::GetSkillId  [ok]
// 0x08107ed0  (  11 bytes)  KSkill::IsAura  [ok]
// 0x08107ee0  (  11 bytes)  KSkill::IsWeaponSkill  [ok]
// 0x08107ef0  (  12 bytes)  KSkill::GetCanCastLevel  [ok]

// ============================================================================
// KSkill::GetChildSkillNum
// Address : 0x08100980  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill16GetChildSkillNumEi
// ============================================================================
/* DWARF original prototype: int GetChildSkillNum(KSkill * this, int nLevel) */

int __thiscall KSkill::GetChildSkillNum(KSkill *this,int nLevel)

{
  return (this->super_SSkillTableData).m_nChildSkillNum;
}

// ============================================================================
// KSkill::DelStateAttribute
// Address : 0x08100990  |  Size: 186 bytes
// Symbol  : _ZN6KSkill17DelStateAttributeEPK12KMagicAttrib
// ============================================================================
/* DWARF original prototype: BOOL DelStateAttribute(KSkill * this, KMagicAttrib * pAttr) */

BOOL __thiscall KSkill::DelStateAttribute(KSkill *this,KMagicAttrib *pAttr)

{
  int iVar1;
  int *piVar2;
  KSkill *pKVar3;
  undefined4 *puVar4;
  int iVar5;
  
                    /* Unresolved local var: int i@[???] */
  iVar1 = this->m_nStateAttribsNum;
  if (0 < iVar1) {
    iVar5 = 0;
    piVar2 = this->m_StateAttribs[0].nValue;
    pKVar3 = this;
    do {
      if ((((pKVar3->m_StateAttribs[0].nAttribType == pAttr->nAttribType) &&
           (pKVar3->m_StateAttribs[0].nValue[0] == pAttr->nValue[0])) &&
          (pKVar3->m_StateAttribs[0].nValue[1] == pAttr->nValue[1])) &&
         (pKVar3->m_StateAttribs[0].nValue[2] == pAttr->nValue[2])) {
                    /* Unresolved local var: int nEnd@[???]
                       Unresolved local var: int j@[???] */
        if (iVar5 < iVar1 + -1) {
          puVar4 = piVar2 + 3;
          do {
            iVar5 = iVar5 + 1;
            puVar4[-4] = *puVar4;
            puVar4[-3] = puVar4[1];
            puVar4[-2] = puVar4[2];
            puVar4[-1] = puVar4[3];
            puVar4 = puVar4 + 4;
          } while (iVar5 < iVar1 + -1);
        }
        this->m_nStateAttribsNum = this->m_nStateAttribsNum + -1;
        return 1;
      }
      iVar5 = iVar5 + 1;
      piVar2 = piVar2 + 4;
      pKVar3 = (KSkill *)((pKVar3->super_SSkillTableData).m_szName + 0xc);
    } while (iVar5 != iVar1);
  }
  return 0;
}

// ============================================================================
// KSkill::AddStateAttribute
// Address : 0x08100a50  |  Size: 92 bytes
// Symbol  : _ZN6KSkill17AddStateAttributeEPK12KMagicAttrib
// ============================================================================
/* DWARF original prototype: BOOL AddStateAttribute(KSkill * this, KMagicAttrib * pAttr) */

BOOL __thiscall KSkill::AddStateAttribute(KSkill *this,KMagicAttrib *pAttr)

{
  int iVar1;
  
  iVar1 = this->m_nStateAttribsNum;
  if (iVar1 < 0x14) {
    this->m_StateAttribs[iVar1].nAttribType = pAttr->nAttribType;
    this->m_StateAttribs[iVar1].nValue[0] = pAttr->nValue[0];
    this->m_StateAttribs[iVar1].nValue[1] = pAttr->nValue[1];
    this->m_StateAttribs[iVar1].nValue[2] = pAttr->nValue[2];
    this->m_nStateAttribsNum = iVar1 + 1;
  }
  return (uint)(iVar1 < 0x14);
}

// ============================================================================
// KSkill::CastPassivitySkill
// Address : 0x08100ab0  |  Size: 273 bytes
// Symbol  : _ZNK6KSkill18CastPassivitySkillEiiiii
// ============================================================================
/* DWARF original prototype: BOOL CastPassivitySkill(KSkill * this, int nLauncher, int nParam1, int
   nParam2, int nWaitTime, BOOL bForce) */

BOOL __thiscall
KSkill::CastPassivitySkill
          (KSkill *this,int nLauncher,int nParam1,int nParam2,int nWaitTime,BOOL bForce)

{
  undefined1 *puVar1;
  undefined1 local_res0;
  KMagicAttrib local_150;
  undefined1 local_140 [304];
  
  if (0 < this->m_nStateAttribsNum) {
    puVar1 = local_140;
    do {
                    /* Unresolved local var: KMagicAttrib[20] StateAttribs@[???] */
      *(undefined4 *)(puVar1 + -0x10) = 0;
      *(undefined4 *)(puVar1 + -4) = 0;
      *(undefined4 *)(puVar1 + -8) = 0;
      *(undefined4 *)(puVar1 + -0xc) = 0;
      puVar1 = puVar1 + 0x10;
    } while (puVar1 != &local_res0);
    memcpy(&local_150,this->m_StateAttribs,this->m_nStateAttribsNum << 4);
    KNpc::AppendMagicAttrib
              (::::Npc + nLauncher,(this->super_SSkillTableData).m_dwId,&local_150,
               this->m_nStateAttribsNum);
    KNpc::SetStateSkillEffect
              (::::Npc + nLauncher,nLauncher,(this->super_SSkillTableData).m_dwId,this->m_ulLevel,
               &local_150,this->m_nStateAttribsNum,-1,bForce,0,0,0,0);
  }
  return 1;
}

// ============================================================================
// KSkill::GetMissleGenerateTime
// Address : 0x08100bd0  |  Size: 222 bytes
// Symbol  : _ZNK6KSkill21GetMissleGenerateTimeEi
// ============================================================================
/* DWARF original prototype: uint GetMissleGenerateTime(KSkill * this, int nNo) */

uint __thiscall KSkill::GetMissleGenerateTime(KSkill *this,int nNo)

{
  int iVar1;
  int iVar2;
  UINT UVar3;
  UINT UVar4;
  uint uVar5;
  uint uVar6;
  
  switch((this->super_SSkillTableData).m_eMisslesGenerateStyle) {
  case SKILL_MGS_SAMETIME:
    uVar5 = (this->super_SSkillTableData).m_nWaitTime +
            (this->super_SSkillTableData).m_nMisslesGenerateData;
    break;
  case SKILL_MGS_ORDER:
    uVar5 = nNo * (this->super_SSkillTableData).m_nMisslesGenerateData +
            (this->super_SSkillTableData).m_nWaitTime;
    break;
  case SKILL_MGS_RANDONORDER:
    UVar3 = g_Random(2);
    if (UVar3 == 1) {
      UVar3 = (this->super_SSkillTableData).m_nMisslesGenerateData;
      iVar1 = (this->super_SSkillTableData).m_nWaitTime;
      UVar4 = g_Random(UVar3);
      uVar5 = UVar4 + nNo * UVar3 + iVar1;
    }
    else {
      iVar1 = (this->super_SSkillTableData).m_nMisslesGenerateData;
      iVar2 = (this->super_SSkillTableData).m_nWaitTime;
      UVar3 = g_Random(iVar1 / 2);
      uVar5 = (nNo * iVar1 + iVar2) - UVar3;
    }
    break;
  case SKILL_MGS_RANDONSAME:
    iVar1 = (this->super_SSkillTableData).m_nWaitTime;
    UVar3 = g_Random((this->super_SSkillTableData).m_nMisslesGenerateData);
    uVar5 = UVar3 + iVar1;
    break;
  case SKILL_MGS_CENTEREXTENDLINE:
                    /* Unresolved local var: int nCenter@[???] */
    iVar1 = (this->super_SSkillTableData).m_nChildSkillNum;
    if (1 < iVar1) {
      uVar6 = nNo - (iVar1 >> 1);
      uVar5 = (int)uVar6 >> 0x1f;
      return ((uVar6 ^ uVar5) - uVar5) * (this->super_SSkillTableData).m_nMisslesGenerateData +
             (this->super_SSkillTableData).m_nWaitTime;
    }
  default:
    uVar5 = (this->super_SSkillTableData).m_nWaitTime;
  }
  return uVar5;
}

// ============================================================================
// KSkill::CastCreateNpc
// Address : 0x08100cb0  |  Size: 849 bytes
// Symbol  : _ZNK6KSkill13CastCreateNpcEiii
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int CastCreateNpc(KSkill * this, int nLauncher, int nParam1, int
   nParam2) */

int __thiscall KSkill::CastCreateNpc(KSkill *this,int nLauncher,int nParam1,int nParam2)

{
  size_t *psVar1;
  uchar uVar2;
  int iVar3;
  int nLevel;
  KLinkNode *pKVar4;
  KNpc *pKVar5;
  KPlayer *pKVar6;
  char *lpszSentence;
  int iVar7;
  ulong uVar8;
  DWORD DVar9;
  KNpc *pKVar10;
  size_t nSentenceLength;
  int iVar11;
  KPlayerPartner *pKVar12;
  int local_58;
  int local_54;
  char local_50 [64];
  
                    /* Unresolved local var: KPlayer * pPlayer@[???] */
  if (::::Npc[nLauncher].m_Kind != 1) {
    return 0;
  }
  iVar7 = KNpc::GetPlayerIdx(::::Npc + nLauncher);
  pKVar6 = ::::Player;
  local_54 = 0;
  do {
    while (lpszSentence = ::::G_SkillList_4,
          *(int *)((int)this->m_StateAttribs[0].nValue + local_54 + -4) != 0xb3) {
                    /* Unresolved local var: char[64] szName@[???]
                       Unresolved local var: int nNpcIndex@[???]
                       Unresolved local var: KPlayerPartner * pNewPartner@[???]
                       Unresolved local var: anon_struct.dwarf_495aac prop@[???] */
      local_54 = local_54 + 0x10;
      if (local_54 == 0x140) {
        return 1;
      }
    }
    iVar3 = *(int *)((int)this->m_StateAttribs[0].nValue + local_54);
    if (iVar3 < 0) {
      return 0;
    }
    nLevel = *(int *)((int)this->m_StateAttribs[0].nValue + local_54 + 4);
    if (nLevel < 0) {
      return 0;
    }
    if (*(int *)((int)this->m_StateAttribs[0].nValue + local_54 + 8) < 0) {
      return 0;
    }
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nCount@[???] */
    local_58 = 0;
    uVar2 = (uchar)(this->super_SSkillTableData).m_nValue1;
    if (uVar2 != '\0') {
      iVar11 = 0;
      local_58 = 0;
      do {
        while( true ) {
          if (((pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.
                super_KLinkArrayTemplate<KPlayerPartner,3u>.m_UseIdx.m_nSize <= iVar11) ||
              (pKVar4 = pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.
                        super_KLinkArrayTemplate<KPlayerPartner,3u>.m_UseIdx.pNode,
              pKVar4 == (KLinkNode *)0x0)) || (iVar11 = pKVar4[iVar11].nNext, iVar11 == 0))
          goto LAB_08100daf;
          if (pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.
              super_KLinkArrayTemplate<KPlayerPartner,3u>.m_Data[iVar11].m_Prop.m_btTypeId != uVar2)
          break;
          local_58 = local_58 + 1;
          if (iVar11 < 0) goto LAB_08100daf;
        }
      } while (-1 < iVar11);
    }
LAB_08100daf:
    if ((this->super_SSkillTableData).m_nChildSkillNum <= local_58) {
      return 0;
    }
    if (pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.super_KLinkArrayTemplate<KPlayerPartner,3u>.
        m_ulFreeSize == 0) {
                    /* Unresolved local var: LPCSTR szMsg@[???] */
      nSentenceLength = strlen(::::G_SkillList_4);
      iVar7 = KNpc::GetPlayerIdx(::::Npc + nLauncher);
      KPlayerChat::SendSystemInfo(1,iVar7,"",lpszSentence,nSentenceLength);
      return 0;
    }
    uVar8 = KPlayerPartner::CreateNpc
                      (iVar3,nLevel,(this->super_SSkillTableData).m_nSeries,
                       ::::Npc[nLauncher].m_SubWorldIndex,nParam1,nParam2,1,"",0);
    if (uVar8 == 0) {
      return 0;
    }
                    /* Unresolved local var: ulong ulIndex@[???] */
    if (((pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.super_KLinkArrayTemplate<KPlayerPartner,3u>.
          m_FreeIdx.m_nSize < 1) ||
        (pKVar4 = pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.
                  super_KLinkArrayTemplate<KPlayerPartner,3u>.m_FreeIdx.pNode,
        pKVar4 == (KLinkNode *)0x0)) || (iVar3 = pKVar4->nNext, iVar3 == 0)) {
      pKVar12 = (KPlayerPartner *)0x0;
    }
    else {
      psVar1 = &pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.
                super_KLinkArrayTemplate<KPlayerPartner,3u>.m_ulFreeSize;
      *psVar1 = *psVar1 - 1;
      KLinkArray::Remove(&pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.
                          super_KLinkArrayTemplate<KPlayerPartner,3u>.m_FreeIdx,iVar3);
      KLinkArray::Insert(&pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.
                          super_KLinkArrayTemplate<KPlayerPartner,3u>.m_UseIdx,iVar3);
      pKVar12 = pKVar6[iVar7].m_cPartnerArray.m_cPartnerArray.
                super_KLinkArrayTemplate<KPlayerPartner,3u>.m_Data + iVar3;
    }
    sprintf(local_50,"%s [%s]",
            ::::g_pNpcTemplate[*(int *)((int)this->m_StateAttribs[0].nValue + local_54)][0][0]->Name
            ,::::Npc[nLauncher].Name);
    pKVar10 = ::::Npc;
    pKVar5 = ::::Npc + uVar8;
    g_StrCpyLen(pKVar5->Name,local_50,0x20);
    DVar9 = g_FileName2Id(pKVar5->Name);
    (pKVar12->m_Prop).m_eType = partnercount;
    (pKVar12->m_Prop).m_bDeathVanish = true;
    (pKVar12->m_Prop).m_bBoss = false;
    pKVar10[uVar8].m_dwNameID = DVar9;
    DVar9 = ::::Npc[uVar8].m_dwID;
    pKVar12->m_ulCurLifeTime = 0;
    (pKVar12->m_Prop).m_ulOwnerNpcID = DVar9;
    (pKVar12->m_Prop).m_ulNpcID = DVar9;
    iVar3 = (this->super_SSkillTableData).m_nValue1;
    (pKVar12->m_Prop).m_ulTimeOutVanish =
         *(undefined4 *)((int)this->m_StateAttribs[0].nValue + local_54 + 8);
    (pKVar12->m_Prop).m_btTypeId = (uchar)iVar3;
    (pKVar12->m_Prop).m_ulNpcIndex = uVar8;
    pKVar5 = ::::Npc;
    (pKVar12->m_Prop).m_ulOwnerNpcIndex = nLauncher;
    pKVar5[uVar8].m_Camp = pKVar5[nLauncher].m_Camp;
    if ((uVar8 == 0) || (pKVar10 = pKVar5 + uVar8, pKVar10->m_Index < 1)) {
      pKVar10 = (KNpc *)0x0;
    }
    KNpc::SetCurrentCamp(pKVar10,pKVar5[nLauncher].m_CurrentCamp);
    local_54 = local_54 + 0x10;
    ::::Npc[uVar8].m_nPartner = nLauncher;
    if (local_54 == 0x140) {
      return 1;
    }
  } while( true );
}

// ============================================================================
// KSkill::CanCastSkill
// Address : 0x08101010  |  Size: 1358 bytes
// Symbol  : _ZNK6KSkill12CanCastSkillEiRiS0_
// ============================================================================
/* DWARF original prototype: BOOL CanCastSkill(KSkill * this, int nLauncher, int * nParam1, int *
   nParam2) */

BOOL __thiscall KSkill::CanCastSkill(KSkill *this,int nLauncher,int *nParam1,int *nParam2)

{
  uchar uVar1;
  eSKillStyle eVar2;
  KLinkNode *pKVar3;
  double __x;
  char *lpszSentence;
  int iVar4;
  int iVar5;
  uint uVar6;
  NPC_RELATION NVar7;
  DWORD DVar8;
  size_t nSentenceLength;
  KNpc *pKVar9;
  bool bVar10;
  double dVar11;
  int local_50;
  int local_24;
  int local_20 [4];
  
  pKVar9 = ::::Npc;
  if (::::Npc[nLauncher].m_bForbitAttack != false) {
    return 0;
  }
  if (*nParam1 != -1) {
    if ((this->super_SSkillTableData).m_bTargetSelf == 0) {
      if ((this->super_SSkillTableData).m_bTargetOnly != 0) {
        return 0;
      }
      goto LAB_0810106e;
    }
    *nParam1 = -1;
    *nParam2 = nLauncher;
    if (*nParam1 != -1) goto LAB_0810106e;
  }
                    /* Unresolved local var: NPC_RELATION Relation@[???] */
  iVar4 = *nParam2;
  if (iVar4 < 1) {
    return 0;
  }
  if (::::g_GlobalSetting.m_nMaxNpcCount <= iVar4) {
    return 0;
  }
  NVar7 = KNpcSet::GetRelation(&::::NpcSet,nLauncher,iVar4);
  iVar4 = (this->super_SSkillTableData).m_bTargetSelf;
  pKVar9 = ::::Npc;
  if ((iVar4 == 0) || ((NVar7 & relation_self) == 0)) {
    if (((this->super_SSkillTableData).m_bTargetNoNpc != 0) && (::::Npc[*nParam2].m_Kind != 1)) {
      return 0;
    }
    if (((this->super_SSkillTableData).m_bTargetEnemy == 0) || ((NVar7 & relation_enemy) == 0)) {
      if ((this->super_SSkillTableData).m_bTargetAlly == 0) {
        return 0;
      }
      if (::::Npc[*nParam2].m_Kind == 2) {
        return 0;
      }
      if (((NVar7 & relation_ally) == 0) && ((iVar4 == 0 || ((NVar7 & relation_self) == 0)))) {
        if ((this->super_SSkillTableData).m_bTargetOther == 0) {
          return 0;
        }
        if ((NVar7 & relation_none) == 0) {
          return 0;
        }
      }
    }
  }
LAB_0810106e:
  if (pKVar9[nLauncher].m_Kind != 1) {
    return 1;
  }
  iVar4 = (*(this->super_ISkill)._vptr_ISkill[0x14])(this);
                    /* Unresolved local var: int nWeapoinSkill@[???] */
  if ((iVar4 != 0) &&
     (DVar8 = KNpc::GetCurActiveWeaponSkill(::::Npc + nLauncher),
     DVar8 != (this->super_SSkillTableData).m_dwId)) {
    return 0;
  }
  if ((this->super_SSkillTableData).m_nEquiptLimited != -2) {
                    /* Unresolved local var: int nPlayerIdx@[???]
                       Unresolved local var: int nDetailType@[???]
                       Unresolved local var: int nParticularType@[???] */
    iVar4 = KNpc::GetPlayerIdx(::::Npc + nLauncher);
    iVar5 = KItemList::GetWeaponType(&::::Player[iVar4].m_ItemList);
    uVar6 = KItemList::GetWeaponParticular(&::::Player[iVar4].m_ItemList);
    if (iVar5 == 0) {
      if (uVar6 == 6) {
        uVar6 = 0xffffffff;
      }
    }
    else if (iVar5 == 1) {
      uVar6 = uVar6 + 100;
    }
    else {
      uVar6 = uVar6 | (iVar5 != -1) - 1;
    }
    if ((this->super_SSkillTableData).m_nEquiptLimited != uVar6) {
      return 0;
    }
  }
  iVar4 = (this->super_SSkillTableData).m_nHorseLimited;
  if (iVar4 != 0) {
    if (iVar4 == 1) {
      if (::::Npc[nLauncher].m_bRideHorse != 0) {
        return 0;
      }
    }
    else {
      if (iVar4 != 2) {
        return 0;
      }
      if (::::Npc[nLauncher].m_bRideHorse == 0) {
        return 0;
      }
    }
  }
  if ((this->super_SSkillTableData).m_eSkillStyle == SKILL_SS_CreateNpc) {
                    /* Unresolved local var: KPlayer * pPlayer@[???] */
    iVar4 = KNpc::GetPlayerIdx(::::Npc + nLauncher);
    lpszSentence = ::::G_SkillList_4;
    uVar1 = (uchar)(this->super_SSkillTableData).m_nValue1;
                    /* Unresolved local var: int nIdx@[???]
                       Unresolved local var: int nCount@[???] */
    local_50 = 0;
    if (uVar1 != '\0') {
      iVar5 = 0;
      local_50 = 0;
      do {
        if (((::::Player[iVar4].m_cPartnerArray.m_cPartnerArray.
              super_KLinkArrayTemplate<KPlayerPartner,3u>.m_UseIdx.m_nSize <= iVar5) ||
            (pKVar3 = ::::Player[iVar4].m_cPartnerArray.m_cPartnerArray.
                      super_KLinkArrayTemplate<KPlayerPartner,3u>.m_UseIdx.pNode,
            pKVar3 == (KLinkNode *)0x0)) || (iVar5 = pKVar3[iVar5].nNext, iVar5 == 0)) break;
        if (::::Player[iVar4].m_cPartnerArray.m_cPartnerArray.
            super_KLinkArrayTemplate<KPlayerPartner,3u>.m_Data[iVar5].m_Prop.m_btTypeId == uVar1) {
          local_50 = local_50 + 1;
        }
      } while (-1 < iVar5);
    }
    if ((this->super_SSkillTableData).m_nChildSkillNum <= local_50) {
      return 0;
    }
    if (::::Player[iVar4].m_cPartnerArray.m_cPartnerArray.
        super_KLinkArrayTemplate<KPlayerPartner,3u>.m_ulFreeSize == 0) {
                    /* Unresolved local var: LPCSTR szMsg@[???] */
      nSentenceLength = strlen(::::G_SkillList_4);
      iVar4 = KNpc::GetPlayerIdx(::::Npc + nLauncher);
      KPlayerChat::SendSystemInfo(1,iVar4,"",lpszSentence,nSentenceLength);
      return 0;
    }
  }
  eVar2 = (this->super_SSkillTableData).m_eSkillStyle;
  if (eVar2 == SKILL_SS_Missles) {
    if (SKILL_MF_AtTarget < (this->super_SSkillTableData).m_eMisslesForm) {
      return 1;
    }
    uVar6 = 1 << ((byte)(this->super_SSkillTableData).m_eMisslesForm & 0x1f);
    if ((uVar6 & 0x61) == 0) {
      if ((uVar6 & 6) == 0) {
        if ((uVar6 & 8) == 0) {
          return 1;
        }
        bVar10 = (this->super_SSkillTableData).m_nValue1 == 1;
      }
      else {
        if ((this->super_SSkillTableData).m_bTargetOnly == 0) {
          return 1;
        }
        bVar10 = *nParam1 == -1;
      }
      if (!bVar10) {
        return 1;
      }
    }
  }
  else if (((eVar2 != SKILL_SS_CreateNpc) && (eVar2 != SKILL_SS_InitiativeNpcState)) &&
          (eVar2 != SKILL_SS_InstantMissle)) {
    return 1;
  }
  if (*nParam1 == -1) {
    iVar4 = KNpcSet::GetDistance(nLauncher,*nParam2);
    iVar5 = (*(this->super_ISkill)._vptr_ISkill[0x12])(this);
    return (uint)(iVar4 <= iVar5);
  }
  if ((*nParam1 < 0) || (*nParam2 < 0)) {
    return 0;
  }
  local_20[0] = 0;
  local_24 = 0;
  KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                     ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                     ::::Npc[nLauncher].m_MapY,::::Npc[nLauncher].m_OffX,::::Npc[nLauncher].m_OffY,
                     local_20,&local_24);
  __x = (double)((local_24 - *nParam2) * (local_24 - *nParam2) +
                (local_20[0] - *nParam1) * (local_20[0] - *nParam1));
  dVar11 = SQRT(__x);
  if (NAN(dVar11)) {
    dVar11 = sqrt(__x);
  }
  iVar4 = (*(this->super_ISkill)._vptr_ISkill[0x12])(this);
  return (uint)((int)ROUND(dVar11) <= iVar4);
}

// ============================================================================
// KSkill::AddMagicAttribute
// Address : 0x081023e0  |  Size: 1667 bytes
// Symbol  : _ZN6KSkill17AddMagicAttributeEPK12KMagicAttrib
// ============================================================================
/* DWARF original prototype: BOOL AddMagicAttribute(KSkill * this, KMagicAttrib * pAttr) */

BOOL __thiscall KSkill::AddMagicAttribute(KSkill *this,KMagicAttrib *pAttr)

{
  SAppendSkill **ppSVar1;
  int iVar2;
  int iVar3;
  __normal_iterator<SAppendSkill*,std::vector<SAppendSkill,_std::allocator<SAppendSkill>_>_>
  __position;
  SAppendSkill local_18;
  
                    /* Unresolved local var: int nValue1@[???]
                       Unresolved local var: int nValue2@[???]
                       Unresolved local var: int nValue3@[???] */
                    /* Unresolved local var: int i@[???] */
  iVar2 = pAttr->nAttribType;
  local_18.nSkillID = pAttr->nValue[0];
  local_18.nSkillLevel = pAttr->nValue[1];
  iVar3 = pAttr->nValue[2];
  if ((iVar2 - 0xfU < 0xb) || (iVar2 - 0x119U < 0xe)) {
    this->m_MissleAttribs[this->m_nMissleAttribsNum].nAttribType = iVar2;
    this->m_MissleAttribs[this->m_nMissleAttribsNum].nValue[0] = local_18.nSkillID;
    this->m_MissleAttribs[this->m_nMissleAttribsNum].nValue[1] = local_18.nSkillLevel;
    this->m_MissleAttribs[this->m_nMissleAttribsNum].nValue[2] = iVar3;
    this->m_nMissleAttribsNum = this->m_nMissleAttribsNum + 1;
  }
  else if ((iVar2 - 1U < 0xc) || (iVar2 - 0x104U < 0x13)) {
    if (iVar2 == 0xb) {
      if (local_18.nSkillID != attrib_mana) {
                    /* Unresolved local var: SAppendSkill sAppendSkill@[???] */
        __position._M_current =
             (this->m_vAppendSkills).super__Vector_base<SAppendSkill,std::allocator<SAppendSkill>_>.
             _M_impl._M_finish;
        if (__position._M_current ==
            (this->m_vAppendSkills).super__Vector_base<SAppendSkill,std::allocator<SAppendSkill>_>.
            _M_impl._M_end_of_storage) {
          std::vector<SAppendSkill,std::allocator<SAppendSkill>_>::_M_insert_aux
                    (&this->m_vAppendSkills,__position,&local_18);
        }
        else {
          if (__position._M_current != (SAppendSkill *)0x0) {
            (__position._M_current)->nSkillLevel = local_18.nSkillLevel;
            (__position._M_current)->nSkillID = local_18.nSkillID;
          }
          ppSVar1 = &(this->m_vAppendSkills).
                     super__Vector_base<SAppendSkill,std::allocator<SAppendSkill>_>._M_impl.
                     _M_finish;
          *ppSVar1 = *ppSVar1 + 1;
        }
      }
    }
    else if (iVar2 < 0xc) {
      if (iVar2 == 5) {
        (this->super_SSkillTableData).m_eMisslesForm = local_18.nSkillID;
      }
      else if (iVar2 < 6) {
        if (iVar2 == 2) {
          (this->super_SSkillTableData).m_nSkillCostType = local_18.nSkillID;
        }
        else if (iVar2 < 3) {
          if (iVar2 == 1) {
            (this->super_SSkillTableData).m_nCost = local_18.nSkillID;
          }
        }
        else if (iVar2 == 3) {
          (this->super_SSkillTableData).m_nMinTimePerCast = local_18.nSkillID;
        }
        else if (iVar2 == 4) {
          (this->super_SSkillTableData).m_nChildSkillNum = local_18.nSkillID;
        }
      }
      else if (iVar2 == 8) {
        this->m_dwNextLevelExp = local_18.nSkillID;
      }
      else if (iVar2 < 9) {
        if (iVar2 == 6) {
          (this->super_SSkillTableData).m_nValue1 = local_18.nSkillID;
        }
        else if (iVar2 == 7) {
          (this->super_SSkillTableData).m_nValue2 = local_18.nSkillLevel;
        }
      }
      else if (iVar2 == 9) {
        (this->super_SSkillTableData).m_nWaitTime = local_18.nSkillID;
      }
      else if (iVar2 == 10) {
        (this->super_SSkillTableData).m_nMinTimePerCastOnHorse = local_18.nSkillID;
      }
    }
    else if (iVar2 == 0x10b) {
      (this->super_SSkillTableData).m_bStartEvent = (uint)(0 < local_18.nSkillID);
      (this->super_SSkillTableData).m_nStartSkillId = iVar3;
    }
    else if (iVar2 < 0x10c) {
      if (iVar2 < 0x10a) {
        if (iVar2 < 0x104) {
          if (iVar2 == 0xc) {
            (this->super_SSkillTableData).m_nEventSkillLevel = local_18.nSkillID;
          }
        }
        else if (iVar2 - 0x104U < 6) {
          *(int *)((this->super_SSkillTableData).m_szName + iVar2 * 0xc + -0xb18) =
               local_18.nSkillID;
          *(int *)((this->super_SSkillTableData).m_szName + iVar2 * 0xc + -0xb14) = iVar3;
          *(int *)((this->super_SSkillTableData).m_szName + iVar2 * 0xc + -0xb10) =
               local_18.nSkillLevel;
        }
      }
      else {
        (this->super_SSkillTableData).m_nAttackRadius = local_18.nSkillID;
      }
    }
    else if (iVar2 == 0x10e) {
      (this->super_SSkillTableData).m_bVanishedEvent = (uint)(0 < local_18.nSkillID);
      (this->super_SSkillTableData).m_nVanishedSkillId = iVar3;
    }
    else if (iVar2 < 0x10f) {
      if (iVar2 == 0x10c) {
        (this->super_SSkillTableData).m_bFlyingEvent = (uint)(0 < local_18.nSkillID);
        (this->super_SSkillTableData).m_nFlySkillId = iVar3;
      }
      else if (iVar2 == 0x10d) {
        (this->super_SSkillTableData).m_bCollideEvent = (uint)(0 < local_18.nSkillID);
        (this->super_SSkillTableData).m_nCollideSkillId = iVar3;
      }
    }
    else if (iVar2 == 0x10f) {
      (this->super_SSkillTableData).m_nDoHurt = local_18.nSkillID;
    }
    else if (iVar2 == 0x110) {
      (this->super_SSkillTableData).m_bByMissle = local_18.nSkillID;
    }
  }
  else if (iVar2 - 0x38U < 0x1b) {
    switch(iVar2) {
    case 0x38:
    case 0x39:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[0].nAttribType = iVar2;
      this->m_DamageAttribs[0].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[0].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[0].nValue[2] = iVar3;
      break;
    case 0x3a:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[1].nAttribType = 0x3a;
      this->m_DamageAttribs[1].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[1].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[1].nValue[2] = iVar3;
      break;
    case 0x3b:
    case 0x41:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[2].nAttribType = iVar2;
      this->m_DamageAttribs[2].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[2].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[2].nValue[2] = iVar3;
      break;
    case 0x3c:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[3].nAttribType = iVar2;
      this->m_DamageAttribs[3].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[3].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[3].nValue[2] = iVar3;
      break;
    case 0x3d:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[4].nAttribType = iVar2;
      this->m_DamageAttribs[4].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[4].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[4].nValue[2] = iVar3;
      break;
    case 0x3e:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[5].nAttribType = iVar2;
      this->m_DamageAttribs[5].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[5].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[5].nValue[2] = iVar3;
      break;
    case 0x3f:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[6].nAttribType = iVar2;
      this->m_DamageAttribs[6].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[6].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[6].nValue[2] = iVar3;
      break;
    case 0x40:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[7].nAttribType = iVar2;
      this->m_DamageAttribs[7].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[7].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[7].nValue[2] = iVar3;
      break;
    case 0x42:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[8].nAttribType = 0x42;
      this->m_DamageAttribs[8].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[8].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[8].nValue[2] = iVar3;
      break;
    case 0x43:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[9].nAttribType = 0x43;
      this->m_DamageAttribs[9].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[9].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[9].nValue[2] = iVar3;
      break;
    case 0x44:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[10].nAttribType = 0x44;
      this->m_DamageAttribs[10].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[10].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[10].nValue[2] = iVar3;
      break;
    case 0x45:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[0xb].nAttribType = 0x45;
      this->m_DamageAttribs[0xb].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[0xb].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[0xb].nValue[2] = iVar3;
      break;
    case 0x46:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[0xc].nAttribType = 0x46;
      this->m_DamageAttribs[0xc].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[0xc].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[0xc].nValue[2] = iVar3;
      break;
    case 0x47:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[0xd].nAttribType = 0x47;
      this->m_DamageAttribs[0xd].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[0xd].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[0xd].nValue[2] = iVar3;
      break;
    case 0x48:
      this->m_nDamageAttribsNum = this->m_nDamageAttribsNum + 1;
      this->m_DamageAttribs[0xe].nAttribType = 0x48;
      this->m_DamageAttribs[0xe].nValue[0] = local_18.nSkillID;
      this->m_DamageAttribs[0xe].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[0xe].nValue[2] = iVar3;
      break;
    case 0x49:
      this->m_DamageAttribs[0xf].nAttribType = 0x49;
      if (local_18.nSkillID == attrib_mana) {
        this->m_DamageAttribs[0xf].nValue[0] = (this->super_SSkillTableData).m_dwId;
      }
      else {
        this->m_DamageAttribs[0xf].nValue[0] = local_18.nSkillID;
      }
      this->m_DamageAttribs[0xf].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[0xf].nValue[2] = iVar3;
      break;
    case 0x4a:
      this->m_DamageAttribs[0x10].nAttribType = 0x4a;
      if (local_18.nSkillID == attrib_mana) {
        this->m_DamageAttribs[0x10].nValue[0] = (this->super_SSkillTableData).m_dwId;
      }
      else {
        this->m_DamageAttribs[0x10].nValue[0] = local_18.nSkillID;
      }
      this->m_DamageAttribs[0x10].nValue[1] = local_18.nSkillLevel;
      this->m_DamageAttribs[0x10].nValue[2] = iVar3;
      break;
    case 0x4b:
      this->m_DamageAttribs[0x11].nAttribType = 0x4b;
      this->m_DamageAttribs[0x11].nValue[0] = local_18.nSkillID;
    }
  }
  else if (local_18.nSkillLevel == 0) {
    this->m_ImmediateAttribs[this->m_nImmediateAttribsNum].nAttribType = iVar2;
    this->m_ImmediateAttribs[this->m_nImmediateAttribsNum].nValue[0] = local_18.nSkillID;
    this->m_ImmediateAttribs[this->m_nImmediateAttribsNum].nValue[1] = 0;
    this->m_ImmediateAttribs[this->m_nImmediateAttribsNum].nValue[2] = iVar3;
    this->m_nImmediateAttribsNum = this->m_nImmediateAttribsNum + 1;
  }
  else {
    this->m_StateAttribs[this->m_nStateAttribsNum].nAttribType = iVar2;
    this->m_StateAttribs[this->m_nStateAttribsNum].nValue[0] = local_18.nSkillID;
    this->m_StateAttribs[this->m_nStateAttribsNum].nValue[1] = local_18.nSkillLevel;
    this->m_StateAttribs[this->m_nStateAttribsNum].nValue[2] = iVar3;
    this->m_nStateAttribsNum = this->m_nStateAttribsNum + 1;
  }
  return 1;
}

// ============================================================================
// KSkill::ParseString2MagicAttrib
// Address : 0x08102a70  |  Size: 245 bytes
// Symbol  : _ZN6KSkill23ParseString2MagicAttribEmPcS0_
// ============================================================================
/* DWARF original prototype: BOOL ParseString2MagicAttrib(KSkill * this, ulong ulLevel, char *
   szMagicAttribName, char * szValue) */

BOOL __thiscall
KSkill::ParseString2MagicAttrib(KSkill *this,ulong ulLevel,char *szMagicAttribName,char *szValue)

{
  BOOL BVar1;
  _Rb_tree_iterator<std::pair<const_CHAR*_const,_int>_> local_2c [3];
  KMagicAttrib local_20;
  LPCSTR pcszTemp;
  char *local_c;
  
                    /* Unresolved local var: int nValue1@[???]
                       Unresolved local var: int nValue2@[???]
                       Unresolved local var: int nValue3@[???]
                       Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_CHAR*_const,_int>_> it@[???]
                       Unresolved local var: KMagicAttrib sAttr@[???] */
  if ((szMagicAttribName != (char *)0x0) && (*szMagicAttribName != '\0')) {
    local_c = szMagicAttribName;
    std::
    _Rb_tree<const_CHAR*,std::pair<const_CHAR*_const,_int>,std::_Select1st<std::pair<const_CHAR*_const,_int>_>,less_pcstr,std::allocator<std::pair<const_CHAR*_const,_int>_>_>
    ::find(local_2c,&::::g_mapMagicName._M_t,&local_c);
    if ((local_2c[0]._M_node != &::::g_mapMagicName._M_t._M_impl._M_header) &&
       (local_20.nAttribType = (int)local_2c[0]._M_node[1]._M_parent,
       (_Rb_tree_node_base *)local_20.nAttribType != (_Rb_tree_node_base *)0x112)) {
      local_20.nValue[2] = 0;
      local_20.nValue[1] = 0;
      local_20.nValue[0] = 0;
      pcszTemp = szValue;
      KSG_StringSkipSymbol(&pcszTemp,0x22);
      local_20.nValue[0] = KSG_StringGetInt(&pcszTemp,0);
      KSG_StringSkipSymbol(&pcszTemp,0x2c);
      local_20.nValue[1] = KSG_StringGetInt(&pcszTemp,0);
      KSG_StringSkipSymbol(&pcszTemp,0x2c);
      local_20.nValue[2] = KSG_StringGetInt(&pcszTemp,0);
      BVar1 = AddMagicAttribute(this,&local_20);
      return BVar1;
    }
  }
  return 0;
}

// ============================================================================
// KSkill::LoadSkillLevelData
// Address : 0x08102b70  |  Size: 849 bytes
// Symbol  : _ZN6KSkill18LoadSkillLevelDataEmi
// ============================================================================
/* DWARF original prototype: void LoadSkillLevelData(KSkill * this, DWORD dwLevel, int nRowId) */

void __thiscall KSkill::LoadSkillLevelData(KSkill *this,DWORD dwLevel,int nRowId)

{
  DWORD dwScriptId;
  KLuaScript *this_00;
  char *lpSrc;
  int iVar1;
  int iVar2;
  double dVar3;
  int local_854;
  CHAR local_83c [1024];
  char local_43c [300];
  char local_310 [300];
  char local_1e4 [300];
  char local_b8 [80];
  char local_68 [80];
  int local_18 [2];
  
                    /* Unresolved local var: char[300] szSettingNameValue@[???]
                       Unresolved local var: char[300] szSettingDataValue@[???]
                       Unresolved local var: char[1024] szResult@[???]
                       Unresolved local var: KLuaScript * pScript@[???]
                       Unresolved local var: int nSafeIndex@[???] */
  this->m_nMissleAttribsNum = 0;
  this->m_nDamageAttribsNum = 0;
  this->m_nImmediateAttribsNum = 0;
  this->m_nStateAttribsNum = 0;
  if (1 < nRowId) {
    this->m_ulLevel = dwLevel;
    dwScriptId = (this->super_SSkillTableData).m_dwSkillLevelDataScriptId;
    if ((dwScriptId != 0) && (this_00 = g_GetScript(dwScriptId), this_00 != (KLuaScript *)0x0)) {
      local_18[0] = 1;
      iVar2 = 0;
      KLuaScript::SafeCallBegin(this_00,local_18);
      do {
        iVar2 = iVar2 + 1;
        sprintf(local_68,"LvlSetting%d",iVar2);
        sprintf(local_b8,"LvlData%d",iVar2);
        KTabFile::GetString(&::::g_OrdinSkillsSetting,nRowId,local_68,"",local_1e4,300,1);
        KTabFile::GetString(&::::g_OrdinSkillsSetting,nRowId,local_b8,"",local_310,300,1);
        if ((local_1e4[0] != '\0') && (local_310[0] != '0')) {
          (*(this_00->super_KScript)._vptr_KScript[7])
                    (this_00,"GetSkillLevelData",1,&DAT_08258753,local_1e4,local_310,dwLevel);
          iVar1 = lua_gettop(this_00->m_LuaState);
          lua_typename(this_00->m_LuaState,iVar1);
          iVar1 = lua_gettop(this_00->m_LuaState);
          iVar1 = lua_type(this_00->m_LuaState,iVar1);
          if (iVar1 == 2) {
                    /* Unresolved local var: int nResult@[???] */
            iVar1 = lua_gettop(this_00->m_LuaState);
            dVar3 = lua_tonumber(this_00->m_LuaState,iVar1);
            local_854 = (int)(longlong)ROUND(dVar3);
            sprintf(local_83c,"%d",local_854);
          }
          else {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: char[80] szSettingName@[???]
                       Unresolved local var: char[80] szSettingData@[???]
                       Unresolved local var: char * szType@[???] */
            iVar1 = lua_gettop(this_00->m_LuaState);
            iVar1 = lua_isstring(this_00->m_LuaState,iVar1);
            if (iVar1 != 1) {
                    /* Unresolved local var: char[300] szMsg@[???] */
              sprintf(local_43c,::::L_Skills_2,dwLevel,local_1e4,local_310);
              g_DebugLog(local_43c);
              break;
            }
            iVar1 = lua_gettop(this_00->m_LuaState);
            lpSrc = lua_tostring(this_00->m_LuaState,iVar1);
            g_StrCpyLen(local_83c,lpSrc,0x400);
          }
          ParseString2MagicAttrib(this,dwLevel,local_1e4,local_83c);
        }
      } while (iVar2 != 0x14);
      KLuaScript::SafeCallEnd(this_00,local_18[0]);
      return;
    }
    iVar2 = (*(this->super_ISkill)._vptr_ISkill[3])(this);
    printf(::::L_Skills_1,iVar2);
  }
  return;
}

// ============================================================================
// KSkill::CreateMissle
// Address : 0x081030b0  |  Size: 1049 bytes
// Symbol  : _ZNK6KSkill12CreateMissleEiii
// ============================================================================
/* DWARF original prototype: void CreateMissle(KSkill * this, int nLauncher, int nMissleId, int
   nMissleIndex) */

void __thiscall KSkill::CreateMissle(KSkill *this,int nLauncher,int nMissleId,int nMissleIndex)

{
  int iVar1;
  KMagicAttrib *pKVar2;
  BOOL BVar3;
  int iVar4;
  KSkill *pKVar5;
  KMissle *Missle;
  
                    /* Unresolved local var: KMissle * pMissle@[???] */
  if (((nMissleId - 1U < 999) && (0 < nMissleIndex)) && (0 < nLauncher)) {
    Missle = ::::Missle + nMissleIndex;
    KMissle::operator=(::::g_MisslesLib + nMissleId,Missle);
    (Missle->super_KMissleDataStruct).m_nSeries = (this->super_SSkillTableData).m_nSeries;
    (Missle->super_KMissleDataStruct).m_nLevel = this->m_ulLevel;
    (Missle->super_KMissleDataStruct).m_byCollideEvent =
         (BYTE)(this->super_SSkillTableData).m_bCollideEvent;
    (Missle->super_KMissleDataStruct).m_bVanishedEvent =
         (this->super_SSkillTableData).m_bVanishedEvent;
    (Missle->super_KMissleDataStruct).m_byFlyEvent =
         (BYTE)(this->super_SSkillTableData).m_bFlyingEvent;
    iVar4 = (this->super_SSkillTableData).m_nFlyEventTime;
    (Missle->super_KMissleDataStruct).m_nMissleId = nMissleIndex;
    (Missle->super_KMissleDataStruct).m_nFlyEventTime = iVar4;
    (Missle->super_KMissleDataStruct).m_byClientSend =
         (BYTE)(this->super_SSkillTableData).m_bClientSend;
    (Missle->super_KMissleDataStruct).m_byIsMelee = (BYTE)(this->super_SSkillTableData).m_bIsMelee;
    (Missle->super_KMissleDataStruct).m_byTargetSelf =
         (this->super_SSkillTableData).m_bTargetSelf == 1;
    (Missle->super_KMissleDataStruct).m_nInteruptTypeWhenMove =
         (this->super_SSkillTableData).m_nInteruptTypeWhenMove;
    (Missle->super_KMissleDataStruct).m_byHeelAtParent =
         (BYTE)(this->super_SSkillTableData).m_bHeelAtParent;
    (Missle->super_KMissleDataStruct).m_byUseAttackRating =
         (BYTE)(this->super_SSkillTableData).m_bUseAttackRate;
    (Missle->super_KMissleDataStruct).m_nDoHurt = (this->super_SSkillTableData).m_nDoHurt;
    (Missle->super_KMissleDataStruct).m_eRelativePosType =
         (this->super_SSkillTableData).m_eMissleRelativePosType;
    (Missle->super_KMissleDataStruct).m_btOwerCamp = (BYTE)::::Npc[nLauncher].m_CurrentCamp;
    if (::::Npc[nLauncher].m_Kind == 1) {
      iVar4 = KNpc::GetPlayerIdx(::::Npc + nLauncher);
      (Missle->super_KMissleDataStruct).m_btOwerPKFlag =
           (BYTE)::::Player[iVar4].m_cPK.m_nNormalPKFlag;
    }
    else {
      (Missle->super_KMissleDataStruct).m_btOwerPKFlag = '\0';
    }
    if ((Missle->super_KMissleDataStruct).m_nInteruptTypeWhenMove != 0) {
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                         ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                         ::::Npc[nLauncher].m_MapY,::::Npc[nLauncher].m_OffX,
                         ::::Npc[nLauncher].m_OffY,
                         &(Missle->super_KMissleDataStruct).m_nLauncherSrcPX,
                         &(Missle->super_KMissleDataStruct).m_nLauncherSrcPY);
    }
    (Missle->super_KMissleDataStruct).m_eRelation = (this->super_SSkillTableData).m_eRelation;
    KMissle::DoWait(Missle);
                    /* Unresolved local var: int i@[???] */
    if (0 < this->m_nMissleAttribsNum) {
      iVar4 = 0;
      pKVar5 = this;
LAB_081031e0:
      while (iVar1 = pKVar5->m_MissleAttribs[0].nAttribType, iVar1 == 0x15) {
        pKVar2 = pKVar5->m_MissleAttribs;
        iVar4 = iVar4 + 1;
        pKVar5 = (KSkill *)((pKVar5->super_SSkillTableData).m_szName + 0xc);
        (Missle->super_KMissleDataStruct).m_nMissRate = pKVar2->nValue[0];
        if (this->m_nMissleAttribsNum <= iVar4) goto LAB_08103234;
      }
      if (iVar1 < 0x16) {
        if (iVar1 == 0x11) {
          pKVar2 = pKVar5->m_MissleAttribs;
          iVar4 = iVar4 + 1;
          pKVar5 = (KSkill *)((pKVar5->super_SSkillTableData).m_szName + 0xc);
          (Missle->super_KMissleDataStruct).m_nLifeTime = pKVar2->nValue[0];
          if (this->m_nMissleAttribsNum <= iVar4) goto LAB_08103234;
          goto LAB_081031e0;
        }
        if (iVar1 < 0x12) {
          if (iVar1 == 0xf) {
            (Missle->super_KMissleDataStruct).m_eMoveKind = pKVar5->m_MissleAttribs[0].nValue[0];
          }
          else if (iVar1 == 0x10) {
            (Missle->super_KMissleDataStruct).m_nSpeed = pKVar5->m_MissleAttribs[0].nValue[0];
          }
        }
        else if (iVar1 == 0x12) {
          (Missle->super_KMissleDataStruct).m_nHeight = pKVar5->m_MissleAttribs[0].nValue[0];
        }
        else if (iVar1 == 0x13) {
          (Missle->super_KMissleDataStruct).m_nDamageRange = pKVar5->m_MissleAttribs[0].nValue[0];
        }
      }
      else {
        if (iVar1 == 0x11a) {
          pKVar2 = pKVar5->m_MissleAttribs;
          iVar4 = iVar4 + 1;
          pKVar5 = (KSkill *)((pKVar5->super_SSkillTableData).m_szName + 0xc);
          iVar1 = this->m_nMissleAttribsNum;
          (Missle->super_KMissleDataStruct).m_ulDamageInterval = pKVar2->nValue[0];
          if (iVar1 <= iVar4) goto LAB_08103234;
          goto LAB_081031e0;
        }
        if (iVar1 < 0x11b) {
          if (iVar1 == 0x16) {
            (Missle->super_KMissleDataStruct).m_nRestHitCount = pKVar5->m_MissleAttribs[0].nValue[0]
            ;
          }
          else if (iVar1 == 0x119) {
            (Missle->super_KMissleDataStruct).m_nCollideRange = pKVar5->m_MissleAttribs[0].nValue[0]
            ;
            (Missle->super_KMissleDataStruct).m_byRangeDamage =
                 (BYTE)pKVar5->m_MissleAttribs[0].nValue[1];
            (Missle->super_KMissleDataStruct).m_nDamageRange = pKVar5->m_MissleAttribs[0].nValue[2];
          }
          goto LAB_08103226;
        }
        if (iVar1 == 0x11c) {
          (Missle->super_KMissleDataStruct).m_byCollideVanish =
               (BYTE)pKVar5->m_MissleAttribs[0].nValue[1];
        }
        else {
          if (iVar1 < 0x11c) {
            iVar4 = iVar4 + 1;
            (Missle->super_KMissleDataStruct).m_nHeightSpeed = pKVar5->m_MissleAttribs[0].nValue[0];
            pKVar2 = pKVar5->m_MissleAttribs;
            pKVar5 = (KSkill *)((pKVar5->super_SSkillTableData).m_szName + 0xc);
            (Missle->super_KMissleDataStruct).m_nZAcceleration = pKVar2->nValue[1];
            if (this->m_nMissleAttribsNum <= iVar4) goto LAB_08103234;
            goto LAB_081031e0;
          }
          if (iVar1 == 0x11d) {
            (Missle->super_KMissleDataStruct).m_nParam1 = pKVar5->m_MissleAttribs[0].nValue[0];
            (Missle->super_KMissleDataStruct).m_nParam2 = pKVar5->m_MissleAttribs[0].nValue[1];
            (Missle->super_KMissleDataStruct).m_nParam3 = pKVar5->m_MissleAttribs[0].nValue[2];
          }
        }
      }
LAB_08103226:
      iVar4 = iVar4 + 1;
      pKVar5 = (KSkill *)((pKVar5->super_SSkillTableData).m_szName + 0xc);
      if (this->m_nMissleAttribsNum <= iVar4) goto LAB_08103234;
      goto LAB_081031e0;
    }
LAB_08103234:
    if ((this->super_SSkillTableData).m_bIsMelee == 0) {
      iVar4 = KNpc::ModifyMissleSpeed
                        (::::Npc + nLauncher,(Missle->super_KMissleDataStruct).m_nSpeed);
      (Missle->super_KMissleDataStruct).m_nSpeed = iVar4;
      BVar3 = KNpc::ModifyMissleCollsion
                        (::::Npc + nLauncher,
                         (uint)((Missle->super_KMissleDataStruct).m_byCollideVanish != '\0'));
      (Missle->super_KMissleDataStruct).m_byCollideVanish = (BYTE)BVar3;
    }
    else {
      iVar4 = KNpc::ModifyMissleLifeTime
                        (::::Npc + nLauncher,(Missle->super_KMissleDataStruct).m_nLifeTime);
      (Missle->super_KMissleDataStruct).m_nLifeTime = iVar4;
    }
    iVar4 = KNpc::ModifyMissleMissRate
                      (::::Npc + nLauncher,(this->super_SSkillTableData).m_dwId,
                       (Missle->super_KMissleDataStruct).m_nMissRate);
    (Missle->super_KMissleDataStruct).m_nMissRate = iVar4;
  }
  return;
}

// ============================================================================
// KSkill::CreateMissleMagicAttribsLink
// Address : 0x081034d0  |  Size: 963 bytes
// Symbol  : _ZNK6KSkill28CreateMissleMagicAttribsLinkEi
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: KMissleMagicAttribsLink * CreateMissleMagicAttribsLink(KSkill * this,
   int nLauncher) */

KMissleMagicAttribsLink * __thiscall
KSkill::CreateMissleMagicAttribsLink(KSkill *this,int nLauncher)

{
  map<int,TSkillAdditionInfo,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
  *this_00;
  DWORD DVar1;
  ulong uVar2;
  KMissleMagicAttribsLink *pKVar3;
  KMagicAttrib *pKVar4;
  _Rb_tree_node_base *p_Var5;
  SAppendSkill *pSVar6;
  ulong uVar7;
  KSkill *this_01;
  KMissleMagicAttribsLink *pKVar8;
  SAppendSkill *pSVar9;
  KMissleMagicAttribsLink *local_44;
  _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> local_2c;
  _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> local_28;
  _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> local_24 [2];
  pair<const_int,TSkillAdditionInfo> local_1c;
  DWORD local_14;
  
                    /* Unresolved local var: KMissleMagicAttribsLink * pMagicAttribsFirst@[???] */
  if ((nLauncher < 0) || ((this->super_SSkillTableData).m_bClientSend != 0)) {
    return (KMissleMagicAttribsLink *)0x0;
  }
  pKVar3 = operator_new(0x29c);
  pKVar4 = pKVar3->m_sStateAttribs + 1;
  do {
    pKVar4[-1].nAttribType = 0;
    pKVar4[-1].nValue[2] = 0;
    pKVar4[-1].nValue[1] = 0;
    pKVar4[-1].nValue[0] = 0;
    pKVar4 = pKVar4 + 1;
  } while (pKVar4 != (KMagicAttrib *)pKVar3->m_sDamageAttribs[0].nValue);
  pKVar4 = pKVar3->m_sDamageAttribs + 1;
  do {
    pKVar4[-1].nAttribType = 0;
    pKVar4[-1].nValue[2] = 0;
    pKVar4[-1].nValue[1] = 0;
    pKVar4[-1].nValue[0] = 0;
    pKVar4 = pKVar4 + 1;
  } while (pKVar4 != pKVar3[1].m_sStateAttribs);
  DVar1 = (this->super_SSkillTableData).m_dwId;
  pKVar3->m_nDamageAttribsNum = 0;
  pKVar3->m_nImmediateAttribsNum = 0;
  pKVar3->m_nStateAttribsNum = 0;
  pKVar3->m_nSkillID = DVar1;
  uVar7 = this->m_ulLevel;
  pKVar3->m_pImmediateAttribs = (KMagicAttrib *)0x0;
  pKVar3->m_pNext = (KMissleMagicAttribsLink *)0x0;
  pKVar3->m_nSkillLevel = uVar7;
  memcpy(pKVar3->m_sStateAttribs,this->m_StateAttribs,this->m_nStateAttribsNum << 4);
  pKVar3->m_nStateAttribsNum = this->m_nStateAttribsNum;
  pKVar3->m_pImmediateAttribs = this->m_ImmediateAttribs;
  pKVar3->m_nImmediateAttribsNum = this->m_nImmediateAttribsNum;
  pKVar3->m_nDamageAttribsNum = this->m_nDamageAttribsNum;
  if (nLauncher == 0) {
    memcpy(pKVar3->m_sDamageAttribs,this->m_DamageAttribs,0x140);
    return pKVar3;
  }
                    /* Unresolved local var: int nDamageAddPercent@[???]
                       Unresolved local var: TSkillAdditionInfo * pSkillAdditionInfo@[???]
                       Unresolved local var: KSkill * pAppendSkill@[???]
                       Unresolved local var: KMissleMagicAttribsLink * pMagicAttribsLast@[???]
                       Unresolved local var: int nAppendLevel@[???]
                       Unresolved local var:
                       __normal_iterator<const_SAppendSkill*,std::vector<SAppendSkill,_std::allocator<SAppendSkill>_>_>
                       it@[???] */
  local_14 = (this->super_SSkillTableData).m_dwId;
  this_00 = &::::Npc[nLauncher].m_SkillList.m_mpSkillAdditionInfo;
  p_Var5 = &::::Npc[nLauncher].m_SkillList.m_mpSkillAdditionInfo._M_t._M_impl._M_header;
  std::
  _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
  ::find(local_24,&this_00->_M_t,(int *)&local_14);
  if (p_Var5 != local_24[0]._M_node) {
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_int,_TSkillAdditionInfo>_> __i@[???] */
    std::
    _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
    ::lower_bound(&local_28,&this_00->_M_t,(int *)&local_14);
    if ((p_Var5 == local_28._M_node) || ((int)local_14 < (int)local_28._M_node[1]._M_color)) {
      local_1c.second.nAdditionValue = 0;
      local_1c.first = local_14;
      std::
      _Rb_tree<int,std::pair<const_int,_TSkillAdditionInfo>,std::_Select1st<std::pair<const_int,_TSkillAdditionInfo>_>,std::less<int>,std::allocator<std::pair<const_int,_TSkillAdditionInfo>_>_>
      ::insert_unique(&local_2c,&this_00->_M_t,local_28,&local_1c);
      local_28._M_node = local_2c._M_node;
    }
    if (local_28._M_node != (_Rb_tree_node_base *)0xffffffec) {
      p_Var5 = local_28._M_node[1]._M_parent;
      goto LAB_0810365d;
    }
  }
  p_Var5 = (_Rb_tree_node_base *)0x0;
LAB_0810365d:
  KNpc::AppendSkillEffect
            (::::Npc + nLauncher,(this->super_SSkillTableData).m_bIsPhysical,
             (this->super_SSkillTableData).m_bIsMelee,this->m_DamageAttribs,pKVar3->m_sDamageAttribs
             ,(int)&p_Var5->_M_color + ::::Npc[nLauncher].m_nSkillEnhance);
  KNpc::AppendMagicAttrib
            (::::Npc + nLauncher,(this->super_SSkillTableData).m_dwId,pKVar3->m_sStateAttribs,
             pKVar3->m_nStateAttribsNum);
  pSVar6 = (this->m_vAppendSkills).super__Vector_base<SAppendSkill,std::allocator<SAppendSkill>_>.
           _M_impl._M_start;
  if (pSVar6 != (this->m_vAppendSkills).
                super__Vector_base<SAppendSkill,std::allocator<SAppendSkill>_>._M_impl._M_finish) {
    local_44 = pKVar3;
    do {
      pSVar9 = pSVar6 + 1;
      uVar7 = KSkillList::GetCurrentLevel(&::::Npc[nLauncher].m_SkillList,pSVar6->nSkillID,1);
      if (0 < (int)uVar7) {
        if (pSVar6->nSkillLevel < (int)uVar7) {
          uVar7 = pSVar6->nSkillLevel;
        }
        uVar2 = pSVar6->nSkillID;
                    /* Unresolved local var: KSkill * pSkill@[???] */
        if ((((uVar2 - 1 < 1999) && (0 < (int)uVar7)) && ((int)uVar7 < 0x40)) &&
           ((this_01 = ::::g_SkillManager.m_pOrdinSkill[uVar2 - 2][uVar7 + 0x3f],
            this_01 != (KSkill *)0x0 ||
            (this_01 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar2,uVar7),
            this_01 != (KSkill *)0x0)))) {
LAB_08103750:
          if ((this_01->super_SSkillTableData).m_bBaseSkill == 0) goto code_r0x0810375e;
          pKVar8 = CreateMissleMagicAttribsLink(this_01,nLauncher);
          local_44->m_pNext = pKVar8;
          while (local_44->m_pNext != (KMissleMagicAttribsLink *)0x0) {
            local_44 = local_44->m_pNext;
          }
        }
      }
LAB_081037a0:
      pSVar6 = pSVar9;
    } while ((this->m_vAppendSkills).super__Vector_base<SAppendSkill,std::allocator<SAppendSkill>_>.
             _M_impl._M_finish != pSVar9);
  }
  return pKVar3;
code_r0x0810375e:
  uVar2 = (this_01->super_SSkillTableData).m_nChildSkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if ((0x7ce < uVar2 - 1) ||
     ((this_01 = ::::g_SkillManager.m_pOrdinSkill[uVar2 - 2][uVar7 + 0x3f], this_01 == (KSkill *)0x0
      && (this_01 = KSkillManager::InstanceSkill(&::::g_SkillManager,uVar2,uVar7),
         this_01 == (KSkill *)0x0)))) goto LAB_081037a0;
  goto LAB_08103750;
}

// ============================================================================
// KSkill::CreateMissleMagicAttribsData
// Address : 0x081038a0  |  Size: 60 bytes
// Symbol  : _ZNK6KSkill28CreateMissleMagicAttribsDataEi
// ============================================================================
/* DWARF original prototype: KMissleMagicAttribsData * CreateMissleMagicAttribsData(KSkill * this,
   int nLauncher) */

KMissleMagicAttribsData * __thiscall
KSkill::CreateMissleMagicAttribsData(KSkill *this,int nLauncher)

{
  KMissleMagicAttribsLink *pKVar1;
  KMissleMagicAttribsData *pKVar2;
  
                    /* Unresolved local var: KMissleMagicAttribsLink * pMagicAttribsFirst@[???]
                       Unresolved local var: KMissleMagicAttribsData * pMissleMagicAttribsData@[???]
                        */
  pKVar1 = CreateMissleMagicAttribsLink(this,nLauncher);
  pKVar2 = (KMissleMagicAttribsData *)0x0;
  if (pKVar1 != (KMissleMagicAttribsLink *)0x0) {
    pKVar2 = operator_new(8);
    pKVar2->m_pMagicAttribsFirst = pKVar1;
    pKVar2->nRef = 0;
  }
  return pKVar2;
}

// ============================================================================
// KSkill::GetSkillIdFromName
// Address : 0x081038e0  |  Size: 142 bytes
// Symbol  : _ZN6KSkill18GetSkillIdFromNameEPc
// ============================================================================
int KSkill::GetSkillIdFromName(char *szSkillName)

{
  int iVar1;
  KSkill *pKVar2;
  ulong ulSkillID;
  uint uVar3;
  uint uVar4;
  
  if (szSkillName != (char *)0x0) {
    ulSkillID = 0;
    uVar4 = 0xffffffff;
    if (*szSkillName != '\0') {
      while( true ) {
        uVar3 = uVar4;
        ulSkillID = ulSkillID + 1;
        uVar4 = uVar3 + 1;
        if (ulSkillID == 2000) break;
                    /* Unresolved local var: KSkill * pSkill@[???] */
                    /* Unresolved local var: KSkill * pOrdinSkill@[???] */
        if ((uVar4 < 1999) &&
           (((pKVar2 = ::::g_SkillManager.m_pOrdinSkill[uVar3 + 1][0], pKVar2 != (KSkill *)0x0 ||
             (pKVar2 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,1),
             pKVar2 != (KSkill *)0x0)) &&
            (iVar1 = strcmp((pKVar2->super_SSkillTableData).m_szName,szSkillName), iVar1 == 0)))) {
          return ulSkillID;
        }
      }
    }
  }
                    /* Unresolved local var: int i@[???] */
  return -1;
}

// ============================================================================
// KSkill::CastMissles
// Address : 0x081039e0  |  Size: 7667 bytes
// Symbol  : _ZNK6KSkill11CastMisslesEiiii18eSkillLauncherType
// ============================================================================
/* DWARF original prototype: BOOL CastMissles(KSkill * this, int nLauncher, int nParam1, int
   nParam2, int nWaitTime, eSkillLauncherType eLauncherType) */

BOOL __thiscall
KSkill::CastMissles(KSkill *this,int nLauncher,int nParam1,int nParam2,int nWaitTime,
                   eSkillLauncherType eLauncherType)

{
  double dVar1;
  KMissle *pKVar2;
  uint nYOffset;
  uint nXOffset;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  KMissle *pKVar7;
  int iVar8;
  double dVar9;
  int *local_d0;
  int *local_cc;
  int *local_c8;
  int *local_c4;
  int *local_bc;
  int *local_b8;
  int *local_b4;
  int local_b0;
  int local_ac;
  int local_a8;
  int local_a4;
  int local_a0;
  int local_9c;
  int local_98;
  int local_94;
  int local_80;
  int local_7c;
  int local_78;
  int local_74;
  int local_70;
  int local_6c;
  anon_struct_dwarf_72e4e9 local_54;
  int nRefPY;
  int nRefPX;
  int nDesPY;
  int local_1c;
  int nSrcPY;
  int nSrcPX;
  
                    /* Unresolved local var: int nRegionId@[???]
                       Unresolved local var: int nDesMapX@[???]
                       Unresolved local var: int nDesMapY@[???]
                       Unresolved local var: int nDesOffX@[???]
                       Unresolved local var: int nDesOffY@[???]
                       Unresolved local var: int nSrcOffX@[???]
                       Unresolved local var: int nSrcOffY@[???]
                       Unresolved local var: int nDesPX@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nDir@[???]
                       Unresolved local var: int nDirIndex@[???]
                       Unresolved local var: int nTargetId@[???]
                       Unresolved local var: anon_struct.dwarf_72e4e9 SkillParam@[???] */
  pKVar2 = ::::Missle;
  nSrcPX = 0;
  local_54.nWaitTime = nWaitTime;
  nSrcPY = 0;
  local_1c = 0;
  nDesPY = 0;
  nRefPX = 0;
  nRefPY = 0;
  local_54.eLauncherType = SKILL_SLT_Npc;
  local_54.nParent = 0;
  local_54.eParentType = SKILL_SLT_Npc;
  local_54.nTargetId = 0;
  if (nLauncher < 1) {
    return 0;
  }
  if ((this->super_SSkillTableData).m_bClientSend == 2) {
    return 1;
  }
  switch((this->super_SSkillTableData).m_eMisslesForm) {
  case SKILL_MF_Wall:
    if (nParam1 == -2) {
      return 0;
    }
    if (eLauncherType == SKILL_SLT_Npc) {
                    /* Unresolved local var: int nRegionId@[???]
                       Unresolved local var: int nDesMapX@[???]
                       Unresolved local var: int nDesMapY@[???]
                       Unresolved local var: int nTargetId@[???] */
      if (nParam1 == -1) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                           ::::Npc[nParam2].m_RegionIndex,::::Npc[nParam2].m_MapX,
                           ::::Npc[nParam2].m_MapY,0x4000,0x4000,&local_1c,&nDesPY);
        local_80 = nParam2;
      }
      else {
        local_80 = -1;
        local_1c = (nParam1 / 0x20) * 0x20 + 0x10;
        nDesPY = (nParam2 / 0x20) * 0x20 + 0x10;
      }
      if ((local_1c < 0) || (nDesPY < 0)) {
        printf(::::L_SkillList_1);
        local_1c = 0;
        nDesPY = 0;
      }
      if (::::Npc[nLauncher].m_SubWorldIndex < 0) {
        return 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                         ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                         ::::Npc[nLauncher].m_MapY,0x4000,0x4000,&nSrcPX,&nSrcPY);
      iVar8 = nDesPY - nSrcPY;
      iVar6 = local_1c - nSrcPX;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
      if (iVar6 == 0 && iVar8 == 0) {
LAB_0810436b:
        iVar6 = 0xf;
      }
      else {
        dVar1 = (double)(iVar8 * iVar8 + iVar6 * iVar6);
        dVar9 = SQRT(dVar1);
        if (NAN(dVar9)) {
          dVar9 = sqrt(dVar1);
        }
        if ((int)ROUND(dVar9) == 0) goto LAB_0810436b;
                    /* Unresolved local var: int i@[???] */
        iVar4 = (iVar8 * 0x400) / (int)ROUND(dVar9);
        local_98 = -1;
        iVar8 = 0;
        iVar3 = 0;
        while (iVar5 = iVar3, iVar4 <= ::::g_nSin[iVar5]) {
          if (iVar5 + 1 == 0x20) goto LAB_081056e3;
          iVar8 = iVar8 + 4;
          local_98 = iVar5;
          iVar3 = iVar5 + 1;
        }
        iVar8 = local_98 * 4;
        iVar5 = local_98;
LAB_081056e3:
        local_b4 = (int *)(iVar8 + (int)::::g_nSin);
        if (*local_b4 != iVar4) {
          iVar5 = iVar5 + (uint)(iVar4 - *(int *)((int)::::g_nSin + iVar8 + 4) < *local_b4 - iVar4);
        }
        if ((-1 < iVar6) && (iVar5 != 0)) {
          iVar5 = 0x40 - iVar5;
        }
                    /* Unresolved local var: int nRet@[???] */
        iVar8 = (iVar5 << 6) >> 6;
        iVar6 = iVar8 + 0x10;
        if (0x3f < iVar6) {
          iVar6 = iVar8 + -0x30;
        }
      }
      local_54.eLauncherType = SKILL_SLT_Npc;
      local_54.nLauncher = nLauncher;
      local_54.nTargetId = local_80;
      if (*(short *)((int)&(this->super_SSkillTableData).m_nValue2 + 2) == 0) {
        iVar8 = local_1c;
        iVar3 = nDesPY;
      }
      else {
        iVar8 = nSrcPX;
        iVar3 = nSrcPY;
      }
    }
    else {
      if (eLauncherType != SKILL_SLT_Missle) goto switchD_08103a8c_caseD_4;
                    /* Unresolved local var: KMissle * pMissle@[???]
                       Unresolved local var: int nDir@[???] */
      if (::::Missle[nLauncher].super_KMissleDataStruct.m_dwLauncherId !=
          ::::Npc[::::Missle[nLauncher].super_KMissleDataStruct.m_nLauncher].m_dwID) {
        return 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + ::::Missle[nLauncher].super_KMissleDataStruct.m_nSubWorldId,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nRegionId,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapX,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapY,0x4000,0x4000,
                         &nRefPX,&nRefPY);
      iVar8 = pKVar2[nLauncher].super_KMissleDataStruct.m_nDir;
      iVar6 = iVar8 + 0x10;
      if (0x3f < iVar6) {
        iVar6 = iVar8 + -0x30;
      }
      local_54.nLauncher = pKVar2[nLauncher].super_KMissleDataStruct.m_nLauncher;
      local_54.nParent = 2;
      local_54.nTargetId = pKVar2[nLauncher].super_KMissleDataStruct.m_nFollowNpcIdx;
      iVar8 = nRefPX;
      iVar3 = nRefPY;
    }
LAB_08103b62:
    CastWall(this,&local_54,iVar6,iVar8,iVar3);
    goto switchD_08103a8c_caseD_4;
  case SKILL_MF_Line:
    if (nParam1 == -2) {
      if (eLauncherType != SKILL_SLT_Npc) {
        if (eLauncherType != SKILL_SLT_Missle) goto switchD_08103a8c_caseD_4;
                    /* Unresolved local var: KMissle * pMissle@[???] */
        if (0x40 < (uint)nParam2) {
          return 0;
        }
        if (::::Missle[nLauncher].super_KMissleDataStruct.m_dwLauncherId !=
            ::::Npc[::::Missle[nLauncher].super_KMissleDataStruct.m_nLauncher].m_dwID) {
          return 0;
        }
        KSubWorld::Map2Mps(::::SubWorld +
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nSubWorldId,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nRegionId,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapX,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapY,0x4000,
                           0x4000,&nRefPX,&nRefPY);
        local_54.nLauncher = pKVar2[nLauncher].super_KMissleDataStruct.m_nLauncher;
        local_54.nParent = nLauncher;
        local_54.nTargetId = pKVar2[nLauncher].super_KMissleDataStruct.m_nFollowNpcIdx;
        iVar6 = nParam2;
        iVar8 = nRefPX;
        iVar3 = nRefPY;
        goto LAB_08103b62;
      }
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                         ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                         ::::Npc[nLauncher].m_MapY,0x4000,0x4000,&nSrcPX,&nSrcPY);
      if (0x40 < (uint)nParam2) {
        return 0;
      }
      local_54.eLauncherType = SKILL_SLT_Npc;
      local_54.nTargetId = -1;
      local_54.nLauncher = nLauncher;
      iVar6 = nParam2;
      iVar8 = nSrcPX;
      iVar3 = nSrcPY;
    }
    else {
      if (eLauncherType == SKILL_SLT_Npc) {
                    /* Unresolved local var: int nRegionId@[???]
                       Unresolved local var: int nDesMapX@[???]
                       Unresolved local var: int nDesMapY@[???]
                       Unresolved local var: int nTargetId@[???] */
        if (nParam1 == -1) {
          KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                             ::::Npc[nParam2].m_RegionIndex,::::Npc[nParam2].m_MapX,
                             ::::Npc[nParam2].m_MapY,0x4000,0x4000,&local_1c,&nDesPY);
          local_7c = nParam2;
        }
        else {
          local_7c = -1;
          local_1c = (nParam1 / 0x20) * 0x20 + 0x10;
          nDesPY = (nParam2 / 0x20) * 0x20 + 0x10;
        }
        if ((local_1c < 0) || (nDesPY < 0)) {
          printf(::::L_SkillList_1);
          local_1c = 0;
          nDesPY = 0;
        }
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                           ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                           ::::Npc[nLauncher].m_MapY,0x4000,0x4000,&nSrcPX,&nSrcPY);
        iVar8 = nDesPY - nSrcPY;
        iVar6 = local_1c - nSrcPX;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
        if (iVar6 == 0 && iVar8 == 0) {
LAB_08104647:
          iVar6 = -1;
        }
        else {
          dVar1 = (double)(iVar8 * iVar8 + iVar6 * iVar6);
          dVar9 = SQRT(dVar1);
          if (NAN(dVar9)) {
            dVar9 = sqrt(dVar1);
          }
          if ((int)ROUND(dVar9) == 0) goto LAB_08104647;
                    /* Unresolved local var: int i@[???] */
          iVar4 = (iVar8 * 0x400) / (int)ROUND(dVar9);
          local_94 = -1;
          iVar8 = 0;
          iVar3 = 0;
          while (iVar5 = iVar3, iVar4 <= ::::g_nSin[iVar5]) {
            if (iVar5 + 1 == 0x20) goto LAB_08105471;
            iVar8 = iVar8 + 4;
            local_94 = iVar5;
            iVar3 = iVar5 + 1;
          }
          iVar8 = local_94 * 4;
          iVar5 = local_94;
LAB_08105471:
          local_b8 = (int *)(iVar8 + (int)::::g_nSin);
          if (*local_b8 != iVar4) {
            iVar5 = iVar5 + (uint)(iVar4 - *(int *)((int)::::g_nSin + iVar8 + 4) < *local_b8 - iVar4
                                  );
          }
          if ((iVar6 < 0) || (iVar5 == 0)) {
            iVar6 = (iVar5 << 6) >> 6;
          }
          else {
            iVar6 = (0x40 - iVar5) * 0x40 >> 6;
          }
        }
        local_54.eLauncherType = SKILL_SLT_Npc;
        local_54.nTargetId = local_7c;
        local_54.nLauncher = nLauncher;
        if (::::g_MisslesLib[(this->super_SSkillTableData).m_nChildSkillId].super_KMissleDataStruct.
            m_eMoveKind == MISSLE_MMK_Parabola) {
                    /* Unresolved local var: int nYLength@[???]
                       Unresolved local var: int nXLength@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nCos@[???] */
          if ((nSrcPX == local_1c) && (nSrcPY == nDesPY)) {
            return 0;
          }
          dVar1 = (double)((nSrcPY - nDesPY) * (nSrcPY - nDesPY) +
                          (nSrcPX - local_1c) * (nSrcPX - local_1c));
          dVar9 = SQRT(dVar1);
          if (NAN(dVar9)) {
            dVar9 = sqrt(dVar1);
          }
          iVar8 = (int)ROUND(dVar9);
          if (iVar8 == 0) {
            return 0;
          }
          nYOffset = ((nDesPY - nSrcPY) * 0x400) / iVar8;
          if (0x400 < (int)(((int)nYOffset >> 0x1f ^ nYOffset) - ((int)nYOffset >> 0x1f))) {
            return 0;
          }
          nXOffset = ((local_1c - nSrcPX) * 0x400) / iVar8;
          if (0x400 < (int)(((int)nXOffset >> 0x1f ^ nXOffset) - ((int)nXOffset >> 0x1f))) {
            return 0;
          }
          CastExtractiveLineMissle
                    (this,&local_54,iVar6,nSrcPX,nSrcPY,nXOffset,nYOffset,local_1c,nDesPY);
        }
        else {
          CastLine(this,&local_54,iVar6,nSrcPX,nSrcPY);
        }
        goto switchD_08103a8c_caseD_4;
      }
      if (eLauncherType != SKILL_SLT_Missle) goto switchD_08103a8c_caseD_4;
                    /* Unresolved local var: KMissle * pMissle@[???] */
      if (::::Missle[nLauncher].super_KMissleDataStruct.m_dwLauncherId !=
          ::::Npc[::::Missle[nLauncher].super_KMissleDataStruct.m_nLauncher].m_dwID) {
        return 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + ::::Missle[nLauncher].super_KMissleDataStruct.m_nSubWorldId,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nRegionId,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapX,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapY,0x4000,0x4000,
                         &nRefPX,&nRefPY);
      local_54.nLauncher = pKVar2[nLauncher].super_KMissleDataStruct.m_nLauncher;
      local_54.eParentType = SKILL_SLT_Missle;
      local_54.nParent = nLauncher;
      local_54.nTargetId = pKVar2[nLauncher].super_KMissleDataStruct.m_nFollowNpcIdx;
      iVar6 = pKVar2[nLauncher].super_KMissleDataStruct.m_nDir;
      iVar8 = nRefPX;
      iVar3 = nRefPY;
    }
    CastLine(this,&local_54,iVar6,iVar8,iVar3);
    goto switchD_08103a8c_caseD_4;
  case SKILL_MF_Spread:
    if (nParam1 == -2) {
      if (eLauncherType == SKILL_SLT_Npc) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                           ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                           ::::Npc[nLauncher].m_MapY,0x4000,0x4000,&nSrcPX,&nSrcPY);
        if (0x40 < (uint)nParam2) {
          return 0;
        }
        local_54.eLauncherType = SKILL_SLT_Npc;
        local_54.nTargetId = -1;
        local_54.nLauncher = nLauncher;
        CastSpread(this,&local_54,nParam2,nSrcPX,nSrcPY);
      }
      else if (eLauncherType == SKILL_SLT_Missle) {
                    /* Unresolved local var: KMissle * pMissle@[???] */
        if (0x40 < (uint)nParam2) {
          return 0;
        }
        if (::::Missle[nLauncher].super_KMissleDataStruct.m_dwLauncherId !=
            ::::Npc[::::Missle[nLauncher].super_KMissleDataStruct.m_nLauncher].m_dwID) {
          return 0;
        }
        KSubWorld::Map2Mps(::::SubWorld +
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nSubWorldId,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nRegionId,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapX,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapY,0x4000,
                           0x4000,&nRefPX,&nRefPY);
        local_54.nLauncher = pKVar2[nLauncher].super_KMissleDataStruct.m_nLauncher;
        local_54.eParentType = SKILL_SLT_Missle;
        local_54.nParent = nLauncher;
        local_54.nTargetId = pKVar2[nLauncher].super_KMissleDataStruct.m_nFollowNpcIdx;
        CastSpread(this,&local_54,nParam2,nRefPX,nRefPY);
      }
      goto switchD_08103a8c_caseD_4;
    }
    if (eLauncherType == SKILL_SLT_Npc) {
                    /* Unresolved local var: int nRegionId@[???]
                       Unresolved local var: int nDesMapX@[???]
                       Unresolved local var: int nDesMapY@[???]
                       Unresolved local var: int nTargetId@[???] */
      if (nParam1 == -1) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                           ::::Npc[nParam2].m_RegionIndex,::::Npc[nParam2].m_MapX,
                           ::::Npc[nParam2].m_MapY,0x4000,0x4000,&local_1c,&nDesPY);
        local_78 = nParam2;
      }
      else {
        local_78 = -1;
        local_1c = (nParam1 / 0x20) * 0x20 + 0x10;
        nDesPY = (nParam2 / 0x20) * 0x20 + 0x10;
      }
      if ((local_1c < 0) || (nDesPY < 0)) {
        printf(::::L_SkillList_1);
        local_1c = 0;
        nDesPY = 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                         ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                         ::::Npc[nLauncher].m_MapY,0x4000,0x4000,&nSrcPX,&nSrcPY);
      iVar8 = nDesPY - nSrcPY;
      iVar6 = local_1c - nSrcPX;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
      if (iVar6 == 0 && iVar8 == 0) {
LAB_08104538:
        iVar6 = -1;
      }
      else {
        dVar1 = (double)(iVar8 * iVar8 + iVar6 * iVar6);
        dVar9 = SQRT(dVar1);
        if (NAN(dVar9)) {
          dVar9 = sqrt(dVar1);
        }
        if ((int)ROUND(dVar9) == 0) goto LAB_08104538;
                    /* Unresolved local var: int i@[???] */
        iVar4 = (iVar8 * 0x400) / (int)ROUND(dVar9);
        local_9c = -1;
        iVar8 = 0;
        iVar3 = 0;
        while (iVar5 = iVar3, iVar4 <= ::::g_nSin[iVar5]) {
          if (iVar5 + 1 == 0x20) goto LAB_08105347;
          iVar8 = iVar8 + 4;
          local_9c = iVar5;
          iVar3 = iVar5 + 1;
        }
        iVar8 = local_9c * 4;
        iVar5 = local_9c;
LAB_08105347:
        local_bc = (int *)(iVar8 + (int)::::g_nSin);
        if (*local_bc != iVar4) {
          iVar5 = iVar5 + (uint)(iVar4 - *(int *)((int)::::g_nSin + iVar8 + 4) < *local_bc - iVar4);
        }
        if ((iVar6 < 0) || (iVar5 == 0)) {
          iVar6 = (iVar5 << 6) >> 6;
        }
        else {
          iVar6 = (0x40 - iVar5) * 0x40 >> 6;
        }
      }
      local_54.eLauncherType = SKILL_SLT_Npc;
      local_54.nLauncher = nLauncher;
      local_54.nTargetId = local_78;
      iVar8 = nSrcPX;
      iVar3 = nSrcPY;
    }
    else {
      if (eLauncherType != SKILL_SLT_Missle) goto switchD_08103a8c_caseD_4;
                    /* Unresolved local var: KMissle * pMissle@[???] */
      if (::::Missle[nLauncher].super_KMissleDataStruct.m_dwLauncherId !=
          ::::Npc[::::Missle[nLauncher].super_KMissleDataStruct.m_nLauncher].m_dwID) {
        return 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + ::::Missle[nLauncher].super_KMissleDataStruct.m_nSubWorldId,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nRegionId,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapX,
                         ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapY,0x4000,0x4000,
                         &nRefPX,&nRefPY);
      local_54.nLauncher = pKVar2[nLauncher].super_KMissleDataStruct.m_nLauncher;
      local_54.eParentType = SKILL_SLT_Missle;
      local_54.nParent = nLauncher;
      local_54.nTargetId = pKVar2[nLauncher].super_KMissleDataStruct.m_nFollowNpcIdx;
      iVar6 = pKVar2[nLauncher].super_KMissleDataStruct.m_nDir;
      iVar8 = nRefPX;
      iVar3 = nRefPY;
    }
    CastSpread(this,&local_54,iVar6,iVar8,iVar3);
    goto switchD_08103a8c_caseD_4;
  case SKILL_MF_Circle:
    if (nParam1 == -2) {
      return 0;
    }
    if (eLauncherType != SKILL_SLT_Npc) {
      if (eLauncherType == SKILL_SLT_Missle) {
                    /* Unresolved local var: KMissle * pMissle@[???] */
        if (::::Missle[nLauncher].super_KMissleDataStruct.m_dwLauncherId !=
            ::::Npc[::::Missle[nLauncher].super_KMissleDataStruct.m_nLauncher].m_dwID) {
          return 0;
        }
        KSubWorld::Map2Mps(::::SubWorld +
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nSubWorldId,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nRegionId,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapX,
                           ::::Missle[nLauncher].super_KMissleDataStruct.m_nCurrentMapY,0x4000,
                           0x4000,&nRefPX,&nRefPY);
        local_54.nLauncher = pKVar2[nLauncher].super_KMissleDataStruct.m_nLauncher;
        local_54.eParentType = SKILL_SLT_Missle;
        local_54.nParent = nLauncher;
        local_54.nTargetId = pKVar2[nLauncher].super_KMissleDataStruct.m_nFollowNpcIdx;
        CastCircle(this,&local_54,pKVar2[nLauncher].super_KMissleDataStruct.m_nDir,nRefPX,nRefPY);
      }
      goto switchD_08103a8c_caseD_4;
    }
                    /* Unresolved local var: int nRegionId@[???]
                       Unresolved local var: int nDesMapX@[???]
                       Unresolved local var: int nDesMapY@[???]
                       Unresolved local var: int nTargetId@[???] */
    if (nParam1 == -1) {
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                         ::::Npc[nParam2].m_RegionIndex,::::Npc[nParam2].m_MapX,
                         ::::Npc[nParam2].m_MapY,0x4000,0x4000,&local_1c,&nDesPY);
      local_74 = nParam2;
    }
    else {
      local_74 = -1;
      local_1c = (nParam1 / 0x20) * 0x20 + 0x10;
      nDesPY = (nParam2 / 0x20) * 0x20 + 0x10;
    }
    if ((local_1c < 0) || (nDesPY < 0)) {
      printf(::::L_SkillList_1);
      local_1c = 0;
      nDesPY = 0;
    }
    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                       ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                       ::::Npc[nLauncher].m_MapY,0x4000,0x4000,&nSrcPX,&nSrcPY);
    iVar8 = nDesPY - nSrcPY;
    iVar6 = local_1c - nSrcPX;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
    if (iVar6 == 0 && iVar8 == 0) {
LAB_08104248:
      iVar6 = -1;
    }
    else {
      dVar1 = (double)(iVar8 * iVar8 + iVar6 * iVar6);
      dVar9 = SQRT(dVar1);
      if (NAN(dVar9)) {
        dVar9 = sqrt(dVar1);
      }
      if ((int)ROUND(dVar9) == 0) goto LAB_08104248;
                    /* Unresolved local var: int i@[???] */
      iVar4 = (iVar8 * 0x400) / (int)ROUND(dVar9);
      local_a0 = -1;
      iVar8 = 0;
      iVar3 = 0;
      while (iVar5 = iVar3, iVar4 <= ::::g_nSin[iVar5]) {
        if (iVar5 + 1 == 0x20) goto LAB_08104d04;
        iVar8 = iVar8 + 4;
        local_a0 = iVar5;
        iVar3 = iVar5 + 1;
      }
      iVar8 = local_a0 * 4;
      iVar5 = local_a0;
LAB_08104d04:
      local_c4 = (int *)(iVar8 + (int)::::g_nSin);
      if (*local_c4 != iVar4) {
        iVar5 = iVar5 + (uint)(iVar4 - *(int *)((int)::::g_nSin + iVar8 + 4) < *local_c4 - iVar4);
      }
      if ((iVar6 < 0) || (iVar5 == 0)) {
        iVar6 = (iVar5 << 6) >> 6;
      }
      else {
        iVar6 = (0x40 - iVar5) * 0x40 >> 6;
      }
    }
    local_54.eLauncherType = SKILL_SLT_Npc;
    local_54.nTargetId = local_74;
    local_54.nLauncher = nLauncher;
    if ((this->super_SSkillTableData).m_nValue1 == 0) {
      iVar8 = nSrcPX;
      iVar3 = nSrcPY;
    }
    else {
      iVar8 = local_1c;
      iVar3 = nDesPY;
    }
    CastCircle(this,&local_54,iVar6,iVar8,iVar3);
  default:
    goto switchD_08103a8c_caseD_4;
  case SKILL_MF_Zone:
    if (nParam1 == -2) {
      return 0;
    }
    if (eLauncherType == SKILL_SLT_Npc) {
                    /* Unresolved local var: int nRegionId@[???]
                       Unresolved local var: int nDesMapX@[???]
                       Unresolved local var: int nDesMapY@[???]
                       Unresolved local var: int nTargetId@[???] */
      if (nParam1 == -1) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                           ::::Npc[nParam2].m_RegionIndex,::::Npc[nParam2].m_MapX,
                           ::::Npc[nParam2].m_MapY,0x4000,0x4000,&local_1c,&nDesPY);
        local_6c = nParam2;
      }
      else {
        local_6c = -1;
        local_1c = (nParam1 / 0x20) * 0x20 + 0x10;
        nDesPY = (nParam2 / 0x20) * 0x20 + 0x10;
      }
      if ((local_1c < 0) || (nDesPY < 0)) {
        printf(::::L_SkillList_1);
        local_1c = 0;
        nDesPY = 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                         ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                         ::::Npc[nLauncher].m_MapY,0x4000,0x4000,&nSrcPX,&nSrcPY);
      iVar8 = nDesPY - nSrcPY;
      iVar6 = local_1c - nSrcPX;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
      if (iVar6 == 0 && iVar8 == 0) {
LAB_08103dfb:
        iVar6 = -1;
      }
      else {
        dVar1 = (double)(iVar8 * iVar8 + iVar6 * iVar6);
        dVar9 = SQRT(dVar1);
        if (NAN(dVar9)) {
          dVar9 = sqrt(dVar1);
        }
        if ((int)ROUND(dVar9) == 0) goto LAB_08103dfb;
                    /* Unresolved local var: int i@[???] */
        iVar4 = (iVar8 * 0x400) / (int)ROUND(dVar9);
        local_ac = -1;
        iVar8 = 0;
        iVar3 = 0;
        while (iVar5 = iVar3, iVar4 <= ::::g_nSin[iVar5]) {
          if (iVar5 + 1 == 0x20) goto LAB_08104f57;
          iVar8 = iVar8 + 4;
          local_ac = iVar5;
          iVar3 = iVar5 + 1;
        }
        iVar8 = local_ac * 4;
        iVar5 = local_ac;
LAB_08104f57:
        local_d0 = (int *)(iVar8 + (int)::::g_nSin);
        if (*local_d0 != iVar4) {
          iVar5 = iVar5 + (uint)(iVar4 - *(int *)((int)::::g_nSin + iVar8 + 4) < *local_d0 - iVar4);
        }
        if ((iVar6 < 0) || (iVar5 == 0)) {
          iVar6 = (iVar5 << 6) >> 6;
        }
        else {
          iVar6 = (0x40 - iVar5) * 0x40 >> 6;
        }
      }
      local_54.eLauncherType = SKILL_SLT_Npc;
      local_54.nLauncher = nLauncher;
      local_54.nTargetId = local_6c;
      iVar8 = nSrcPX;
      iVar3 = nSrcPY;
    }
    else {
LAB_081040d6:
      if (eLauncherType != SKILL_SLT_Missle) goto switchD_08103a8c_caseD_4;
      pKVar7 = ::::Missle + nLauncher;
      if ((pKVar7->super_KMissleDataStruct).m_dwLauncherId !=
          ::::Npc[(pKVar7->super_KMissleDataStruct).m_nLauncher].m_dwID) {
        return 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + (pKVar7->super_KMissleDataStruct).m_nSubWorldId,
                         (pKVar7->super_KMissleDataStruct).m_nRegionId,
                         (pKVar7->super_KMissleDataStruct).m_nCurrentMapX,
                         (pKVar7->super_KMissleDataStruct).m_nCurrentMapY,0x4000,0x4000,&nRefPX,
                         &nRefPY);
      local_54.nLauncher = (pKVar7->super_KMissleDataStruct).m_nLauncher;
LAB_08103c20:
      local_54.nParent = nLauncher;
                    /* Unresolved local var: KMissle * pMissle@[???] */
      local_54.nTargetId = pKVar2[nLauncher].super_KMissleDataStruct.m_nFollowNpcIdx;
      local_54.eParentType = SKILL_SLT_Missle;
      iVar6 = pKVar2[nLauncher].super_KMissleDataStruct.m_nDir;
      iVar8 = nRefPX;
      iVar3 = nRefPY;
    }
    break;
  case SKILL_MF_AtTarget:
    if (nParam1 == -2) {
      return 0;
    }
    if (eLauncherType != SKILL_SLT_Npc) goto LAB_081040d6;
                    /* Unresolved local var: int nRegionId@[???]
                       Unresolved local var: int nDesMapX@[???]
                       Unresolved local var: int nDesMapY@[???]
                       Unresolved local var: int nTargetId@[???] */
    if (nParam1 == -1) {
      KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                         ::::Npc[nParam2].m_RegionIndex,::::Npc[nParam2].m_MapX,
                         ::::Npc[nParam2].m_MapY,0x4000,0x4000,&local_1c,&nDesPY);
      local_70 = nParam2;
    }
    else {
      local_70 = -1;
      local_1c = (nParam1 / 0x20) * 0x20 + 0x10;
      nDesPY = (nParam2 / 0x20) * 0x20 + 0x10;
    }
    if ((local_1c < 0) || (nDesPY < 0)) {
      printf(::::L_SkillList_1);
      local_1c = 0;
      nDesPY = 0;
    }
    iVar6 = local_1c - nSrcPX;
    iVar8 = nDesPY - nSrcPY;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
    if (iVar6 == 0 && iVar8 == 0) {
LAB_08103ce0:
      iVar6 = -1;
    }
    else {
      dVar1 = (double)(iVar8 * iVar8 + iVar6 * iVar6);
      dVar9 = SQRT(dVar1);
      if (NAN(dVar9)) {
        dVar9 = sqrt(dVar1);
      }
      if ((int)ROUND(dVar9) == 0) goto LAB_08103ce0;
      iVar3 = (iVar8 * 0x400) / (int)ROUND(dVar9);
                    /* Unresolved local var: int i@[???] */
      local_a4 = -1;
      local_b0 = 0;
      iVar8 = 0;
      while (iVar4 = iVar8, iVar3 <= ::::g_nSin[iVar4]) {
        if (iVar4 + 1 == 0x20) goto LAB_08104beb;
        local_b0 = local_b0 + 4;
        local_a4 = iVar4;
        iVar8 = iVar4 + 1;
      }
      local_b0 = local_a4 * 4;
      iVar4 = local_a4;
LAB_08104beb:
      local_c8 = (int *)((int)::::g_nSin + local_b0);
      if (*local_c8 != iVar3) {
        iVar4 = iVar4 + (uint)(iVar3 - *(int *)((int)::::g_nSin + local_b0 + 4) < *local_c8 - iVar3)
        ;
      }
      if ((iVar6 < 0) || (iVar4 == 0)) {
        iVar6 = (iVar4 << 6) >> 6;
      }
      else {
        iVar6 = (0x40 - iVar4) * 0x40 >> 6;
      }
    }
    local_54.eLauncherType = SKILL_SLT_Npc;
    local_54.nLauncher = nLauncher;
    local_54.nTargetId = local_70;
    iVar8 = local_1c;
    iVar3 = nDesPY;
    break;
  case SKILL_MF_AtFirer:
    if (nParam1 == -2) {
      return 0;
    }
    if (eLauncherType != SKILL_SLT_Npc) {
      if (eLauncherType != SKILL_SLT_Missle) goto switchD_08103a8c_caseD_4;
                    /* Unresolved local var: KMissle * pMissle@[???] */
      pKVar7 = ::::Missle + nLauncher;
      if ((pKVar7->super_KMissleDataStruct).m_dwLauncherId !=
          ::::Npc[(pKVar7->super_KMissleDataStruct).m_nLauncher].m_dwID) {
        return 0;
      }
      KSubWorld::Map2Mps(::::SubWorld + (pKVar7->super_KMissleDataStruct).m_nSubWorldId,
                         (pKVar7->super_KMissleDataStruct).m_nRegionId,
                         (pKVar7->super_KMissleDataStruct).m_nCurrentMapX,
                         (pKVar7->super_KMissleDataStruct).m_nCurrentMapY,0x4000,0x4000,&nRefPX,
                         &nRefPY);
      local_54.nLauncher = (pKVar7->super_KMissleDataStruct).m_nLauncher;
      goto LAB_08103c20;
    }
    KSubWorld::Map2Mps(::::SubWorld + ::::Npc[nLauncher].m_SubWorldIndex,
                       ::::Npc[nLauncher].m_RegionIndex,::::Npc[nLauncher].m_MapX,
                       ::::Npc[nLauncher].m_MapY,0x4000,0x4000,&nSrcPX,&nSrcPY);
    iVar8 = nDesPY - nSrcPY;
    iVar6 = local_1c - nSrcPX;
                    /* Unresolved local var: int nRet@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: int nD1@[???]
                       Unresolved local var: int nD2@[???] */
    if (iVar6 == 0 && iVar8 == 0) {
LAB_08104428:
      iVar6 = -1;
    }
    else {
      dVar1 = (double)(iVar8 * iVar8 + iVar6 * iVar6);
      dVar9 = SQRT(dVar1);
      if (NAN(dVar9)) {
        dVar9 = sqrt(dVar1);
      }
      if ((int)ROUND(dVar9) == 0) goto LAB_08104428;
                    /* Unresolved local var: int i@[???] */
      iVar4 = (iVar8 * 0x400) / (int)ROUND(dVar9);
      local_a8 = -1;
      iVar8 = 0;
      iVar3 = 0;
      while (iVar5 = iVar3, iVar4 <= ::::g_nSin[iVar5]) {
        if (iVar5 + 1 == 0x20) goto LAB_08104e31;
        iVar8 = iVar8 + 4;
        local_a8 = iVar5;
        iVar3 = iVar5 + 1;
      }
      iVar8 = local_a8 * 4;
      iVar5 = local_a8;
LAB_08104e31:
      local_cc = (int *)(iVar8 + (int)::::g_nSin);
      if (*local_cc != iVar4) {
        iVar5 = iVar5 + (uint)(iVar4 - *(int *)((int)::::g_nSin + iVar8 + 4) < *local_cc - iVar4);
      }
      if ((iVar6 < 0) || (iVar5 == 0)) {
        iVar6 = (iVar5 << 6) >> 6;
      }
      else {
        iVar6 = (0x40 - iVar5) * 0x40 >> 6;
      }
    }
    local_54.eLauncherType = SKILL_SLT_Npc;
    local_54.nTargetId = -1;
    local_54.nLauncher = nLauncher;
    iVar8 = nSrcPX;
    iVar3 = nSrcPY;
  }
  CastZone(this,&local_54,iVar6,iVar8,iVar3);
switchD_08103a8c_caseD_4:
  OnStartEvent(this,nLauncher,nParam1,nParam2);
  return 1;
}

// ============================================================================
// KSkill::OnMissleEvent
// Address : 0x081057e0  |  Size: 760 bytes
// Symbol  : _ZNK6KSkill13OnMissleEventEtP7KMissle
// ============================================================================
/* DWARF original prototype: BOOL OnMissleEvent(KSkill * this, ushort usEvent, KMissle * pMissle) */

BOOL __thiscall KSkill::OnMissleEvent(KSkill *this,ushort usEvent,KMissle *pMissle)

{
  int nLauncher;
  int iVar1;
  BOOL BVar2;
  KNpc *pKVar3;
  ulong local_30;
  ulong local_2c;
  KSkill *local_28;
  uint local_24;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: int nLauncherIdx@[???]
                       Unresolved local var: int nEventSkillLevel@[???]
                       Unresolved local var: int nEventSkillId@[???]
                       Unresolved local var: int nDesPX@[???]
                       Unresolved local var: int nDesPY@[???]
                       Unresolved local var: KSkill * pOrdinSkill@[???]
                       Unresolved local var: BOOL bRetCode@[???] */
  if (pMissle == (KMissle *)0x0) {
    return 0;
  }
  iVar1 = (pMissle->super_KMissleDataStruct).m_nMissleId;
  nLauncher = (pMissle->super_KMissleDataStruct).m_nLauncher;
  if (iVar1 < 1) {
    return 0;
  }
  if (::::g_GlobalSetting.m_nMaxMissleCount <= iVar1) {
    return 0;
  }
  if (nLauncher < 1) {
    return 0;
  }
  if (::::g_GlobalSetting.m_nMaxNpcCount <= nLauncher) {
    return 0;
  }
  pKVar3 = ::::Npc + nLauncher;
  if (pKVar3->m_Index < 1) {
    return 0;
  }
  if ((pMissle->super_KMissleDataStruct).m_dwLauncherId != pKVar3->m_dwID) {
    return 0;
  }
  if (pKVar3->m_SubWorldIndex != (pMissle->super_KMissleDataStruct).m_nSubWorldId) {
    return 0;
  }
  if (pKVar3->m_RegionIndex < 0) {
    return 0;
  }
  local_30 = (this->super_SSkillTableData).m_nEventSkillLevel;
  if (local_30 == 0xffffffff) {
    local_30 = this->m_ulLevel;
  }
  if ((int)local_30 < 1) {
    return 0;
  }
  if (usEvent == 2) {
    if ((this->super_SSkillTableData).m_bFlyingEvent == 0) {
      return 0;
    }
    local_2c = (this->super_SSkillTableData).m_nFlySkillId;
  }
  else {
    if (usEvent < 3) {
      if (usEvent != 1) {
        return 0;
      }
      local_2c = 0;
      local_24 = 0xffffffff;
      goto LAB_081058b0;
    }
    if (usEvent != 3) {
      if (usEvent != 4) {
        return 0;
      }
      if ((this->super_SSkillTableData).m_bVanishedEvent == 0) {
        return 0;
      }
      local_2c = (this->super_SSkillTableData).m_nVanishedSkillId;
      if ((int)local_2c < 1) {
        return 0;
      }
      local_24 = local_2c - 1;
      goto LAB_081058b0;
    }
    if ((this->super_SSkillTableData).m_bCollideEvent == 0) {
      return 0;
    }
    local_2c = (this->super_SSkillTableData).m_nCollideSkillId;
  }
  if ((int)local_2c < 1) {
    return 0;
  }
  local_24 = local_2c - 1;
LAB_081058b0:
  local_14 = 0;
  local_18 = 0;
  if ((this->super_SSkillTableData).m_bByMissle == 0) {
    KSubWorld::Map2Mps(::::SubWorld + pKVar3->m_SubWorldIndex,pKVar3->m_RegionIndex,pKVar3->m_MapX,
                       pKVar3->m_MapY,pKVar3->m_OffX,pKVar3->m_OffY,&local_14,&local_18);
  }
  else {
    KMissle::GetMpsPos(pMissle,&local_14,&local_18);
  }
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if (((local_24 < 1999) && ((int)local_30 < 0x40)) &&
     ((local_28 = *(KSkill **)
                   (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                   (local_2c * 0x40 + local_30) * 4 + 0xc), local_28 != (KSkill *)0x0 ||
      (local_28 = KSkillManager::InstanceSkill(&::::g_SkillManager,local_2c,local_30),
      local_28 != (KSkill *)0x0)))) {
    if ((this->super_SSkillTableData).m_bByMissle == 0) {
      iVar1 = (*(local_28->super_ISkill)._vptr_ISkill[4])(local_28);
      if (iVar1 == 0) {
        BVar2 = CastMissles(local_28,nLauncher,local_14,local_18,0,SKILL_SLT_Npc);
        return BVar2;
      }
    }
    else {
      iVar1 = (*(local_28->super_ISkill)._vptr_ISkill[4])(local_28);
      if (iVar1 == 0) {
        BVar2 = CastMissles(local_28,(pMissle->super_KMissleDataStruct).m_nMissleId,local_14,
                            local_18,0,SKILL_SLT_Missle);
        return BVar2;
      }
    }
  }
  return 0;
}

// ============================================================================
// KSkill::Collidsion
// Address : 0x08105ae0  |  Size: 34 bytes
// Symbol  : _ZNK6KSkill10CollidsionEP7KMissle
// ============================================================================
/* DWARF original prototype: void Collidsion(KSkill * this, KMissle * pMissle) */

void __thiscall KSkill::Collidsion(KSkill *this,KMissle *pMissle)

{
  OnMissleEvent(this,3,pMissle);
  return;
}

// ============================================================================
// KSkill::FlyEvent
// Address : 0x08105b10  |  Size: 34 bytes
// Symbol  : _ZNK6KSkill8FlyEventEP7KMissle
// ============================================================================
/* DWARF original prototype: void FlyEvent(KSkill * this, KMissle * pMissle) */

void __thiscall KSkill::FlyEvent(KSkill *this,KMissle *pMissle)

{
  OnMissleEvent(this,2,pMissle);
  return;
}

// ============================================================================
// KSkill::Vanish
// Address : 0x08105b40  |  Size: 34 bytes
// Symbol  : _ZNK6KSkill6VanishEP7KMissle
// ============================================================================
/* DWARF original prototype: void Vanish(KSkill * this, KMissle * pMissle) */

void __thiscall KSkill::Vanish(KSkill *this,KMissle *pMissle)

{
  OnMissleEvent(this,4,pMissle);
  return;
}

// ============================================================================
// KSkill::Cast
// Address : 0x08105b70  |  Size: 576 bytes
// Symbol  : _ZNK6KSkill4CastEiiii18eSkillLauncherTypei
// ============================================================================
/* DWARF original prototype: BOOL Cast(KSkill * this, int nLauncher, int nParam1, int nParam2, int
   nWaitTime, eSkillLauncherType eLauncherType, BOOL bForce) */

BOOL __thiscall
KSkill::Cast(KSkill *this,int nLauncher,int nParam1,int nParam2,int nWaitTime,
            eSkillLauncherType eLauncherType,BOOL bForce)

{
  if (nLauncher < 0) {
    g_DebugLog(::::L_SkillList_2);
    return 0;
  }
  if (eLauncherType == SKILL_SLT_Npc) {
    if (::::g_GlobalSetting.m_nMaxNpcCount <= nLauncher) {
      return 0;
    }
    if (nParam1 == -1) {
      if (::::g_GlobalSetting.m_nMaxNpcCount <= nParam2) {
        return 0;
      }
      if (::::Npc[nParam2].m_Index < 1) {
        return 0;
      }
      if (::::Npc[nLauncher].m_SubWorldIndex != ::::Npc[nParam2].m_SubWorldIndex) {
        return 0;
      }
    }
    else {
LAB_08105ba9:
      if (-1 < nParam1) goto LAB_08105bb1;
    }
  }
  else {
    if (eLauncherType != SKILL_SLT_Missle) {
      return 0;
    }
    if (::::g_GlobalSetting.m_nMaxMissleCount <= nLauncher) {
      return 0;
    }
    if (::::Missle[nLauncher].super_KMissleDataStruct.m_nMissleId < 0) {
      return 0;
    }
    if (nParam1 != -1) goto LAB_08105ba9;
    if (::::g_GlobalSetting.m_nMaxNpcCount <= nParam2) {
      return 0;
    }
    if (::::Npc[nParam2].m_Index < 1) {
      return 0;
    }
    if (::::Missle[nLauncher].super_KMissleDataStruct.m_nSubWorldId !=
        ::::Npc[nParam2].m_SubWorldIndex) {
      return 0;
    }
  }
  if (nParam2 < 0) {
    return 0;
  }
LAB_08105bb1:
  if (nWaitTime < 0) {
    g_DebugLog(::::L_SkillList_3);
    nWaitTime = 0;
  }
  switch((this->super_SSkillTableData).m_eSkillStyle) {
  case SKILL_SS_Missles:
    CastMissles(this,nLauncher,nParam1,nParam2,nWaitTime,eLauncherType);
    break;
  case SKILL_SS_InitiativeNpcState:
    CastInitiativeSkill(this,nLauncher,nParam1,nParam2,nWaitTime,bForce,0,0,0,0);
    return 1;
  case SKILL_SS_PassivityNpcState:
    CastPassivitySkill(this,nLauncher,nParam1,nParam2,nWaitTime,bForce);
    return 1;
  case SKILL_SS_CreateNpc:
    CastCreateNpc(this,nLauncher,nParam1,nParam2);
    return 1;
  case SKILL_SS_InstantMissle:
    CastInstantMissle(this,nLauncher,nParam1,nParam2,bForce);
  }
  return 1;
}

// ============================================================================
// KSkill::CastChildSkill
// Address : 0x08105db0  |  Size: 335 bytes
// Symbol  : _ZNK6KSkill14CastChildSkillEP16TOrdinSkillParamiii
// ============================================================================
/* DWARF original prototype: int CastChildSkill(KSkill * this, anon_struct.dwarf_72e4e9 *
   pSkillParam, int nParam1, int nParam2, int nIndex) */

int __thiscall
KSkill::CastChildSkill
          (KSkill *this,anon_struct_dwarf_72e4e9 *pSkillParam,int nParam1,int nParam2,int nIndex)

{
  ulong ulSkillID;
  eSkillLauncherType eVar1;
  uint uVar2;
  int iVar3;
  ulong ulSkillLevel;
  KSkill *local_18;
  
                    /* Unresolved local var: int nSkillLevel@[???]
                       Unresolved local var: KSkill * pSkill@[???]
                       Unresolved local var: BOOL bOK@[???] */
  ulSkillLevel = (this->super_SSkillTableData).m_nChildSkillLevel;
  if (ulSkillLevel == 0xffffffff) {
    ulSkillLevel = this->m_ulLevel;
  }
  ulSkillID = (this->super_SSkillTableData).m_nChildSkillId;
                    /* Unresolved local var: KSkill * pSkill@[???] */
  if (((((int)ulSkillID < 1) || ((int)ulSkillLevel < 1)) || (0x7ce < ulSkillID - 1)) ||
     ((0x3f < (int)ulSkillLevel ||
      ((local_18 = *(KSkill **)
                    (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                    (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc), local_18 == (KSkill *)0x0 &&
       (local_18 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
       local_18 == (KSkill *)0x0)))))) {
    uVar2 = 0;
  }
  else {
    if (pSkillParam->nParent == 0) {
      iVar3 = pSkillParam->nWaitTime;
      eVar1 = pSkillParam->eLauncherType;
      uVar2 = GetMissleGenerateTime(this,nIndex);
      iVar3 = Cast(local_18,pSkillParam->nLauncher,nParam1,nParam2,uVar2 + iVar3,eVar1,0);
    }
    else {
      iVar3 = pSkillParam->nWaitTime;
      eVar1 = pSkillParam->eParentType;
      uVar2 = GetMissleGenerateTime(this,nIndex);
      iVar3 = Cast(local_18,pSkillParam->nParent,nParam1,nParam2,uVar2 + iVar3,eVar1,0);
    }
    uVar2 = (uint)(iVar3 != 0);
  }
  return uVar2;
}

// ============================================================================
// KSkill::CastSpread
// Address : 0x08105f00  |  Size: 1411 bytes
// Symbol  : _ZNK6KSkill10CastSpreadEP16TOrdinSkillParamiii
// ============================================================================
/* DWARF original prototype: int CastSpread(KSkill * this, anon_struct.dwarf_72e4e9 * pSkillParam,
   int nDir, int nRefPX, int nRefPY) */

int __thiscall
KSkill::CastSpread(KSkill *this,anon_struct_dwarf_72e4e9 *pSkillParam,int nDir,int nRefPX,int nRefPY
                  )

{
  int *piVar1;
  int nLauncher_00;
  int iVar2;
  int iVar3;
  KMissleMagicAttribsLink *pKVar4;
  double __x;
  KMissle *pKVar5;
  KMissle *pKVar6;
  KNpc *pKVar7;
  KSubWorld *pKVar8;
  KMissleMagicAttribsData *pKVar9;
  INT IVar10;
  INT IVar11;
  int nMissleIndex;
  uint uVar12;
  int iVar13;
  int iVar14;
  double dVar15;
  int local_64;
  int nLauncher;
  int local_54;
  int local_50;
  int local_4c;
  int local_3c;
  int local_38;
  int local_34;
  int local_30;
  int local_2c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: eSkillLauncherType eLauncherType@[???]
                       Unresolved local var: int nDesSubMapX@[???]
                       Unresolved local var: int nDesSubMapY@[???]
                       Unresolved local var: int nFirstStep@[???]
                       Unresolved local var: int nCurMSRadius@[???]
                       Unresolved local var: int nCurSubDir@[???]
                       Unresolved local var: int nCastMissleNum@[???]
                       Unresolved local var: KMissleMagicAttribsData * pNewMagicAttribsData@[???]
                       Unresolved local var: int nDesSubX@[???]
                       Unresolved local var: int nDesSubY@[???]
                       Unresolved local var: int nXFactor@[???]
                       Unresolved local var: int nYFactor@[???]
                       Unresolved local var: int nTargetId@[???] */
  nLauncher_00 = pSkillParam->nLauncher;
  if (pSkillParam->eLauncherType == SKILL_SLT_Npc) {
    iVar2 = (this->super_SSkillTableData).m_nValue2;
    local_54 = (this->super_SSkillTableData).m_nChildSkillNum;
    pKVar9 = CreateMissleMagicAttribsData(this,nLauncher_00);
    local_3c = 0;
    local_38 = 0;
    local_64 = pSkillParam->nTargetId;
    if (0 < local_64) {
                    /* Unresolved local var: int nTargetId@[???]
                       Unresolved local var: int nDistance@[???]
                       Unresolved local var: int nDesX@[???]
                       Unresolved local var: int nDesY@[???] */
      if ((0 < ::::Npc[local_64].m_Index) && (-1 < ::::Npc[local_64].m_SubWorldIndex)) {
        KSubWorld::Map2Mps(::::SubWorld + ::::Npc[local_64].m_SubWorldIndex,
                           ::::Npc[local_64].m_RegionIndex,::::Npc[local_64].m_MapX,
                           ::::Npc[local_64].m_MapY,0x4000,0x4000,&local_14,&local_18);
      }
      __x = (double)((local_18 - nRefPY) * (local_18 - nRefPY) +
                    (local_14 - nRefPX) * (local_14 - nRefPX));
      dVar15 = SQRT(__x);
      if (NAN(dVar15)) {
        dVar15 = sqrt(__x);
      }
      local_38 = (int)ROUND(dVar15);
      if (local_38 == 0) {
        local_3c = g_InternalDirSinCos(::::g_nCos,nDir,0x40);
        local_38 = g_InternalDirSinCos(::::g_nSin,nDir,0x40);
      }
      else {
        local_3c = ((local_14 - nRefPX) * 0x400) / local_38;
        local_38 = ((local_18 - nRefPY) * 0x400) / local_38;
      }
      if (((local_3c * iVar2 >> 10) + nRefPX < 0) || ((local_38 * iVar2 >> 10) + nRefPY < 0))
      goto LAB_08105f1b;
      local_64 = pSkillParam->nTargetId;
    }
                    /* Unresolved local var: int i@[???] */
    local_4c = 0;
    if (0 < (this->super_SSkillTableData).m_nChildSkillNum) {
      local_54 = local_54 / 2;
                    /* Unresolved local var: int nDSubDir@[???]
                       Unresolved local var: int nSinAB@[???]
                       Unresolved local var: int nCosAB@[???]
                       Unresolved local var: int nMissleIndex@[???]
                       Unresolved local var: int nSubWorldId@[???] */
      local_34 = 0;
      do {
        iVar13 = local_54 * (this->super_SSkillTableData).m_nValue1;
        local_50 = nDir - iVar13;
        if (local_50 < 0) {
          local_50 = local_50 + 0x40;
        }
        if (0x3f < local_50) {
          local_50 = local_50 + -0x40;
        }
        if (local_64 < 1) {
          local_30 = g_InternalDirSinCos(::::g_nSin,local_50,0x40);
          local_2c = g_InternalDirSinCos(::::g_nCos,local_50,0x40);
        }
        else {
          iVar14 = iVar13 + 0x30;
          if (0x3f < iVar14) {
            iVar14 = iVar13 + -0x10;
          }
          IVar10 = g_InternalDirSinCos(::::g_nCos,iVar14,0x40);
          IVar11 = g_InternalDirSinCos(::::g_nSin,iVar14,0x40);
          local_30 = IVar10 * local_38 - IVar11 * local_3c >> 10;
          IVar10 = g_InternalDirSinCos(::::g_nCos,iVar14,0x40);
          IVar11 = g_InternalDirSinCos(::::g_nSin,iVar14,0x40);
          local_2c = IVar11 * local_38 + IVar10 * local_3c >> 10;
        }
        iVar13 = (local_30 * iVar2 >> 10) + nRefPY;
        iVar14 = (local_2c * iVar2 >> 10) + nRefPX;
        if ((-1 < iVar14) && (-1 < iVar13)) {
          if ((this->super_SSkillTableData).m_bBaseSkill == 0) {
            iVar13 = CastChildSkill(this,pSkillParam,nRefPX,nRefPY,local_34);
            local_4c = local_4c + iVar13;
          }
          else {
            iVar3 = ::::Npc[nLauncher_00].m_SubWorldIndex;
            if (iVar3 < 0) break;
            nMissleIndex = KMissleSet::Add(&::::MissleSet,iVar3,iVar14,iVar13);
            pKVar5 = ::::Missle;
            if (nMissleIndex < 0) goto LAB_0810632a;
            ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nDir = local_50;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_nDirIndex = (local_50 << 6) >> 6;
            CreateMissle(this,nLauncher_00,(this->super_SSkillTableData).m_nChildSkillId,
                         nMissleIndex);
            pKVar5 = ::::Missle;
            ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nFollowNpcIdx = local_64;
            pKVar7 = ::::Npc;
            if (0 < pSkillParam->nTargetId) {
              pKVar5[nMissleIndex].super_KMissleDataStruct.m_dwFollowNpcID =
                   ::::Npc[pSkillParam->nTargetId].m_dwID;
            }
            pKVar8 = ::::SubWorld;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_nSubWorldId = iVar3;
            pKVar6 = ::::Missle;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_dwBornTime =
                 pKVar8[iVar3].m_dwCurrentTime;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_nLauncher = nLauncher_00;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_dwLauncherId =
                 pKVar7[nLauncher_00].m_dwID;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_nParentMissleIndex = pSkillParam->nParent
            ;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_nSkillId =
                 (this->super_SSkillTableData).m_dwId;
            iVar3 = pSkillParam->nWaitTime;
            uVar12 = GetMissleGenerateTime(this,local_34);
            pKVar6[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime = uVar12 + iVar3;
            piVar1 = &::::Missle[nMissleIndex].super_KMissleDataStruct.m_nLifeTime;
            *piVar1 = *piVar1 + ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime;
            pKVar5 = ::::Missle;
            ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nYFactor = local_30;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_nXFactor = local_2c;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_nRefPY = iVar13;
            pKVar5[nMissleIndex].super_KMissleDataStruct.m_nRefPX = iVar14;
            pKVar5[nMissleIndex].m_pMagicAttribsData = pKVar9;
            if (pKVar9 != (KMissleMagicAttribsData *)0x0) {
              pKVar9->nRef = pKVar9->nRef + 1;
            }
            local_4c = local_4c + 1;
          }
          local_54 = local_54 + -1;
        }
LAB_0810632a:
        local_34 = local_34 + 1;
      } while (local_34 < (this->super_SSkillTableData).m_nChildSkillNum);
    }
    if ((pKVar9 != (KMissleMagicAttribsData *)0x0) && (pKVar9->nRef == 0)) {
                    /* Unresolved local var: void anon_var_0@[???] */
      pKVar4 = pKVar9->m_pMagicAttribsFirst;
      while (pKVar4 != (KMissleMagicAttribsLink *)0x0) {
        pKVar9->m_pMagicAttribsFirst = pKVar4->m_pNext;
        operator_delete__(pKVar4);
        pKVar4 = pKVar9->m_pMagicAttribsFirst;
      }
      operator_delete(pKVar9);
      return local_4c;
    }
  }
  else {
LAB_08105f1b:
    local_4c = 0;
  }
  return local_4c;
}

// ============================================================================
// KSkill::CastCircle
// Address : 0x08106490  |  Size: 956 bytes
// Symbol  : _ZNK6KSkill10CastCircleEP16TOrdinSkillParamiii
// ============================================================================
/* DWARF original prototype: int CastCircle(KSkill * this, anon_struct.dwarf_72e4e9 * pSkillParam,
   int nDir, int nRefPX, int nRefPY) */

int __thiscall
KSkill::CastCircle(KSkill *this,anon_struct_dwarf_72e4e9 *pSkillParam,int nDir,int nRefPX,int nRefPY
                  )

{
  int *piVar1;
  int nLauncher_00;
  int iVar2;
  int iVar3;
  int iVar4;
  eMissleMoveKind eVar5;
  KMissleMagicAttribsLink *pKVar6;
  KMissle *pKVar7;
  KMissle *pKVar8;
  KNpc *pKVar9;
  KSubWorld *pKVar10;
  KMissleMagicAttribsData *pKVar11;
  INT IVar12;
  INT IVar13;
  int iVar14;
  int nMissleIndex;
  uint uVar15;
  KMissle *pKVar16;
  int nParam2;
  int nLauncher;
  int nFirstStep;
  int local_24;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: eSkillLauncherType eLauncherType@[???]
                       Unresolved local var: int nDesSubX@[???]
                       Unresolved local var: int nDesSubY@[???]
                       Unresolved local var: int nCurSubDir@[???]
                       Unresolved local var: int nDirPerNum@[???]
                       Unresolved local var: int nCastMissleNum@[???]
                       Unresolved local var: KMissleMagicAttribsData * pNewMagicAttribsData@[???] */
  nLauncher_00 = pSkillParam->nLauncher;
  if (pSkillParam->eLauncherType == SKILL_SLT_Npc) {
    iVar2 = (this->super_SSkillTableData).m_nValue2;
    iVar3 = (this->super_SSkillTableData).m_nChildSkillNum;
    if (0 < iVar3) {
      pKVar11 = CreateMissleMagicAttribsData(this,nLauncher_00);
                    /* Unresolved local var: int i@[???] */
      local_24 = 0;
      if (0 < (this->super_SSkillTableData).m_nChildSkillNum) {
                    /* Unresolved local var: int nCurSubDir@[???]
                       Unresolved local var: int nSinAB@[???]
                       Unresolved local var: int nCosAB@[???]
                       Unresolved local var: int nMissleIndex@[???]
                       Unresolved local var: int nSubWorldId@[???] */
        local_1c = 0;
        local_14 = nDir;
        do {
          local_18 = local_14;
          if (local_14 < 0) {
            local_18 = local_14 + 0x40;
          }
          if (0x3f < local_18) {
            local_18 = local_18 + -0x40;
          }
          IVar12 = g_InternalDirSinCos(::::g_nSin,local_18,0x40);
          IVar13 = g_InternalDirSinCos(::::g_nCos,local_18,0x40);
          nParam2 = (IVar12 * iVar2 >> 10) + nRefPY;
          iVar14 = (IVar13 * iVar2 >> 10) + nRefPX;
          if ((-1 < iVar14) && (-1 < nParam2)) {
            if ((this->super_SSkillTableData).m_bBaseSkill == 0) {
              iVar14 = CastChildSkill(this,pSkillParam,iVar14,nParam2,local_1c);
              local_24 = local_24 + iVar14;
            }
            else {
              iVar4 = ::::Npc[nLauncher_00].m_SubWorldIndex;
              if (iVar4 < 0) break;
              nMissleIndex = KMissleSet::Add(&::::MissleSet,iVar4,iVar14,nParam2);
              pKVar16 = ::::Missle;
              if (-1 < nMissleIndex) {
                ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nDir = local_18;
                pKVar16[nMissleIndex].super_KMissleDataStruct.m_nDirIndex = (local_18 << 6) >> 6;
                CreateMissle(this,nLauncher_00,(this->super_SSkillTableData).m_nChildSkillId,
                             nMissleIndex);
                pKVar16 = ::::Missle;
                ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nFollowNpcIdx =
                     pSkillParam->nTargetId;
                pKVar9 = ::::Npc;
                if (0 < pSkillParam->nTargetId) {
                  pKVar16[nMissleIndex].super_KMissleDataStruct.m_dwFollowNpcID =
                       ::::Npc[pSkillParam->nTargetId].m_dwID;
                }
                pKVar10 = ::::SubWorld;
                pKVar16[nMissleIndex].super_KMissleDataStruct.m_nSubWorldId = iVar4;
                pKVar7 = ::::Missle;
                pKVar16[nMissleIndex].super_KMissleDataStruct.m_dwBornTime =
                     pKVar10[iVar4].m_dwCurrentTime;
                pKVar16[nMissleIndex].super_KMissleDataStruct.m_nLauncher = nLauncher_00;
                pKVar16[nMissleIndex].super_KMissleDataStruct.m_dwLauncherId =
                     pKVar9[nLauncher_00].m_dwID;
                pKVar16[nMissleIndex].super_KMissleDataStruct.m_nParentMissleIndex =
                     pSkillParam->nParent;
                pKVar16[nMissleIndex].super_KMissleDataStruct.m_nSkillId =
                     (this->super_SSkillTableData).m_dwId;
                iVar4 = pSkillParam->nWaitTime;
                uVar15 = GetMissleGenerateTime(this,local_1c);
                pKVar16 = ::::Missle;
                ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nRefPX = iVar14;
                pKVar8 = ::::Missle;
                pKVar7[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime = uVar15 + iVar4;
                piVar1 = &pKVar8[nMissleIndex].super_KMissleDataStruct.m_nLifeTime;
                *piVar1 = *piVar1 + pKVar8[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime;
                pKVar16[nMissleIndex].super_KMissleDataStruct.m_nRefPY = nParam2;
                eVar5 = pKVar8[nMissleIndex].super_KMissleDataStruct.m_eMoveKind;
                if ((((eVar5 == MISSLE_MMK_Line) || (eVar5 == MISSLE_MMK_RollBack)) ||
                    (eVar5 == MISSLE_MMK_Follow)) || (eVar5 == MISSLE_MMK_Parabola)) {
                  IVar12 = g_InternalDirSinCos(::::g_nCos,local_18,0x40);
                  pKVar8[nMissleIndex].super_KMissleDataStruct.m_nXFactor = IVar12;
                  pKVar7 = ::::Missle;
                  IVar12 = g_InternalDirSinCos(::::g_nSin,local_18,0x40);
                  pKVar16 = ::::Missle;
                  pKVar7[nMissleIndex].super_KMissleDataStruct.m_nYFactor = IVar12;
                }
                pKVar16[nMissleIndex].m_pMagicAttribsData = pKVar11;
                if (pKVar11 != (KMissleMagicAttribsData *)0x0) {
                  pKVar11->nRef = pKVar11->nRef + 1;
                }
                local_24 = local_24 + 1;
              }
            }
          }
          local_1c = local_1c + 1;
          local_14 = local_14 + (int)(0x40 / (longlong)iVar3);
        } while (local_1c < (this->super_SSkillTableData).m_nChildSkillNum);
      }
      if ((pKVar11 != (KMissleMagicAttribsData *)0x0) && (pKVar11->nRef == 0)) {
        while (pKVar6 = pKVar11->m_pMagicAttribsFirst, pKVar6 != (KMissleMagicAttribsLink *)0x0) {
                    /* Unresolved local var: void anon_var_0@[???] */
          pKVar11->m_pMagicAttribsFirst = pKVar6->m_pNext;
          operator_delete__(pKVar6);
        }
        operator_delete(pKVar11);
      }
      return local_24;
    }
  }
  return 0;
}

// ============================================================================
// KSkill::CastWall
// Address : 0x08106850  |  Size: 992 bytes
// Symbol  : _ZNK6KSkill8CastWallEP16TOrdinSkillParamiii
// ============================================================================
/* DWARF original prototype: int CastWall(KSkill * this, anon_struct.dwarf_72e4e9 * pSkillParam, int
   nDir, int nRefPX, int nRefPY) */

int __thiscall
KSkill::CastWall(KSkill *this,anon_struct_dwarf_72e4e9 *pSkillParam,int nDir,int nRefPX,int nRefPY)

{
  int *piVar1;
  int nLauncher_00;
  int iVar2;
  int iVar3;
  eMissleMoveKind eVar4;
  KMissleMagicAttribsLink *pKVar5;
  KMissle *pKVar6;
  KMissle *pKVar7;
  KNpc *pKVar8;
  KMissleMagicAttribsData *pKVar9;
  int nMissleIndex;
  uint uVar10;
  INT IVar11;
  int iVar12;
  int nPY;
  int nDir_00;
  KMissle *pKVar13;
  int iVar14;
  int nLauncher;
  int nCastMissleNum;
  int local_1c;
  int local_14;
  
                    /* Unresolved local var: eSkillLauncherType eLauncherType@[???]
                       Unresolved local var: int nDirIndex@[???]
                       Unresolved local var: int nDesSubX@[???]
                       Unresolved local var: int nDesSubY@[???]
                       Unresolved local var: int nMSDistanceEach@[???]
                       Unresolved local var: int nCurMSDistance@[???]
                       Unresolved local var: KMissleMagicAttribsData * pNewMagicAttribsData@[???] */
  nCastMissleNum = 0;
  nLauncher_00 = pSkillParam->nLauncher;
  if (pSkillParam->eLauncherType == SKILL_SLT_Npc) {
                    /* Unresolved local var: int nRet@[???] */
    iVar2 = (this->super_SSkillTableData).m_nValue1;
    nDir_00 = (nDir << 6) >> 6;
    iVar12 = (this->super_SSkillTableData).m_nChildSkillNum;
    pKVar9 = CreateMissleMagicAttribsData(this,nLauncher_00);
                    /* Unresolved local var: int i@[???] */
    nCastMissleNum = 0;
    if (0 < (this->super_SSkillTableData).m_nChildSkillNum) {
                    /* Unresolved local var: int nMissleIndex@[???]
                       Unresolved local var: int nSubWorldId@[???]
                       Unresolved local var: int nSameDir@[???] */
      local_14 = 0;
      local_1c = (-iVar2 * iVar12) / 2;
      do {
        IVar11 = g_InternalDirSinCos(::::g_nCos,nDir_00,0x40);
        iVar12 = (IVar11 * local_1c >> 10) + nRefPX;
        IVar11 = g_InternalDirSinCos(::::g_nSin,nDir_00,0x40);
        nPY = (IVar11 * local_1c >> 10) + nRefPY;
        if ((-1 < iVar12) && (-1 < nPY)) {
          if ((this->super_SSkillTableData).m_bBaseSkill == 0) {
            iVar12 = CastChildSkill(this,pSkillParam,iVar12,nPY,local_14);
            nCastMissleNum = nCastMissleNum + iVar12;
          }
          else {
            iVar3 = ::::Npc[nLauncher_00].m_SubWorldIndex;
            if (iVar3 < 0) break;
            nMissleIndex = KMissleSet::Add(&::::MissleSet,iVar3,iVar12,nPY);
            pKVar13 = ::::Missle;
            if (nMissleIndex < 0) goto LAB_08106a92;
            if ((short)(this->super_SSkillTableData).m_nValue2 == 0) {
              ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nDir = nDir;
              pKVar13[nMissleIndex].super_KMissleDataStruct.m_nDirIndex = nDir_00;
            }
            else {
                    /* Unresolved local var: int nDirTemp@[???] */
              iVar14 = nDir + -0x10;
              if (iVar14 < 0) {
                iVar14 = nDir + 0x30;
              }
              ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nDir = iVar14;
              pKVar13[nMissleIndex].super_KMissleDataStruct.m_nDirIndex = (iVar14 << 6) >> 6;
            }
            pKVar13[nMissleIndex].super_KMissleDataStruct.m_nSubWorldId = iVar3;
            CreateMissle(this,nLauncher_00,(this->super_SSkillTableData).m_nChildSkillId,
                         nMissleIndex);
            pKVar13 = ::::Missle;
            ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nFollowNpcIdx =
                 pSkillParam->nTargetId;
            pKVar8 = ::::Npc;
            if (0 < pSkillParam->nTargetId) {
              pKVar13[nMissleIndex].super_KMissleDataStruct.m_dwFollowNpcID =
                   ::::Npc[pSkillParam->nTargetId].m_dwID;
            }
            pKVar6 = ::::Missle;
            pKVar13[nMissleIndex].super_KMissleDataStruct.m_dwBornTime =
                 ::::SubWorld[iVar3].m_dwCurrentTime;
            pKVar13[nMissleIndex].super_KMissleDataStruct.m_nLauncher = nLauncher_00;
            pKVar13[nMissleIndex].super_KMissleDataStruct.m_dwLauncherId =
                 pKVar8[nLauncher_00].m_dwID;
            pKVar13[nMissleIndex].super_KMissleDataStruct.m_nParentMissleIndex =
                 pSkillParam->nParent;
            pKVar13[nMissleIndex].super_KMissleDataStruct.m_nSkillId =
                 (this->super_SSkillTableData).m_dwId;
            iVar3 = pSkillParam->nWaitTime;
            uVar10 = GetMissleGenerateTime(this,local_14);
            pKVar13 = ::::Missle;
            ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nRefPX = iVar12;
            pKVar7 = ::::Missle;
            pKVar6[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime = uVar10 + iVar3;
            piVar1 = &pKVar7[nMissleIndex].super_KMissleDataStruct.m_nLifeTime;
            *piVar1 = *piVar1 + pKVar7[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime;
            pKVar13[nMissleIndex].super_KMissleDataStruct.m_nRefPY = nPY;
            eVar4 = pKVar7[nMissleIndex].super_KMissleDataStruct.m_eMoveKind;
            if ((((eVar4 == MISSLE_MMK_Line) || (eVar4 == MISSLE_MMK_RollBack)) ||
                (eVar4 == MISSLE_MMK_Follow)) || (eVar4 == MISSLE_MMK_Parabola)) {
              IVar11 = g_InternalDirSinCos(::::g_nCos,
                                           pKVar7[nMissleIndex].super_KMissleDataStruct.m_nDir,0x40)
              ;
              pKVar7[nMissleIndex].super_KMissleDataStruct.m_nXFactor = IVar11;
              pKVar6 = ::::Missle;
              IVar11 = g_InternalDirSinCos(::::g_nSin,
                                           ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nDir,
                                           0x40);
              pKVar13 = ::::Missle;
              pKVar6[nMissleIndex].super_KMissleDataStruct.m_nYFactor = IVar11;
            }
            pKVar13[nMissleIndex].m_pMagicAttribsData = pKVar9;
            if (pKVar9 != (KMissleMagicAttribsData *)0x0) {
              pKVar9->nRef = pKVar9->nRef + 1;
            }
            nCastMissleNum = nCastMissleNum + 1;
          }
          local_1c = local_1c + iVar2;
        }
LAB_08106a92:
        local_14 = local_14 + 1;
      } while (local_14 < (this->super_SSkillTableData).m_nChildSkillNum);
    }
    if ((pKVar9 != (KMissleMagicAttribsData *)0x0) && (pKVar9->nRef == 0)) {
                    /* Unresolved local var: void anon_var_0@[???] */
      pKVar5 = pKVar9->m_pMagicAttribsFirst;
      while (pKVar5 != (KMissleMagicAttribsLink *)0x0) {
        pKVar9->m_pMagicAttribsFirst = pKVar5->m_pNext;
        operator_delete__(pKVar5);
        pKVar5 = pKVar9->m_pMagicAttribsFirst;
      }
      operator_delete(pKVar9);
      return nCastMissleNum;
    }
  }
  return nCastMissleNum;
}

// ============================================================================
// KSkill::CastExtractiveLineMissle
// Address : 0x08106c30  |  Size: 959 bytes
// Symbol  : _ZNK6KSkill24CastExtractiveLineMissleEP16TOrdinSkillParamiiiiiii
// ============================================================================
/* DWARF original prototype: int CastExtractiveLineMissle(KSkill * this, anon_struct.dwarf_72e4e9 *
   pSkillParam, int nDir, int nSrcX, int nSrcY, int nXOffset, int nYOffset, int nDesX, int nDesY) */

int __thiscall
KSkill::CastExtractiveLineMissle
          (KSkill *this,anon_struct_dwarf_72e4e9 *pSkillParam,int nDir,int nSrcX,int nSrcY,
          int nXOffset,int nYOffset,int nDesX,int nDesY)

{
  int *piVar1;
  int nSubWorldId;
  eMissleMoveKind eVar2;
  KMissleMagicAttribsLink *pKVar3;
  KNpc *pKVar4;
  KMissleMagicAttribsData *pKVar5;
  int nMissleIndex;
  uint uVar6;
  int iVar7;
  KMissle *pKVar8;
  double dVar9;
  double local_3c;
  double local_24;
  
                    /* Unresolved local var: int nLauncher@[???]
                       Unresolved local var: int nDirIndex@[???]
                       Unresolved local var: int nDesSubX@[???]
                       Unresolved local var: int nDesSubY@[???]
                       Unresolved local var: int nCastMissleNum@[???]
                       Unresolved local var: KMissleMagicAttribsData * pNewMagicAttribsData@[???] */
  iVar7 = pSkillParam->nLauncher;
  if (pSkillParam->eLauncherType != SKILL_SLT_Npc) {
    return 0;
  }
  pKVar5 = CreateMissleMagicAttribsData(this,iVar7);
  if ((this->super_SSkillTableData).m_bBaseSkill == 0) {
    iVar7 = CastChildSkill(this,pSkillParam,0,0,0);
  }
  else {
                    /* Unresolved local var: int nMissleIndex@[???]
                       Unresolved local var: int nSubWorldId@[???]
                       Unresolved local var: int nTempR@[???]
                       Unresolved local var: int nTempMapX@[???]
                       Unresolved local var: int nTempMapY@[???]
                       Unresolved local var: int nTempOffsetX@[???]
                       Unresolved local var: int nTempOffsetY@[???]
                       Unresolved local var: int nLength@[???] */
    nSubWorldId = ::::Npc[iVar7].m_SubWorldIndex;
    if ((-1 < nSubWorldId) &&
       (nMissleIndex = KMissleSet::Add(&::::MissleSet,nSubWorldId,nSrcX,nSrcY), pKVar8 = ::::Missle,
       -1 < nMissleIndex)) {
      ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nDir = nDir;
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nDirIndex = (nDir << 6) >> 6;
      CreateMissle(this,iVar7,(this->super_SSkillTableData).m_nChildSkillId,nMissleIndex);
      if (::::Missle[nMissleIndex].super_KMissleDataStruct.m_eMoveKind == MISSLE_MMK_Parabola) {
                    /* Unresolved local var: int nLength@[???]
                       Unresolved local var: int nTime@[???] */
        local_24 = (double)((nSrcY - nDesY) * (nSrcY - nDesY) + (nSrcX - nDesX) * (nSrcX - nDesX));
        local_3c = SQRT(local_24);
        if (NAN(local_3c)) {
          dVar9 = sqrt(local_24);
        }
        else {
          dVar9 = local_3c;
        }
        pKVar8 = ::::Missle;
        ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nHeightSpeed =
             (((int)ROUND(dVar9) / ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nSpeed + -1) *
             ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nZAcceleration) / 2;
      }
      else {
        local_24 = (double)((nSrcY - nDesY) * (nSrcY - nDesY) + (nSrcX - nDesX) * (nSrcX - nDesX));
        local_3c = SQRT(local_24);
        pKVar8 = ::::Missle;
      }
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nFollowNpcIdx = pSkillParam->nTargetId;
      pKVar4 = ::::Npc;
      if (0 < pSkillParam->nTargetId) {
        pKVar8[nMissleIndex].super_KMissleDataStruct.m_dwFollowNpcID =
             ::::Npc[pSkillParam->nTargetId].m_dwID;
      }
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_dwBornTime =
           ::::SubWorld[nSubWorldId].m_dwCurrentTime;
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nLauncher = iVar7;
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nSubWorldId = nSubWorldId;
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_dwLauncherId = pKVar4[iVar7].m_dwID;
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nParentMissleIndex = pSkillParam->nParent;
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nSkillId = (this->super_SSkillTableData).m_dwId
      ;
      pKVar8 = ::::Missle;
      iVar7 = pSkillParam->nWaitTime;
      uVar6 = GetMissleGenerateTime(this,0);
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime = uVar6 + iVar7;
      piVar1 = &::::Missle[nMissleIndex].super_KMissleDataStruct.m_nLifeTime;
      *piVar1 = *piVar1 + ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime;
      pKVar8 = ::::Missle;
      ::::Missle[nMissleIndex].super_KMissleDataStruct.m_byNeedReclaim = '\x01';
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nRefPX = nSrcX;
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nRefPY = nSrcY;
      if (NAN(local_3c)) {
        local_3c = sqrt(local_24);
      }
      pKVar8 = ::::Missle;
      iVar7 = ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nSpeed;
      if (iVar7 == 0) {
        return 0;
      }
      iVar7 = (int)ROUND(local_3c) / iVar7 +
              ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime;
      ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nFirstReclaimTime = iVar7;
      eVar2 = pKVar8[nMissleIndex].super_KMissleDataStruct.m_eMoveKind;
      pKVar8[nMissleIndex].super_KMissleDataStruct.m_nEndReclaimTime =
           iVar7 + 2 +
           ::::SubWorld[nSubWorldId].m_nCellWidth /
           pKVar8[nMissleIndex].super_KMissleDataStruct.m_nSpeed;
      if ((((eVar2 == MISSLE_MMK_Line) || (eVar2 == MISSLE_MMK_RollBack)) ||
          (eVar2 == MISSLE_MMK_Follow)) || (eVar2 == MISSLE_MMK_Parabola)) {
        pKVar8[nMissleIndex].super_KMissleDataStruct.m_nXFactor = nXOffset;
        pKVar8 = ::::Missle;
        ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nYFactor = nYOffset;
      }
      else {
        pKVar8 = ::::Missle;
      }
      pKVar8[nMissleIndex].m_pMagicAttribsData = pKVar5;
      iVar7 = 1;
      if (pKVar5 == (KMissleMagicAttribsData *)0x0) {
        return 1;
      }
      pKVar5->nRef = pKVar5->nRef + 1;
      goto LAB_08106eb4;
    }
    iVar7 = 0;
  }
  if (pKVar5 == (KMissleMagicAttribsData *)0x0) {
    return iVar7;
  }
LAB_08106eb4:
  if (pKVar5->nRef != 0) {
    return iVar7;
  }
  while (pKVar3 = pKVar5->m_pMagicAttribsFirst, pKVar3 != (KMissleMagicAttribsLink *)0x0) {
                    /* Unresolved local var: void anon_var_0@[???] */
    pKVar5->m_pMagicAttribsFirst = pKVar3->m_pNext;
    operator_delete__(pKVar3);
  }
  operator_delete(pKVar5);
  return iVar7;
}

// ============================================================================
// KSkill::CastLine
// Address : 0x08106ff0  |  Size: 839 bytes
// Symbol  : _ZNK6KSkill8CastLineEP16TOrdinSkillParamiii
// ============================================================================
/* DWARF original prototype: int CastLine(KSkill * this, anon_struct.dwarf_72e4e9 * pSkillParam, int
   nDir, int nRefPX, int nRefPY) */

int __thiscall
KSkill::CastLine(KSkill *this,anon_struct_dwarf_72e4e9 *pSkillParam,int nDir,int nRefPX,int nRefPY)

{
  int *piVar1;
  int nLauncher_00;
  eMissleMoveKind eVar2;
  KMissleMagicAttribsLink *pKVar3;
  KMissle *pKVar4;
  KNpc *pKVar5;
  KSubWorld *pKVar6;
  int nDir_00;
  INT IVar7;
  INT IVar8;
  KMissleMagicAttribsData *pKVar9;
  int nMissleIndex;
  uint uVar10;
  int iVar11;
  int iVar12;
  int iVar13;
  int nPX;
  int iVar14;
  int nLauncher;
  int nCastMissleNum;
  int local_2c;
  int local_20;
  int local_14;
  
                    /* Unresolved local var: eSkillLauncherType eLauncherType@[???]
                       Unresolved local var: int nMSDistanceEach@[???]
                       Unresolved local var: int nDirIndex@[???]
                       Unresolved local var: int nCos@[???]
                       Unresolved local var: int nSin@[???]
                       Unresolved local var: KMissleMagicAttribsData * pNewMagicAttribsData@[???] */
  nCastMissleNum = 0;
  nLauncher_00 = pSkillParam->nLauncher;
  if (pSkillParam->eLauncherType == SKILL_SLT_Npc) {
                    /* Unresolved local var: int nRet@[???] */
    nDir_00 = (nDir << 6) >> 6;
    iVar14 = (this->super_SSkillTableData).m_nValue1;
    IVar7 = g_InternalDirSinCos(::::g_nCos,nDir_00,0x40);
    IVar8 = g_InternalDirSinCos(::::g_nSin,nDir_00,0x40);
    pKVar9 = CreateMissleMagicAttribsData(this,nLauncher_00);
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: int nDesSubX@[???]
                       Unresolved local var: int nDesSubY@[???]
                       Unresolved local var: int nSubWorldId@[???]
                       Unresolved local var: int nMissleIndex@[???]
                       Unresolved local var: KMissle * pMissle@[???] */
    nCastMissleNum = 0;
    local_2c = 0;
    iVar13 = IVar7 * iVar14;
    iVar14 = iVar14 * IVar8;
    local_20 = iVar14;
    local_14 = iVar13;
    while (local_2c < (this->super_SSkillTableData).m_nChildSkillNum) {
      nPX = (local_14 >> 10) + nRefPX;
      iVar12 = (local_20 >> 10) + nRefPY;
      if ((-1 < nPX) && (-1 < iVar12)) {
        if ((this->super_SSkillTableData).m_bBaseSkill == 0) {
          iVar12 = CastChildSkill(this,pSkillParam,nPX,iVar12,local_2c);
          nCastMissleNum = nCastMissleNum + iVar12;
        }
        else {
          iVar11 = ::::Npc[nLauncher_00].m_SubWorldIndex;
          if (iVar11 < 0) break;
          nMissleIndex = KMissleSet::Add(&::::MissleSet,iVar11,nPX,iVar12);
          pKVar4 = ::::Missle;
          if (-1 < nMissleIndex) {
            ::::Missle[nMissleIndex].super_KMissleDataStruct.m_nDir = nDir;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nDirIndex = nDir_00;
            CreateMissle(this,nLauncher_00,(this->super_SSkillTableData).m_nChildSkillId,
                         nMissleIndex);
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nFollowNpcIdx = pSkillParam->nTargetId;
            pKVar5 = ::::Npc;
            if (0 < pSkillParam->nTargetId) {
              pKVar4[nMissleIndex].super_KMissleDataStruct.m_dwFollowNpcID =
                   ::::Npc[pSkillParam->nTargetId].m_dwID;
            }
            pKVar6 = ::::SubWorld;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nSubWorldId = iVar11;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_dwBornTime =
                 pKVar6[iVar11].m_dwCurrentTime;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nLauncher = nLauncher_00;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_dwLauncherId =
                 pKVar5[nLauncher_00].m_dwID;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nParentMissleIndex = pSkillParam->nParent
            ;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nSkillId =
                 (this->super_SSkillTableData).m_dwId;
            iVar11 = pSkillParam->nWaitTime;
            uVar10 = GetMissleGenerateTime(this,local_2c);
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nRefPY = iVar12;
            iVar11 = uVar10 + iVar11;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nStartLifeTime = iVar11;
            piVar1 = &pKVar4[nMissleIndex].super_KMissleDataStruct.m_nLifeTime;
            *piVar1 = *piVar1 + iVar11;
            pKVar4[nMissleIndex].super_KMissleDataStruct.m_nRefPX = nPX;
            eVar2 = pKVar4[nMissleIndex].super_KMissleDataStruct.m_eMoveKind;
            if ((((eVar2 == MISSLE_MMK_Line) || (eVar2 == MISSLE_MMK_RollBack)) ||
                (eVar2 == MISSLE_MMK_Follow)) || (eVar2 == MISSLE_MMK_Parabola)) {
              IVar7 = g_InternalDirSinCos(::::g_nCos,nDir,0x40);
              pKVar4[nMissleIndex].super_KMissleDataStruct.m_nXFactor = IVar7;
              IVar7 = g_InternalDirSinCos(::::g_nSin,nDir,0x40);
              pKVar4[nMissleIndex].super_KMissleDataStruct.m_nYFactor = IVar7;
            }
            pKVar4[nMissleIndex].m_pMagicAttribsData = pKVar9;
            if (pKVar9 != (KMissleMagicAttribsData *)0x0) {
              pKVar9->nRef = pKVar9->nRef + 1;
            }
            nCastMissleNum = nCastMissleNum + 1;
          }
        }
      }
      local_14 = local_14 + iVar13;
      local_20 = local_20 + iVar14;
      local_2c = local_2c + 1;
    }
    if ((pKVar9 != (KMissleMagicAttribsData *)0x0) && (pKVar9->nRef == 0)) {
                    /* Unresolved local var: void anon_var_0@[???] */
      pKVar3 = pKVar9->m_pMagicAttribsFirst;
      while (pKVar3 != (KMissleMagicAttribsLink *)0x0) {
        pKVar9->m_pMagicAttribsFirst = pKVar3->m_pNext;
        operator_delete__(pKVar3);
        pKVar3 = pKVar9->m_pMagicAttribsFirst;
      }
      operator_delete(pKVar9);
      return nCastMissleNum;
    }
  }
  return nCastMissleNum;
}

// ============================================================================
// KSkill::CastZone
// Address : 0x08107340  |  Size: 1088 bytes
// Symbol  : _ZNK6KSkill8CastZoneEP16TOrdinSkillParamiii
// ============================================================================
/* DWARF original prototype: int CastZone(KSkill * this, anon_struct.dwarf_72e4e9 * pSkillParam, int
   nDir, int nRefPX, int nRefPY) */

int __thiscall
KSkill::CastZone(KSkill *this,anon_struct_dwarf_72e4e9 *pSkillParam,int nDir,int nRefPX,int nRefPY)

{
  int *piVar1;
  int nLauncher_00;
  int iVar2;
  eMissleMoveKind eVar3;
  KMissleMagicAttribsLink *pKVar4;
  KMissle *pKVar5;
  KMissle *pKVar6;
  KNpc *pKVar7;
  KSubWorld *pKVar8;
  KMissleMagicAttribsData *pKVar9;
  int iVar10;
  uint uVar11;
  int iVar12;
  INT IVar13;
  int iVar14;
  KMissle *pKVar15;
  int nLauncher;
  int nCastMissleNum;
  int nBeginPX;
  int nBeginPY;
  KMissleMagicAttribsData *pNewMagicAttribsData;
  int local_20;
  int local_1c;
  
                    /* Unresolved local var: eSkillLauncherType eLauncherType@[???] */
  nLauncher_00 = pSkillParam->nLauncher;
  nCastMissleNum = 0;
  if (pSkillParam->eLauncherType == SKILL_SLT_Npc) {
    nBeginPX = nRefPX;
    nBeginPY = nRefPY;
    iVar12 = (this->super_SSkillTableData).m_nChildSkillNum;
    if (iVar12 != 1) {
      nBeginPX = nRefPX - (iVar12 * ::::SubWorld[::::Npc[nLauncher_00].m_SubWorldIndex].m_nCellWidth
                          ) / 2;
      nBeginPY = nRefPY - (iVar12 * ::::SubWorld[::::Npc[nLauncher_00].m_SubWorldIndex].
                                    m_nCellHeight) / 2;
    }
    pKVar9 = CreateMissleMagicAttribsData(this,nLauncher_00);
                    /* Unresolved local var: int i@[???] */
    iVar12 = (this->super_SSkillTableData).m_nChildSkillNum;
    if (0 < iVar12) {
                    /* Unresolved local var: int j@[???]
                       Unresolved local var: int nMissleIndex@[???]
                       Unresolved local var: int nSubWorldId@[???]
                       Unresolved local var: int nDesSubX@[???]
                       Unresolved local var: int nDesSubY@[???]
                       Unresolved local var: int nRet@[???] */
      nCastMissleNum = 0;
      local_20 = 0;
      do {
        local_1c = 0;
        do {
          while ((this->super_SSkillTableData).m_bBaseSkill != 0) {
            iVar2 = ::::Npc[nLauncher_00].m_SubWorldIndex;
            if ((this->super_SSkillTableData).m_nValue1 == 1) {
              iVar14 = local_20 - iVar12 / 2;
              iVar10 = local_1c - iVar12 / 2;
              if (iVar10 * iVar10 + iVar14 * iVar14 <=
                  (int)(((uint)(iVar12 * iVar12 >> 0x1f) >> 0x1e) + iVar12 * iVar12) >> 2) {
                if (-1 < iVar2) goto LAB_08107441;
                goto LAB_0810771d;
              }
            }
            else {
              if (iVar2 < 0) goto LAB_0810771d;
LAB_08107441:
              iVar14 = local_1c * ::::SubWorld[iVar2].m_nCellWidth + nBeginPX;
              iVar12 = ::::SubWorld[iVar2].m_nCellHeight * local_20 + nBeginPY;
              iVar10 = KMissleSet::Add(&::::MissleSet,iVar2,iVar14,iVar12);
              pKVar15 = ::::Missle;
              if (iVar10 < 0) {
                iVar12 = (this->super_SSkillTableData).m_nChildSkillNum;
              }
              else {
                ::::Missle[iVar10].super_KMissleDataStruct.m_nDir = nDir;
                pKVar15[iVar10].super_KMissleDataStruct.m_nDirIndex = (nDir << 6) >> 6;
                CreateMissle(this,nLauncher_00,(this->super_SSkillTableData).m_nChildSkillId,iVar10)
                ;
                pKVar15 = ::::Missle;
                ::::Missle[iVar10].super_KMissleDataStruct.m_nFollowNpcIdx = pSkillParam->nTargetId;
                pKVar7 = ::::Npc;
                if (0 < pSkillParam->nTargetId) {
                  pKVar15[iVar10].super_KMissleDataStruct.m_dwFollowNpcID =
                       ::::Npc[pSkillParam->nTargetId].m_dwID;
                }
                pKVar8 = ::::SubWorld;
                pKVar15[iVar10].super_KMissleDataStruct.m_nSubWorldId = iVar2;
                pKVar5 = ::::Missle;
                pKVar15[iVar10].super_KMissleDataStruct.m_dwBornTime = pKVar8[iVar2].m_dwCurrentTime
                ;
                pKVar15[iVar10].super_KMissleDataStruct.m_nLauncher = nLauncher_00;
                pKVar15[iVar10].super_KMissleDataStruct.m_dwLauncherId = pKVar7[nLauncher_00].m_dwID
                ;
                pKVar15[iVar10].super_KMissleDataStruct.m_nParentMissleIndex = pSkillParam->nParent;
                pKVar15[iVar10].super_KMissleDataStruct.m_nSkillId =
                     (this->super_SSkillTableData).m_dwId;
                iVar2 = pSkillParam->nWaitTime;
                uVar11 = GetMissleGenerateTime
                                   (this,local_20 * (this->super_SSkillTableData).m_nChildSkillNum +
                                         local_1c);
                pKVar15 = ::::Missle;
                ::::Missle[iVar10].super_KMissleDataStruct.m_nRefPX = iVar14;
                pKVar6 = ::::Missle;
                pKVar5[iVar10].super_KMissleDataStruct.m_nStartLifeTime = uVar11 + iVar2;
                piVar1 = &pKVar6[iVar10].super_KMissleDataStruct.m_nLifeTime;
                *piVar1 = *piVar1 + pKVar6[iVar10].super_KMissleDataStruct.m_nStartLifeTime;
                pKVar15[iVar10].super_KMissleDataStruct.m_nRefPY = iVar12;
                eVar3 = pKVar6[iVar10].super_KMissleDataStruct.m_eMoveKind;
                if ((((eVar3 == MISSLE_MMK_Line) || (eVar3 == MISSLE_MMK_RollBack)) ||
                    (eVar3 == MISSLE_MMK_Follow)) || (eVar3 == MISSLE_MMK_Parabola)) {
                  IVar13 = g_InternalDirSinCos(::::g_nCos,nDir,0x40);
                  pKVar6[iVar10].super_KMissleDataStruct.m_nXFactor = IVar13;
                  pKVar5 = ::::Missle;
                  IVar13 = g_InternalDirSinCos(::::g_nSin,nDir,0x40);
                  pKVar15 = ::::Missle;
                  pKVar5[iVar10].super_KMissleDataStruct.m_nYFactor = IVar13;
                }
                pKVar15[iVar10].m_pMagicAttribsData = pKVar9;
                if (pKVar9 != (KMissleMagicAttribsData *)0x0) {
                  pKVar9->nRef = pKVar9->nRef + 1;
                }
                nCastMissleNum = nCastMissleNum + 1;
                iVar12 = (this->super_SSkillTableData).m_nChildSkillNum;
              }
            }
            local_1c = local_1c + 1;
            if (iVar12 <= local_1c) goto LAB_08107661;
          }
          iVar12 = CastChildSkill(this,pSkillParam,
                                  local_1c *
                                  ::::SubWorld[::::Npc[nLauncher_00].m_SubWorldIndex].m_nCellWidth +
                                  nBeginPX,local_20 *
                                           ::::SubWorld[::::Npc[nLauncher_00].m_SubWorldIndex].
                                           m_nCellHeight + nBeginPY,iVar12 * local_20 + local_1c);
          local_1c = local_1c + 1;
          nCastMissleNum = nCastMissleNum + iVar12;
          iVar12 = (this->super_SSkillTableData).m_nChildSkillNum;
        } while (local_1c < iVar12);
LAB_08107661:
        do {
          local_20 = local_20 + 1;
          if (iVar12 <= local_20) goto LAB_0810771d;
        } while (iVar12 < 1);
      } while( true );
    }
    nCastMissleNum = 0;
LAB_0810771d:
    if ((pKVar9 != (KMissleMagicAttribsData *)0x0) && (pKVar9->nRef == 0)) {
      while (pKVar4 = pKVar9->m_pMagicAttribsFirst, pKVar4 != (KMissleMagicAttribsLink *)0x0) {
                    /* Unresolved local var: void anon_var_0@[???] */
        pKVar9->m_pMagicAttribsFirst = pKVar4->m_pNext;
        operator_delete__(pKVar4);
      }
      operator_delete(pKVar9);
      return nCastMissleNum;
    }
  }
  return nCastMissleNum;
}

// ============================================================================
// KSkill::OnStartEvent
// Address : 0x08107780  |  Size: 190 bytes
// Symbol  : _ZNK6KSkill12OnStartEventEiii
// ============================================================================
/* DWARF original prototype: void OnStartEvent(KSkill * this, int nLauncher, int nParam1, int
   nParam2) */

void __thiscall KSkill::OnStartEvent(KSkill *this,int nLauncher,int nParam1,int nParam2)

{
  ulong ulSkillID;
  ulong ulSkillLevel;
  KSkill *this_00;
  
  if (((this->super_SSkillTableData).m_bStartEvent != 0) &&
     (ulSkillID = (this->super_SSkillTableData).m_nStartSkillId, 0 < (int)ulSkillID)) {
                    /* Unresolved local var: int nEventLevel@[???]
                       Unresolved local var: KSkill * pOrdinSkill@[???] */
    ulSkillLevel = (this->super_SSkillTableData).m_nEventSkillLevel;
    if (ulSkillLevel == 0xffffffff) {
      ulSkillLevel = this->m_ulLevel;
    }
    if ((((ulSkillID - 1 < 1999) && (0 < (int)ulSkillLevel)) && ((int)ulSkillLevel < 0x40)) &&
       ((this_00 = *(KSkill **)
                    (::::g_SkillManager.m_SkillInfo[1999].m_sTableData.m_szName +
                    (ulSkillID * 0x40 + ulSkillLevel) * 4 + 0xc), this_00 != (KSkill *)0x0 ||
        (this_00 = KSkillManager::InstanceSkill(&::::g_SkillManager,ulSkillID,ulSkillLevel),
        this_00 != (KSkill *)0x0)))) {
      Cast(this_00,nLauncher,nParam1,nParam2,0,SKILL_SLT_Npc,0);
    }
  }
  return;
}

// ============================================================================
// KSkill::CastInstantMissle
// Address : 0x08107840  |  Size: 459 bytes
// Symbol  : _ZNK6KSkill17CastInstantMissleEiiii
// ============================================================================
/* DWARF original prototype: BOOL CastInstantMissle(KSkill * this, int nLauncher, int nParam1, int
   nParam2, BOOL bForce) */

BOOL __thiscall
KSkill::CastInstantMissle(KSkill *this,int nLauncher,int nParam1,int nParam2,BOOL bForce)

{
  int nSubWorldId;
  DWORD DVar1;
  KMissle *pKVar2;
  KMissleMagicAttribsData *pKVar3;
  int iVar4;
  int nPosY;
  int nPosX;
  
                    /* Unresolved local var: int nSubWorldId@[???]
                       Unresolved local var: int nRegionIdx@[???]
                       Unresolved local var: KMissleMagicAttribsData * pNewMagicAttribsData@[???]
                       Unresolved local var: int nMissleIndex@[???] */
  if ((0 < nLauncher) && (0 < (this->super_SSkillTableData).m_nChildSkillId)) {
    nSubWorldId = ::::Npc[nParam2].m_SubWorldIndex;
    iVar4 = ::::Npc[nParam2].m_RegionIndex;
    KSubWorld::Map2Mps(::::SubWorld + nSubWorldId,iVar4,::::Npc[nParam2].m_MapX,
                       ::::Npc[nParam2].m_MapY,::::Npc[nParam2].m_OffX,::::Npc[nParam2].m_OffY,
                       &nPosX,&nPosY);
    if ((-1 < nSubWorldId) && (-1 < iVar4)) {
      OnStartEvent(this,nLauncher,-1,nParam2);
      pKVar3 = CreateMissleMagicAttribsData(this,nLauncher);
      if (pKVar3 != (KMissleMagicAttribsData *)0x0) {
        iVar4 = KMissleSet::Add(&::::MissleSet,nSubWorldId,nPosX,nPosY);
        if (-1 < iVar4) {
          CreateMissle(this,nLauncher,(this->super_SSkillTableData).m_nChildSkillId,iVar4);
          pKVar2 = ::::Missle;
          DVar1 = ::::SubWorld[nSubWorldId].m_dwCurrentTime;
          ::::Missle[iVar4].super_KMissleDataStruct.m_nSubWorldId = nSubWorldId;
          pKVar2[iVar4].m_pMagicAttribsData = pKVar3;
          pKVar2[iVar4].super_KMissleDataStruct.m_dwBornTime = DVar1;
          pKVar2[iVar4].super_KMissleDataStruct.m_nLauncher = nLauncher;
          pKVar2[iVar4].super_KMissleDataStruct.m_dwLauncherId = ::::Npc[nLauncher].m_dwID;
          pKVar2[iVar4].super_KMissleDataStruct.m_nSkillId = (this->super_SSkillTableData).m_dwId;
          pKVar2[iVar4].super_KMissleDataStruct.m_nRefPX = nPosX;
          pKVar2[iVar4].super_KMissleDataStruct.m_nRefPY = nPosY;
          pKVar3->nRef = pKVar3->nRef + 1;
          KMissle::ProcessCollision(pKVar2 + iVar4);
          KMissle::DoVanish(::::Missle + iVar4,1);
          return 1;
        }
      }
    }
  }
  return 0;
}

// ============================================================================
// KSkill::CastInitiativeSkill
// Address : 0x08107a10  |  Size: 818 bytes
// Symbol  : _ZNK6KSkill19CastInitiativeSkillEiiiiiiiii
// ============================================================================
/* DWARF original prototype: BOOL CastInitiativeSkill(KSkill * this, int nLauncher, int nParam1, int
   nParam2, int nWaitTime, BOOL bForce, int nStateType, int nUseTime, int nTrueTime, BOOL
   bNoClearOnDeath) */

BOOL __thiscall
KSkill::CastInitiativeSkill
          (KSkill *this,int nLauncher,int nParam1,int nParam2,int nWaitTime,BOOL bForce,
          int nStateType,int nUseTime,int nTrueTime,BOOL bNoClearOnDeath)

{
  KMissleMagicAttribsLink *pKVar1;
  KMissleMagicAttribsData *pKVar2;
  undefined1 *puVar3;
  BOOL BVar4;
  int nDataNum;
  NPC_RELATION NVar5;
  int iVar6;
  int iVar7;
  undefined1 local_res0;
  KMagicAttrib *pData;
  int nTrueTime_00;
  KMagicAttrib local_150;
  undefined1 local_140 [304];
  
                    /* Unresolved local var: KMissleMagicAttribsData * pAttribsData@[???] */
  if (nParam1 == -1) {
                    /* Unresolved local var: NPC_RELATION Relation@[???] */
    if (nParam2 < 1) {
      return 0;
    }
    if (::::g_GlobalSetting.m_nMaxNpcCount <= nParam2) {
      return 0;
    }
    NVar5 = KNpcSet::GetRelation(&::::NpcSet,nLauncher,nParam2);
    if (((this->super_SSkillTableData).m_bTargetSelf != 0) && ((NVar5 & relation_self) != 0))
    goto LAB_08107a3d;
    if (((this->super_SSkillTableData).m_bTargetNoNpc != 0) && (::::Npc[nParam2].m_Kind != 1)) {
      return 0;
    }
    if (((this->super_SSkillTableData).m_bTargetEnemy != 0) && ((NVar5 & relation_enemy) != 0))
    goto LAB_08107a3d;
    if ((this->super_SSkillTableData).m_bTargetAlly == 0) {
      return 0;
    }
    NVar5 = NVar5 & relation_ally;
  }
  else {
    NVar5 = (this->super_SSkillTableData).m_bTargetSelf;
    nParam2 = nLauncher;
  }
  if (NVar5 == 0) {
    return 0;
  }
LAB_08107a3d:
  pKVar2 = CreateMissleMagicAttribsData(this,nLauncher);
  if (pKVar2 != (KMissleMagicAttribsData *)0x0) {
                    /* Unresolved local var: KMissleMagicAttribsLink * pAttribsLink@[???]
                       Unresolved local var: KMagicAttrib[20] TempAttrib@[???] */
    pKVar1 = pKVar2->m_pMagicAttribsFirst;
    puVar3 = local_140;
    do {
      *(undefined4 *)(puVar3 + -0x10) = 0;
      *(undefined4 *)(puVar3 + -4) = 0;
      *(undefined4 *)(puVar3 + -8) = 0;
      *(undefined4 *)(puVar3 + -0xc) = 0;
      puVar3 = puVar3 + 0x10;
    } while (puVar3 != &local_res0);
    for (; pKVar1 != (KMissleMagicAttribsLink *)0x0; pKVar1 = pKVar1->m_pNext) {
      BVar4 = KNpc::ReceiveDamage(::::Npc + nParam2,nLauncher,
                                  (this->super_SSkillTableData).m_nSeries,
                                  (this->super_SSkillTableData).m_bIsMelee,pKVar1->m_sDamageAttribs,
                                  (this->super_SSkillTableData).m_bUseAttackRate,
                                  (this->super_SSkillTableData).m_nDoHurt,
                                  (this->super_SSkillTableData).m_eRelation,pKVar1->m_nSkillID);
      if (BVar4 != 0) {
        ::::Npc[nParam2].m_nLastCollisionNpcIdx = nLauncher;
        if (nUseTime < 1) {
          nTrueTime_00 = 0;
          iVar7 = 0;
          iVar6 = pKVar1->m_sStateAttribs[0].nValue[1];
          nDataNum = pKVar1->m_nStateAttribsNum;
          pData = pKVar1->m_sStateAttribs;
        }
        else {
          memcpy(&local_150,pKVar1->m_sStateAttribs,0x140);
                    /* Unresolved local var: int i@[???] */
          nDataNum = pKVar1->m_nStateAttribsNum;
          if (0 < nDataNum) {
            iVar6 = 0;
            do {
              iVar7 = iVar6 + 1;
              (&local_150)[iVar6].nValue[1] = nUseTime;
              nDataNum = pKVar1->m_nStateAttribsNum;
              iVar6 = iVar7;
            } while (iVar7 < nDataNum);
          }
          pData = &local_150;
          iVar6 = nUseTime;
          iVar7 = nStateType;
          nTrueTime_00 = nTrueTime;
        }
        KNpc::SetStateSkillEffect
                  (::::Npc + nParam2,nLauncher,pKVar1->m_nSkillID,pKVar1->m_nSkillLevel,pData,
                   nDataNum,iVar6,bForce,iVar7,nTrueTime_00,0,bNoClearOnDeath);
        if (0 < pKVar1->m_nImmediateAttribsNum) {
          KNpc::SetImmediatelySkillEffect
                    (::::Npc + nParam2,nLauncher,pKVar1->m_pImmediateAttribs,
                     pKVar1->m_nImmediateAttribsNum);
        }
      }
    }
    if (pKVar2->nRef == 0) {
                    /* Unresolved local var: void anon_var_0@[???] */
      pKVar1 = pKVar2->m_pMagicAttribsFirst;
      while (pKVar1 != (KMissleMagicAttribsLink *)0x0) {
        pKVar2->m_pMagicAttribsFirst = pKVar1->m_pNext;
        operator_delete__(pKVar1);
        pKVar1 = pKVar2->m_pMagicAttribsFirst;
      }
      operator_delete(pKVar2);
    }
  }
  OnStartEvent(this,nLauncher,-1,nParam2);
  return 1;
}

// ============================================================================
// KSkill::IsTargetOnly
// Address : 0x08107db0  |  Size: 11 bytes
// Symbol  : _ZNK6KSkill12IsTargetOnlyEv
// ============================================================================
/* DWARF original prototype: BOOL IsTargetOnly(KSkill * this) */

BOOL __thiscall KSkill::IsTargetOnly(KSkill *this)

{
  return (this->super_SSkillTableData).m_bTargetOnly;
}

// ============================================================================
// KSkill::IsTargetEnemy
// Address : 0x08107dc0  |  Size: 11 bytes
// Symbol  : _ZNK6KSkill13IsTargetEnemyEv
// ============================================================================
/* DWARF original prototype: BOOL IsTargetEnemy(KSkill * this) */

BOOL __thiscall KSkill::IsTargetEnemy(KSkill *this)

{
  return (this->super_SSkillTableData).m_bTargetEnemy;
}

// ============================================================================
// KSkill::IsTargetAlly
// Address : 0x08107dd0  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill12IsTargetAllyEv
// ============================================================================
/* DWARF original prototype: BOOL IsTargetAlly(KSkill * this) */

BOOL __thiscall KSkill::IsTargetAlly(KSkill *this)

{
  return (this->super_SSkillTableData).m_bTargetAlly;
}

// ============================================================================
// KSkill::IsTargetOther
// Address : 0x08107de0  |  Size: 11 bytes
// Symbol  : _ZNK6KSkill13IsTargetOtherEv
// ============================================================================
/* DWARF original prototype: BOOL IsTargetOther(KSkill * this) */

BOOL __thiscall KSkill::IsTargetOther(KSkill *this)

{
  return (this->super_SSkillTableData).m_bTargetOther;
}

// ============================================================================
// KSkill::IsTargetObj
// Address : 0x08107df0  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill11IsTargetObjEv
// ============================================================================
/* DWARF original prototype: BOOL IsTargetObj(KSkill * this) */

BOOL __thiscall KSkill::IsTargetObj(KSkill *this)

{
  return (this->super_SSkillTableData).m_bTargetObj;
}

// ============================================================================
// KSkill::IsTargetSelf
// Address : 0x08107e00  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill12IsTargetSelfEv
// ============================================================================
/* DWARF original prototype: BOOL IsTargetSelf(KSkill * this) */

BOOL __thiscall KSkill::IsTargetSelf(KSkill *this)

{
  return (this->super_SSkillTableData).m_bTargetSelf;
}

// ============================================================================
// KSkill::IsTargetNoNpc
// Address : 0x08107e10  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill13IsTargetNoNpcEv
// ============================================================================
/* DWARF original prototype: BOOL IsTargetNoNpc(KSkill * this) */

BOOL __thiscall KSkill::IsTargetNoNpc(KSkill *this)

{
  return (this->super_SSkillTableData).m_bTargetNoNpc;
}

// ============================================================================
// KSkill::PeaceCanUse
// Address : 0x08107e20  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill11PeaceCanUseEv
// ============================================================================
/* DWARF original prototype: BOOL PeaceCanUse(KSkill * this) */

BOOL __thiscall KSkill::PeaceCanUse(KSkill *this)

{
  return (this->super_SSkillTableData).m_bPeaceCanUse;
}

// ============================================================================
// KSkill::GetSkillLevelUpScriptId
// Address : 0x08107e30  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill23GetSkillLevelUpScriptIdEv
// ============================================================================
/* DWARF original prototype: ulong GetSkillLevelUpScriptId(KSkill * this) */

ulong __thiscall KSkill::GetSkillLevelUpScriptId(KSkill *this)

{
  return (this->super_SSkillTableData).m_dwSkillLevelUpScriptID;
}

// ============================================================================
// KSkill::GetSkillName
// Address : 0x08107e40  |  Size: 11 bytes
// Symbol  : _ZN6KSkill12GetSkillNameEv
// ============================================================================
/* DWARF original prototype: char * GetSkillName(KSkill * this) */

char * __thiscall KSkill::GetSkillName(KSkill *this)

{
  return (this->super_SSkillTableData).m_szName;
}

// ============================================================================
// KSkill::GetSkillStyle
// Address : 0x08107e50  |  Size: 11 bytes
// Symbol  : _ZN6KSkill13GetSkillStyleEv
// ============================================================================
/* DWARF original prototype: int GetSkillStyle(KSkill * this) */

int __thiscall KSkill::GetSkillStyle(KSkill *this)

{
  return (this->super_SSkillTableData).m_eSkillStyle;
}

// ============================================================================
// KSkill::GetAttackRadius
// Address : 0x08107e60  |  Size: 11 bytes
// Symbol  : _ZNK6KSkill15GetAttackRadiusEv
// ============================================================================
/* DWARF original prototype: int GetAttackRadius(KSkill * this) */

int __thiscall KSkill::GetAttackRadius(KSkill *this)

{
  return (this->super_SSkillTableData).m_nAttackRadius;
}

// ============================================================================
// KSkill::GetSkillCost
// Address : 0x08107e70  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill12GetSkillCostEPv
// ============================================================================
/* DWARF original prototype: int GetSkillCost(KSkill * this, void * param_1) */

int __thiscall KSkill::GetSkillCost(KSkill *this,void *param_1)

{
  return (this->super_SSkillTableData).m_nCost;
}

// ============================================================================
// KSkill::GetSkillCostType
// Address : 0x08107e80  |  Size: 14 bytes
// Symbol  : _ZNK6KSkill16GetSkillCostTypeEv
// ============================================================================
/* DWARF original prototype: NPCATTRIB GetSkillCostType(KSkill * this) */

NPCATTRIB __thiscall KSkill::GetSkillCostType(KSkill *this)

{
  return (this->super_SSkillTableData).m_nSkillCostType;
}

// ============================================================================
// KSkill::GetDelayPerCast
// Address : 0x08107e90  |  Size: 29 bytes
// Symbol  : _ZNK6KSkill15GetDelayPerCastEi
// ============================================================================
/* DWARF original prototype: int GetDelayPerCast(KSkill * this, BOOL bRideHorse) */

int __thiscall KSkill::GetDelayPerCast(KSkill *this,BOOL bRideHorse)

{
  if (bRideHorse == 0) {
    return (this->super_SSkillTableData).m_nMinTimePerCast;
  }
  return (this->super_SSkillTableData).m_nMinTimePerCastOnHorse;
}

// ============================================================================
// KSkill::IsExpSkill
// Address : 0x08107eb0  |  Size: 11 bytes
// Symbol  : _ZN6KSkill10IsExpSkillEv
// ============================================================================
/* DWARF original prototype: BOOL IsExpSkill(KSkill * this) */

BOOL __thiscall KSkill::IsExpSkill(KSkill *this)

{
  return (this->super_SSkillTableData).m_bUseExpSkill;
}

// ============================================================================
// KSkill::GetSkillId
// Address : 0x08107ec0  |  Size: 11 bytes
// Symbol  : _ZNK6KSkill10GetSkillIdEv
// ============================================================================
/* DWARF original prototype: int GetSkillId(KSkill * this) */

int __thiscall KSkill::GetSkillId(KSkill *this)

{
  return (this->super_SSkillTableData).m_dwId;
}

// ============================================================================
// KSkill::IsAura
// Address : 0x08107ed0  |  Size: 11 bytes
// Symbol  : _ZNK6KSkill6IsAuraEv
// ============================================================================
/* DWARF original prototype: BOOL IsAura(KSkill * this) */

BOOL __thiscall KSkill::IsAura(KSkill *this)

{
  return (this->super_SSkillTableData).m_bIsAura;
}

// ============================================================================
// KSkill::IsWeaponSkill
// Address : 0x08107ee0  |  Size: 11 bytes
// Symbol  : _ZNK6KSkill13IsWeaponSkillEv
// ============================================================================
/* DWARF original prototype: BOOL IsWeaponSkill(KSkill * this) */

BOOL __thiscall KSkill::IsWeaponSkill(KSkill *this)

{
  return (this->super_SSkillTableData).m_bWeaponSkill;
}

// ============================================================================
// KSkill::GetCanCastLevel
// Address : 0x08107ef0  |  Size: 12 bytes
// Symbol  : _ZN6KSkill15GetCanCastLevelEv
// ============================================================================
/* DWARF original prototype: int GetCanCastLevel(KSkill * this) */

int __thiscall KSkill::GetCanCastLevel(KSkill *this)

{
  return (uint)(this->super_SSkillTableData).m_usReqLevel;
}
