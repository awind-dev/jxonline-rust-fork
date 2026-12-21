/*
 * KNpcAttribModify
 * Handler MagicAttrib, khang, toc danh, doc sat, tron doc (toan bo 170 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_9248369b012aeddacc4668c43fcbc982ee328380e790cc8a5986e76cee3adb71)
 * Functions: 170/170 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080aca10  (   5 bytes)  KNpcAttribModify::~KNpcAttribModify  [ok]
// 0x080aca20  (   5 bytes)  KNpcAttribModify::~KNpcAttribModify  [ok]
// 0x080aca30  ( 125 bytes)  KNpcAttribModify::ModifyAttrib  [ok]
// 0x080acab0  (   5 bytes)  KNpcAttribModify::BadStatusTimeReduceV  [ok]
// 0x080acac0  (   5 bytes)  KNpcAttribModify::BurnTimeReduceP  [ok]
// 0x080acad0  (  68 bytes)  KNpcAttribModify::SetNotAddPKValue  [ok]
// 0x080acb20  (  28 bytes)  KNpcAttribModify::AddBossDamagePrecent  [ok]
// 0x080acb40  (  20 bytes)  KNpcAttribModify::SeriesEnhanceP  [ok]
// 0x080acb60  (  20 bytes)  KNpcAttribModify::SeriesResP  [ok]
// 0x080acb80  (  20 bytes)  KNpcAttribModify::DynamicMagicShieldV  [ok]
// 0x080acba0  (  46 bytes)  KNpcAttribModify::NoChangedMoveSpeed  [ok]
// 0x080acbd0  (  28 bytes)  KNpcAttribModify::IgnoreDamage  [ok]
// 0x080acbf0  (  20 bytes)  KNpcAttribModify::PoisonResYanP  [ok]
// 0x080acc10  (  20 bytes)  KNpcAttribModify::FireResYanP  [ok]
// 0x080acc30  (  20 bytes)  KNpcAttribModify::LightingResYanP  [ok]
// 0x080acc50  (  20 bytes)  KNpcAttribModify::PhysicsResYanP  [ok]
// 0x080acc70  (  20 bytes)  KNpcAttribModify::ColdrResYanP  [ok]
// 0x080acc90  (  64 bytes)  KNpcAttribModify::SorbDamageYanP  [ok]
// 0x080accd0  (  20 bytes)  KNpcAttribModify::AttackSpeedYanV  [ok]
// 0x080accf0  (  20 bytes)  KNpcAttribModify::CastSpeedYanV  [ok]
// 0x080acd10  (  56 bytes)  KNpcAttribModify::AllResYanP  [ok]
// 0x080acd50  (  20 bytes)  KNpcAttribModify::SkillEnhanceP  [ok]
// 0x080acd70  (  20 bytes)  KNpcAttribModify::MagicDamageP  [ok]
// 0x080acd90  (  20 bytes)  KNpcAttribModify::FastHitRecoverYanV  [ok]
// 0x080acdb0  (  20 bytes)  KNpcAttribModify::FiveElementsEnhanceV  [ok]
// 0x080acdd0  (  20 bytes)  KNpcAttribModify::FiveElementsResistV  [ok]
// 0x080acdf0  (  20 bytes)  KNpcAttribModify::AddDamageV  [ok]
// 0x080ace10  (  22 bytes)  KNpcAttribModify::ForbitAttack  [ok]
// 0x080ace30  (  22 bytes)  KNpcAttribModify::FrozenAction  [ok]
// 0x080ace50  (  22 bytes)  KNpcAttribModify::ForbitTakeMedicine  [ok]
// 0x080ace70  (  22 bytes)  KNpcAttribModify::Invincibility  [ok]
// 0x080ace90  (  52 bytes)  KNpcAttribModify::PkPunishWeaken  [ok]
// 0x080aced0  (  52 bytes)  KNpcAttribModify::PkPunishEnhance  [ok]
// 0x080acf20  (  20 bytes)  KNpcAttribModify::MagicAttrib_Process_enhancehit_rate  [ok]
// 0x080acf40  (  20 bytes)  KNpcAttribModify::MagicAttrib_Process_block_rate  [ok]
// 0x080acf60  (  32 bytes)  KNpcAttribModify::MagicAttrib_Process_anti_hitrecover  [ok]
// 0x080acf80  (  64 bytes)  KNpcAttribModify::SorbDamageP  [ok]
// 0x080acfc0  (  20 bytes)  KNpcAttribModify::ReturnresP  [ok]
// 0x080acfe0  (  35 bytes)  KNpcAttribModify::StaticMagicShieldV  [ok]
// 0x080ad010  (  20 bytes)  KNpcAttribModify::Poison2DecManaP  [ok]
// 0x080ad050  ( 112 bytes)  KNpcAttribModify::ListenMsg  [ok]
// 0x080ad0c0  (  53 bytes)  KNpcAttribModify::ManaMaxYanP  [ok]
// 0x080ad100  (  27 bytes)  KNpcAttribModify::ManaMaxYanV  [ok]
// 0x080ad120  (  53 bytes)  KNpcAttribModify::LifeMaxYanP  [ok]
// 0x080ad160  (  27 bytes)  KNpcAttribModify::LifeMaxYanV  [ok]
// 0x080ad180  (  65 bytes)  KNpcAttribModify::Enhance723MissP  [ok]
// 0x080ad1d0  (  65 bytes)  KNpcAttribModify::Enhance717Auto  [ok]
// 0x080ad220  (  65 bytes)  KNpcAttribModify::Enhance714Auto  [ok]
// 0x080ad270  (  65 bytes)  KNpcAttribModify::Enhance711Auto  [ok]
// 0x080ad2c0  (  65 bytes)  KNpcAttribModify::Enhance93LifeV  [ok]
// 0x080ad310  (  65 bytes)  KNpcAttribModify::Enhance708LifeP  [ok]
// 0x080ad360  (  65 bytes)  KNpcAttribModify::Enhance709Auto  [ok]
// 0x080ad3b0  (  70 bytes)  KNpcAttribModify::DecPerCastTime  [ok]
// 0x080ad400  ( 114 bytes)  KNpcAttribModify::DecPerCastTimeHorse  [ok]
// 0x080ad480  (  97 bytes)  KNpcAttribModify::IgnoreNegativeStateP  [ok]
// 0x080ad4f0  (  66 bytes)  KNpcAttribModify::RandMove  [ok]
// 0x080ad540  (  55 bytes)  KNpcAttribModify::AutoDeathSkill  [ok]
// 0x080ad580  (  60 bytes)  KNpcAttribModify::AutoRescueSkill  [ok]
// 0x080ad5c0  (  55 bytes)  KNpcAttribModify::AutoAttackSkill  [ok]
// 0x080ad600  (  55 bytes)  KNpcAttribModify::AutoReplySkill  [ok]
// 0x080ad640  (  53 bytes)  KNpcAttribModify::StatusImmunityB  [ok]
// 0x080ad680  ( 134 bytes)  KNpcAttribModify::AddPoisonMagicV  [ok]
// 0x080ad710  (  55 bytes)  KNpcAttribModify::AddPhysicsMagicV  [ok]
// 0x080ad750  (  55 bytes)  KNpcAttribModify::AddLightingMagicV  [ok]
// 0x080ad790  (  55 bytes)  KNpcAttribModify::AddFireMagicV  [ok]
// 0x080ad7d0  (  55 bytes)  KNpcAttribModify::AddColdMagicV  [ok]
// 0x080ad810  (  47 bytes)  KNpcAttribModify::StunP  [ok]
// 0x080ad840  (  47 bytes)  KNpcAttribModify::FatallyStrikeResP  [ok]
// 0x080ad870  (  47 bytes)  KNpcAttribModify::FatallyStrikeP  [ok]
// 0x080ad8a0  (  82 bytes)  KNpcAttribModify::AllResMaxP  [ok]
// 0x080ad900  (  47 bytes)  KNpcAttribModify::PoisonResMaxP  [ok]
// 0x080ad930  (  47 bytes)  KNpcAttribModify::LightingResMaxP  [ok]
// 0x080ad960  (  47 bytes)  KNpcAttribModify::FireResMaxP  [ok]
// 0x080ad990  (  47 bytes)  KNpcAttribModify::ColdResMaxP  [ok]
// 0x080ad9c0  (  47 bytes)  KNpcAttribModify::PhysicsResMaxP  [ok]
// 0x080ad9f0  ( 147 bytes)  KNpcAttribModify::ManaPotionV  [ok]
// 0x080ada90  ( 147 bytes)  KNpcAttribModify::LifePotionV  [ok]
// 0x080adb30  (  47 bytes)  KNpcAttribModify::PoisonEnhanceP  [ok]
// 0x080adb60  (  47 bytes)  KNpcAttribModify::LightingEnhanceP  [ok]
// 0x080adb90  (  47 bytes)  KNpcAttribModify::FireEnhanceP  [ok]
// 0x080adbc0  (  47 bytes)  KNpcAttribModify::ColdEnhanceP  [ok]
// 0x080adbf0  (  47 bytes)  KNpcAttribModify::ArmorDefenseV  [ok]
// 0x080adc20  (  47 bytes)  KNpcAttribModify::FireresP  [ok]
// 0x080adc50  (  38 bytes)  KNpcAttribModify::WoodSkillV  [ok]
// 0x080adc80  (  38 bytes)  KNpcAttribModify::WaterSkillV  [ok]
// 0x080adcb0  (  47 bytes)  KNpcAttribModify::VisionRadiusP  [ok]
// 0x080adce0  (  47 bytes)  KNpcAttribModify::StunTimeReduceP  [ok]
// 0x080add10  (  56 bytes)  KNpcAttribModify::StealStaminaP  [ok]
// 0x080add50  (  56 bytes)  KNpcAttribModify::StealManaP  [ok]
// 0x080add90  (  56 bytes)  KNpcAttribModify::StealLifeP  [ok]
// 0x080addd0  (  47 bytes)  KNpcAttribModify::StaminaV  [ok]
// 0x080ade00  (  47 bytes)  KNpcAttribModify::StaminaReplenishV  [ok]
// 0x080ade30  ( 119 bytes)  KNpcAttribModify::StaminaMaxV  [ok]
// 0x080adeb0  ( 181 bytes)  KNpcAttribModify::StaminaMaxP  [ok]
// 0x080adf70  (  53 bytes)  KNpcAttribModify::SlowMissleB  [ok]
// 0x080adfb0  (  47 bytes)  KNpcAttribModify::RangeDamageReturnP  [ok]
// 0x080adfe0  (  47 bytes)  KNpcAttribModify::RangeDamageReturnV  [ok]
// 0x080ae010  (  47 bytes)  KNpcAttribModify::PoisonTimeReduceP  [ok]
// 0x080ae040  (  47 bytes)  KNpcAttribModify::PoisonresP  [ok]
// 0x080ae070  (  67 bytes)  KNpcAttribModify::PoisonDamageReduceV  [ok]
// 0x080ae0c0  (  47 bytes)  KNpcAttribModify::Damage2AddManaP  [ok]
// 0x080ae0f0  (  47 bytes)  KNpcAttribModify::PhysicsresP  [ok]
// 0x080ae120  (  38 bytes)  KNpcAttribModify::MetalSkillV  [ok]
// 0x080ae150  (  47 bytes)  KNpcAttribModify::MeleeDamageReturnV  [ok]
// 0x080ae180  (  47 bytes)  KNpcAttribModify::MeleeDamageReturnP  [ok]
// 0x080ae1b0  (  53 bytes)  KNpcAttribModify::ManaShieldP  [ok]
// 0x080ae1f0  (  47 bytes)  KNpcAttribModify::ManaV  [ok]
// 0x080ae220  (  47 bytes)  KNpcAttribModify::ManaReplenishV  [ok]
// 0x080ae250  (  65 bytes)  KNpcAttribModify::ManaMaxV  [ok]
// 0x080ae2a0  ( 132 bytes)  KNpcAttribModify::ManaMaxP  [ok]
// 0x080ae330  (  47 bytes)  KNpcAttribModify::LightingresP  [ok]
// 0x080ae360  (  47 bytes)  KNpcAttribModify::LifeV  [ok]
// 0x080ae390  (  82 bytes)  KNpcAttribModify::LifeReplenishV  [ok]
// 0x080ae3f0  (  65 bytes)  KNpcAttribModify::LifeMaxV  [ok]
// 0x080ae440  ( 132 bytes)  KNpcAttribModify::LifeMaxP  [ok]
// 0x080ae4d0  (  47 bytes)  KNpcAttribModify::KnockBackP  [ok]
// 0x080ae500  (  47 bytes)  KNpcAttribModify::FreezeTimeReduceP  [ok]
// 0x080ae530  (  38 bytes)  KNpcAttribModify::FireSkillV  [ok]
// 0x080ae560  (  47 bytes)  KNpcAttribModify::FastHitRecoverV  [ok]
// 0x080ae590  (  38 bytes)  KNpcAttribModify::EarthSkillV  [ok]
// 0x080ae5c0  (  47 bytes)  KNpcAttribModify::DeadlyStrikeP  [ok]
// 0x080ae5f0  (  47 bytes)  KNpcAttribModify::ColdresP  [ok]
// 0x080ae620  (  83 bytes)  KNpcAttribModify::ChangeCampV  [ok]
// 0x080ae680  (  47 bytes)  KNpcAttribModify::CastSpeedV  [ok]
// 0x080ae6b0  (  47 bytes)  KNpcAttribModify::AttackSpeedV  [ok]
// 0x080ae6e0  (  47 bytes)  KNpcAttribModify::AttackRatingV  [ok]
// 0x080ae710  ( 121 bytes)  KNpcAttribModify::AttackRatingP  [ok]
// 0x080ae790  (  82 bytes)  KNpcAttribModify::AllresP  [ok]
// 0x080ae7f0  (  47 bytes)  KNpcAttribModify::AddPhysicsDamageV  [ok]
// 0x080ae820  ( 134 bytes)  KNpcAttribModify::AddPoisonDamageV  [ok]
// 0x080ae8b0  (  55 bytes)  KNpcAttribModify::AddLightingDamageV  [ok]
// 0x080ae8f0  (  55 bytes)  KNpcAttribModify::AddFireDamageV  [ok]
// 0x080ae930  ( 179 bytes)  KNpcAttribModify::AddColdDamageV  [ok]
// 0x080ae9f0  (  85 bytes)  KNpcAttribModify::PARTNER_LuckyV  [ok]
// 0x080aea50  (  98 bytes)  KNpcAttribModify::ChangeFeature1  [ok]
// 0x080aeac0  (  44 bytes)  KNpcAttribModify::AddStealFeatureSkill  [ok]
// 0x080aeaf0  (  83 bytes)  KNpcAttribModify::AllSkillV  [ok]
// 0x080aeb50  (3509 bytes)  KNpcAttribModify::KNpcAttribModify  [ok]
// 0x080af970  (3509 bytes)  KNpcAttribModify::KNpcAttribModify  [ok]
// 0x080b0730  (  54 bytes)  KNpcAttribModify::Add120SkillExpEnhanceP  [ok]
// 0x080b0770  (  54 bytes)  KNpcAttribModify::ExpEnhanceP  [ok]
// 0x080b07b0  (  60 bytes)  KNpcAttribModify::ExpEnhanceV  [ok]
// 0x080b07f0  ( 230 bytes)  KNpcAttribModify::MixPoisonDamage  [ok]
// 0x080b08e0  ( 108 bytes)  KNpcAttribModify::VitalityV  [ok]
// 0x080b0950  ( 108 bytes)  KNpcAttribModify::StrengthV  [ok]
// 0x080b09c0  ( 108 bytes)  KNpcAttribModify::EnergyV  [ok]
// 0x080b0a30  ( 108 bytes)  KNpcAttribModify::DexterityV  [ok]
// 0x080b0ad0  (  50 bytes)  KNpcAttribModify::AntiMaxResP  [ok]
// 0x080b0b10  (  32 bytes)  KNpcAttribModify::MagicAttrib_Process_anti_coldres_p  [ok]
// 0x080b0b30  (  32 bytes)  KNpcAttribModify::MagicAttrib_Process_anti_physicsres_p  [ok]
// 0x080b0b50  (  32 bytes)  KNpcAttribModify::MagicAttrib_Process_anti_lightingres_p  [ok]
// 0x080b0b70  (  32 bytes)  KNpcAttribModify::MagicAttrib_Process_anti_fireres_p  [ok]
// 0x080b0b90  (  32 bytes)  KNpcAttribModify::MagicAttrib_Process_anti_poisonres_p  [ok]
// 0x080b0bb0  (  32 bytes)  KNpcAttribModify::MagicAttrib_Process_anti_stuntimereduce_p  [ok]
// 0x080b0bd0  ( 205 bytes)  KNpcAttribModify::FastWalkRunYanP  [ok]
// 0x080b0ca0  ( 238 bytes)  KNpcAttribModify::FastWalkRunP  [ok]
// 0x080b0d90  ( 102 bytes)  KNpcAttribModify::LuckyV  [ok]
// 0x080b0ea0  (  60 bytes)  KNpcAttribModify::ShowPersonInfo  [ok]
// 0x080b0ee0  (  53 bytes)  KNpcAttribModify::Hide  [ok]
// 0x080b0f20  ( 223 bytes)  KNpcAttribModify::SetAutoAttack  [ok]
// 0x080b1000  (  87 bytes)  KNpcAttribModify::StaticMagicShieldP  [ok]
// 0x080b1060  ( 457 bytes)  KNpcAttribModify::StealFeature  [ok]
// 0x080b1230  (  97 bytes)  KNpcAttribModify::ChangeFeature2  [ok]
// 0x080b12a0  ( 254 bytes)  KNpcAttribModify::ExecScript  [ok]
// 0x080b13a0  ( 250 bytes)  KNpcAttribModify::LifeReplenishP  [ok]
// 0x080b14a0  ( 250 bytes)  KNpcAttribModify::ReturnSkillP  [ok]
// 0x080b15a0  ( 250 bytes)  KNpcAttribModify::IgnoreSkillP  [ok]
// 0x080b16a0  ( 250 bytes)  KNpcAttribModify::PoisonDamageReturnP  [ok]
// 0x080b17a0  ( 250 bytes)  KNpcAttribModify::PoisonDamageReturnV  [ok]
// 0x080b18a0  (1603 bytes)  KNpcAttribModify::AddPhysicsDamageP  [ok]

// ============================================================================
// KNpcAttribModify::~KNpcAttribModify
// Address : 0x080aca10  |  Size: 5 bytes
// Symbol  : _ZN16KNpcAttribModifyD2Ev
// ============================================================================
/* DWARF original prototype: void ~KNpcAttribModify(KNpcAttribModify * this, int __in_chrg) */

void __thiscall KNpcAttribModify::~KNpcAttribModify(KNpcAttribModify *this,int __in_chrg)

{
  return;
}

// ============================================================================
// KNpcAttribModify::~KNpcAttribModify
// Address : 0x080aca20  |  Size: 5 bytes
// Symbol  : _ZN16KNpcAttribModifyD1Ev
// ============================================================================
/* DWARF original prototype: void ~KNpcAttribModify(KNpcAttribModify * this, int __in_chrg) */

void __thiscall KNpcAttribModify::~KNpcAttribModify(KNpcAttribModify *this,int __in_chrg)

{
  return;
}

// ============================================================================
// KNpcAttribModify::ModifyAttrib
// Address : 0x080aca30  |  Size: 125 bytes
// Symbol  : _ZN16KNpcAttribModify12ModifyAttribEP4KNpcS1_P12KMagicAttribi
// ============================================================================
/* DWARF original prototype: void ModifyAttrib(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic, BOOL bIsEndProcess) */

void __thiscall
KNpcAttribModify::ModifyAttrib
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic,BOOL bIsEndProcess
          )

{
  int iVar1;
  _func___thiscall_void_KNpcAttribModify_ptr_KNpc_ptr_KNpc_ptr_KMagicAttrib_ptr *p_Var2;
  
  if ((((pMagic != (KMagicAttrib *)0x0) && (pNpc != (KNpc *)0x0)) &&
      ((uint)pMagic->nAttribType < 0x102)) &&
     (this->ProcessFunc[pMagic->nAttribType].__pfn !=
      (_func___thiscall_void_KNpcAttribModify_ptr_KNpc_ptr_KNpc_ptr_KMagicAttrib_ptr *)0x0)) {
    this->m_bIsEndProcess = bIsEndProcess;
    iVar1 = pMagic->nAttribType;
    p_Var2 = this->ProcessFunc[iVar1].__pfn;
    if (((uint)p_Var2 & 1) != 0) {
      p_Var2 = *(_func___thiscall_void_KNpcAttribModify_ptr_KNpc_ptr_KNpc_ptr_KMagicAttrib_ptr **)
                (p_Var2 + *(int *)((int)this->ProcessFunc + this->ProcessFunc[iVar1].__delta + -4) +
                          -1);
    }
    (*p_Var2)((KNpcAttribModify *)((int)this->ProcessFunc + this->ProcessFunc[iVar1].__delta + -4),
              pLauncher,pNpc,pMagic);
    this->m_bIsEndProcess = 0;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::BadStatusTimeReduceV
// Address : 0x080acab0  |  Size: 5 bytes
// Symbol  : _ZN16KNpcAttribModify20BadStatusTimeReduceVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void BadStatusTimeReduceV(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::BadStatusTimeReduceV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  return;
}

// ============================================================================
// KNpcAttribModify::BurnTimeReduceP
// Address : 0x080acac0  |  Size: 5 bytes
// Symbol  : _ZN16KNpcAttribModify15BurnTimeReducePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void BurnTimeReduceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::BurnTimeReduceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  return;
}

// ============================================================================
// KNpcAttribModify::SetNotAddPKValue
// Address : 0x080acad0  |  Size: 68 bytes
// Symbol  : _ZN16KNpcAttribModify16SetNotAddPKValueEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void SetNotAddPKValue(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::SetNotAddPKValue
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  DWORD DVar2;
  KPlayer *pKVar3;
  
  pKVar3 = ::::Player;
  if ((pNpc->m_Kind == 1) && (iVar1 = pNpc->m_nPlayerIdx, 0 < iVar1)) {
    DVar2 = pMagic->nValue[0];
    ::::Player[iVar1].m_dwNotAddPkValueRate = 0;
    if (0 < (int)DVar2) {
      pKVar3[iVar1].m_dwNotAddPkValueRate = DVar2;
      return;
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::AddBossDamagePrecent
// Address : 0x080acb20  |  Size: 28 bytes
// Symbol  : _ZN16KNpcAttribModify20AddBossDamagePrecentEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddBossDamagePrecent(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddBossDamagePrecent
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  DWORD DVar1;
  
  DVar1 = pMagic->nValue[0];
  pNpc->m_dwAddBossDamagePrecent = 0;
  if (0 < (int)DVar1) {
    pNpc->m_dwAddBossDamagePrecent = DVar1;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::SeriesEnhanceP
// Address : 0x080acb40  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify14SeriesEnhancePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void SeriesEnhanceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::SeriesEnhanceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentSeriesEnhance = pNpc->m_CurrentSeriesEnhance + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::SeriesResP
// Address : 0x080acb60  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify10SeriesResPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void SeriesResP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::SeriesResP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentSeriesResist = pNpc->m_CurrentSeriesResist + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::DynamicMagicShieldV
// Address : 0x080acb80  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify19DynamicMagicShieldVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void DynamicMagicShieldV(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::DynamicMagicShieldV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentDynamicMagicShield = pNpc->m_CurrentDynamicMagicShield + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::NoChangedMoveSpeed
// Address : 0x080acba0  |  Size: 46 bytes
// Symbol  : _ZN16KNpcAttribModify18NoChangedMoveSpeedEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void NoChangedMoveSpeed(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::NoChangedMoveSpeed
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
                    /* Unresolved local var: int nNoChangeSpeed@[???] */
  pNpc->m_nCurNoChangedMoveSpeed =
       pNpc->m_nCurNoChangedMoveSpeed - (pMagic->nValue[0] * pNpc->m_nNoChangedMoveSpeed) / 100;
  return;
}

// ============================================================================
// KNpcAttribModify::IgnoreDamage
// Address : 0x080acbd0  |  Size: 28 bytes
// Symbol  : _ZN16KNpcAttribModify12IgnoreDamageEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void IgnoreDamage(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::IgnoreDamage
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_bIgnoreDamage = (uint)(0 < pMagic->nValue[0]);
  return;
}

// ============================================================================
// KNpcAttribModify::PoisonResYanP
// Address : 0x080acbf0  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify13PoisonResYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PoisonResYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PoisonResYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPoisonResist_Yan = pNpc->m_CurrentPoisonResist_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::FireResYanP
// Address : 0x080acc10  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify11FireResYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FireResYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FireResYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFireResist_Yan = pNpc->m_CurrentFireResist_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::LightingResYanP
// Address : 0x080acc30  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify15LightingResYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LightingResYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LightingResYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLightResist_Yan = pNpc->m_CurrentLightResist_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::PhysicsResYanP
// Address : 0x080acc50  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify14PhysicsResYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PhysicsResYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PhysicsResYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPhysicsResist_Yan = pNpc->m_CurrentPhysicsResist_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::ColdrResYanP
// Address : 0x080acc70  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify12ColdrResYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ColdrResYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ColdrResYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentColdResist_Yan = pNpc->m_CurrentColdResist_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::SorbDamageYanP
// Address : 0x080acc90  |  Size: 64 bytes
// Symbol  : _ZN16KNpcAttribModify14SorbDamageYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void SorbDamageYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::SorbDamageYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  iVar1 = pNpc->m_CurrentSorbDamagePercent_Yan + pMagic->nValue[0];
  pNpc->m_CurrentSorbDamagePercent_Yan = iVar1;
  if (iVar1 < 0x1f5) {
    if (iVar1 < 0) {
      pNpc->m_CurrentSorbDamagePercent_Yan = 0;
      return;
    }
  }
  else {
    pNpc->m_CurrentSorbDamagePercent_Yan = 500;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::AttackSpeedYanV
// Address : 0x080accd0  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify15AttackSpeedYanVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AttackSpeedYanV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AttackSpeedYanV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentAttackSpeed_Yan = pNpc->m_CurrentAttackSpeed_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::CastSpeedYanV
// Address : 0x080accf0  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify13CastSpeedYanVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void CastSpeedYanV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::CastSpeedYanV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentCastSpeed_Yan = pNpc->m_CurrentCastSpeed_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::AllResYanP
// Address : 0x080acd10  |  Size: 56 bytes
// Symbol  : _ZN16KNpcAttribModify10AllResYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AllResYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AllResYanP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFireResist_Yan = pNpc->m_CurrentFireResist_Yan + pMagic->nValue[0];
  pNpc->m_CurrentColdResist_Yan = pNpc->m_CurrentColdResist_Yan + pMagic->nValue[0];
  pNpc->m_CurrentLightResist_Yan = pNpc->m_CurrentLightResist_Yan + pMagic->nValue[0];
  pNpc->m_CurrentPoisonResist_Yan = pNpc->m_CurrentPoisonResist_Yan + pMagic->nValue[0];
  pNpc->m_CurrentPhysicsResist_Yan = pNpc->m_CurrentPhysicsResist_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::SkillEnhanceP
// Address : 0x080acd50  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify13SkillEnhancePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void SkillEnhanceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::SkillEnhanceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_nSkillEnhance = pNpc->m_nSkillEnhance + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::MagicDamageP
// Address : 0x080acd70  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify12MagicDamagePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicDamageP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicDamageP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_nMagicDamageP = pNpc->m_nMagicDamageP + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::FastHitRecoverYanV
// Address : 0x080acd90  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify18FastHitRecoverYanVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FastHitRecoverYanV(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FastHitRecoverYanV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentHitRecover_Yan = pNpc->m_CurrentHitRecover_Yan + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::FiveElementsEnhanceV
// Address : 0x080acdb0  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify20FiveElementsEnhanceVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FiveElementsEnhanceV(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FiveElementsEnhanceV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFiveElementsEnhance = pNpc->m_CurrentFiveElementsEnhance + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::FiveElementsResistV
// Address : 0x080acdd0  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify19FiveElementsResistVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FiveElementsResistV(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FiveElementsResistV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFiveElementsResist = pNpc->m_CurrentFiveElementsResist + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::AddDamageV
// Address : 0x080acdf0  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify10AddDamageVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddDamageV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddDamageV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentDamageRate = pNpc->m_CurrentDamageRate + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::ForbitAttack
// Address : 0x080ace10  |  Size: 22 bytes
// Symbol  : _ZN16KNpcAttribModify12ForbitAttackEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ForbitAttack(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ForbitAttack
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_bForbitAttack = pMagic->nValue[0] == 1;
  return;
}

// ============================================================================
// KNpcAttribModify::FrozenAction
// Address : 0x080ace30  |  Size: 22 bytes
// Symbol  : _ZN16KNpcAttribModify12FrozenActionEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FrozenAction(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FrozenAction
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_bFrozenAction = pMagic->nValue[0] == 1;
  return;
}

// ============================================================================
// KNpcAttribModify::ForbitTakeMedicine
// Address : 0x080ace50  |  Size: 22 bytes
// Symbol  : _ZN16KNpcAttribModify18ForbitTakeMedicineEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ForbitTakeMedicine(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ForbitTakeMedicine
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_bForbitTakeMedicine = pMagic->nValue[0] == 1;
  return;
}

// ============================================================================
// KNpcAttribModify::Invincibility
// Address : 0x080ace70  |  Size: 22 bytes
// Symbol  : _ZN16KNpcAttribModify13InvincibilityEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Invincibility(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Invincibility
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_bInvincibility = pMagic->nValue[0] == 1;
  return;
}

// ============================================================================
// KNpcAttribModify::PkPunishWeaken
// Address : 0x080ace90  |  Size: 52 bytes
// Symbol  : _ZN16KNpcAttribModify14PkPunishWeakenEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PkPunishWeaken(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PkPunishWeaken
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    ::::Player[pNpc->m_nPlayerIdx].m_nPkPunishWeaken =
         ::::Player[pNpc->m_nPlayerIdx].m_nPkPunishWeaken + pMagic->nValue[0];
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::PkPunishEnhance
// Address : 0x080aced0  |  Size: 52 bytes
// Symbol  : _ZN16KNpcAttribModify15PkPunishEnhanceEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PkPunishEnhance(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PkPunishEnhance
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    ::::Player[pNpc->m_nPlayerIdx].m_nPkPunishEnhance =
         ::::Player[pNpc->m_nPlayerIdx].m_nPkPunishEnhance + pMagic->nValue[0];
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_enhancehit_rate
// Address : 0x080acf20  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify35MagicAttrib_Process_enhancehit_rateEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_enhancehit_rate(KNpcAttribModify * this, KNpc
   * pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_enhancehit_rate
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentEnhanceHitRate = pNpc->m_CurrentEnhanceHitRate + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_block_rate
// Address : 0x080acf40  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify30MagicAttrib_Process_block_rateEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_block_rate(KNpcAttribModify * this, KNpc *
   pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_block_rate
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentBlockRate = pNpc->m_CurrentBlockRate + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_anti_hitrecover
// Address : 0x080acf60  |  Size: 32 bytes
// Symbol  : _ZN16KNpcAttribModify35MagicAttrib_Process_anti_hitrecoverEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_anti_hitrecover(KNpcAttribModify * this, KNpc
   * pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_anti_hitrecover
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  (pNpc->m_cAntiHitRecover).nData = (pNpc->m_cAntiHitRecover).nData + pMagic->nValue[0];
  (pNpc->m_cAntiHitRecover).nCurrentData = (pNpc->m_cAntiHitRecover).nData;
  return;
}

// ============================================================================
// KNpcAttribModify::SorbDamageP
// Address : 0x080acf80  |  Size: 64 bytes
// Symbol  : _ZN16KNpcAttribModify11SorbDamagePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void SorbDamageP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::SorbDamageP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  iVar1 = pNpc->m_CurrentSorbDamagePercent_Yin + pMagic->nValue[0];
  pNpc->m_CurrentSorbDamagePercent_Yin = iVar1;
  if (iVar1 < 0x1f5) {
    if (iVar1 < 0) {
      pNpc->m_CurrentSorbDamagePercent_Yin = 0;
      return;
    }
  }
  else {
    pNpc->m_CurrentSorbDamagePercent_Yin = 500;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::ReturnresP
// Address : 0x080acfc0  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify10ReturnresPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ReturnresP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ReturnresP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentReturnResist = pNpc->m_CurrentReturnResist + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::StaticMagicShieldV
// Address : 0x080acfe0  |  Size: 35 bytes
// Symbol  : _ZN16KNpcAttribModify18StaticMagicShieldVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StaticMagicShieldV(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StaticMagicShieldV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  uint uVar1;
  
  uVar1 = pNpc->m_CurrentStaticMagicShield + pMagic->nValue[0];
  pNpc->m_CurrentStaticMagicShield = uVar1 & ~((int)uVar1 >> 0x1f);
  return;
}

// ============================================================================
// KNpcAttribModify::Poison2DecManaP
// Address : 0x080ad010  |  Size: 20 bytes
// Symbol  : _ZN16KNpcAttribModify15Poison2DecManaPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Poison2DecManaP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Poison2DecManaP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPoison2Mana = pNpc->m_CurrentPoison2Mana + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::ListenMsg
// Address : 0x080ad050  |  Size: 112 bytes
// Symbol  : _ZN16KNpcAttribModify9ListenMsgEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ListenMsg(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ListenMsg(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  byte bVar1;
  int iVar2;
  
  if (pNpc->m_Kind == 1) {
    if (pMagic->nValue[0] < 1) {
      iVar2 = KNpc::GetPlayerIdx(pNpc);
      bVar1 = -(char)pMagic->nValue[0] & 0x1f;
      ::::Player[iVar2].m_ListenMsgInfo =
           ::::Player[iVar2].m_ListenMsgInfo & (-2 << bVar1 | 0xfffffffeU >> 0x20 - bVar1);
      return;
    }
    iVar2 = KNpc::GetPlayerIdx(pNpc);
    ::::Player[iVar2].m_ListenMsgInfo =
         ::::Player[iVar2].m_ListenMsgInfo | 1 << ((byte)pMagic->nValue[0] & 0x1f);
  }
  return;
}

// ============================================================================
// KNpcAttribModify::ManaMaxYanP
// Address : 0x080ad0c0  |  Size: 53 bytes
// Symbol  : _ZN16KNpcAttribModify11ManaMaxYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ManaMaxYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ManaMaxYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentManaMax_Yan =
       pNpc->m_CurrentManaMax_Yan + (pMagic->nValue[0] * pNpc->m_ManaMax) / 100;
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::ManaMaxYanV
// Address : 0x080ad100  |  Size: 27 bytes
// Symbol  : _ZN16KNpcAttribModify11ManaMaxYanVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ManaMaxYanV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ManaMaxYanV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentManaMax_Yan = pNpc->m_CurrentManaMax_Yan + pMagic->nValue[0];
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::LifeMaxYanP
// Address : 0x080ad120  |  Size: 53 bytes
// Symbol  : _ZN16KNpcAttribModify11LifeMaxYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LifeMaxYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LifeMaxYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLifeMax_Yan =
       pNpc->m_CurrentLifeMax_Yan + (pMagic->nValue[0] * pNpc->m_LifeMax) / 100;
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::LifeMaxYanV
// Address : 0x080ad160  |  Size: 27 bytes
// Symbol  : _ZN16KNpcAttribModify11LifeMaxYanVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LifeMaxYanV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LifeMaxYanV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLifeMax_Yan = pNpc->m_CurrentLifeMax_Yan + pMagic->nValue[0];
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::Enhance723MissP
// Address : 0x080ad180  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify15Enhance723MissPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Enhance723MissP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Enhance723MissP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpc::AddSkillEnhance(pNpc,0x2d3,0x15,0,pMagic->nValue[0],1,pMagic);
  return;
}

// ============================================================================
// KNpcAttribModify::Enhance717Auto
// Address : 0x080ad1d0  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify14Enhance717AutoEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Enhance717Auto(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Enhance717Auto
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpc::AddSkillEnhance(pNpc,0x2cd,0xc4,2,pMagic->nValue[0],1,pMagic);
  return;
}

// ============================================================================
// KNpcAttribModify::Enhance714Auto
// Address : 0x080ad220  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify14Enhance714AutoEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Enhance714Auto(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Enhance714Auto
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpc::AddSkillEnhance(pNpc,0x2ca,0xc4,2,pMagic->nValue[0],1,pMagic);
  return;
}

// ============================================================================
// KNpcAttribModify::Enhance711Auto
// Address : 0x080ad270  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify14Enhance711AutoEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Enhance711Auto(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Enhance711Auto
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpc::AddSkillEnhance(pNpc,0x2c7,0xc4,2,pMagic->nValue[0],1,pMagic);
  return;
}

// ============================================================================
// KNpcAttribModify::Enhance93LifeV
// Address : 0x080ad2c0  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify14Enhance93LifeVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Enhance93LifeV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Enhance93LifeV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpc::AddSkillEnhance(pNpc,0x5d,0x58,0,pMagic->nValue[0],0,pMagic);
  return;
}

// ============================================================================
// KNpcAttribModify::Enhance708LifeP
// Address : 0x080ad310  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify15Enhance708LifePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Enhance708LifeP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Enhance708LifeP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpc::AddSkillEnhance(pNpc,0x2c4,0xbe,0,pMagic->nValue[0],1,pMagic);
  return;
}

// ============================================================================
// KNpcAttribModify::Enhance709Auto
// Address : 0x080ad360  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify14Enhance709AutoEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Enhance709Auto(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Enhance709Auto
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpc::AddSkillEnhance(pNpc,0x2c5,0xc3,2,pMagic->nValue[0],1,pMagic);
  return;
}

// ============================================================================
// KNpcAttribModify::DecPerCastTime
// Address : 0x080ad3b0  |  Size: 70 bytes
// Symbol  : _ZN16KNpcAttribModify14DecPerCastTimeEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void DecPerCastTime(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::DecPerCastTime
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  uint uVar1;
  
                    /* Unresolved local var: int nSkillId@[???]
                       Unresolved local var: int nTime@[???] */
  uVar1 = pMagic->nValue[2] >> 0x1f;
  KNpc::AddSkillEnhance
            (pNpc,(pMagic->nValue[2] ^ uVar1) - uVar1,3,pMagic->nValue[0],pMagic->nValue[0],0,pMagic
            );
  return;
}

// ============================================================================
// KNpcAttribModify::DecPerCastTimeHorse
// Address : 0x080ad400  |  Size: 114 bytes
// Symbol  : _ZN16KNpcAttribModify19DecPerCastTimeHorseEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void DecPerCastTimeHorse(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::DecPerCastTimeHorse
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  uint nValue;
  int nSkillId;
  int nIndex;
  
                    /* Unresolved local var: int nSkillId@[???]
                       Unresolved local var: int nTime@[???]
                       Unresolved local var: int nOnHourseTime@[???]
                       Unresolved local var: int nNormalTime@[???] */
  if (this->m_bIsEndProcess == 0) {
    nSkillId = pMagic->nValue[2];
    nValue = pMagic->nValue[0] & 0xff;
    nIndex = pMagic->nValue[0] >> 8;
  }
  else {
    nSkillId = -pMagic->nValue[2];
    nIndex = -(-pMagic->nValue[0] >> 8);
    nValue = -(-pMagic->nValue[0] & 0xffU);
  }
  KNpc::AddSkillEnhance(pNpc,nSkillId,3,nIndex,nValue,0,pMagic);
  return;
}

// ============================================================================
// KNpcAttribModify::IgnoreNegativeStateP
// Address : 0x080ad480  |  Size: 97 bytes
// Symbol  : _ZN16KNpcAttribModify20IgnoreNegativeStatePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void IgnoreNegativeStateP(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::IgnoreNegativeStateP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if (this->m_bIsEndProcess == 0) {
    KNpc::ClearStateSkillEffect(pNpc,0,1,1,0);
    (pNpc->m_StunState).nTime = 0;
    (pNpc->m_FreezeState).nTime = 0;
  }
  pNpc->m_CurrentIgnoreNegativeStatePercent =
       pNpc->m_CurrentIgnoreNegativeStatePercent + pMagic->nValue[0];
  return;
}

// ============================================================================
// KNpcAttribModify::RandMove
// Address : 0x080ad4f0  |  Size: 66 bytes
// Symbol  : _ZN16KNpcAttribModify8RandMoveEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void RandMove(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::RandMove(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  iVar1 = pNpc->m_nRandMove + pMagic->nValue[0];
  pNpc->m_nRandMove = iVar1;
  if (pNpc->m_AiMode == 10) {
    return;
  }
  if (iVar1 == 0) {
    KNpc::SetProcessAI(pNpc);
    return;
  }
  KNpc::ClearProcessAI(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::AutoDeathSkill
// Address : 0x080ad540  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify14AutoDeathSkillEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AutoDeathSkill(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AutoDeathSkill
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  uint uVar1;
  
  uVar1 = pMagic->nValue[0] >> 0x1f;
  KSkillAutoCast::AddSkill
            (&pNpc->m_cAutoDeathSkills,(uVar1 ^ pMagic->nValue[0]) - uVar1,pMagic->nValue[2],0);
  return;
}

// ============================================================================
// KNpcAttribModify::AutoRescueSkill
// Address : 0x080ad580  |  Size: 60 bytes
// Symbol  : _ZN16KNpcAttribModify15AutoRescueSkillEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AutoRescueSkill(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AutoRescueSkill
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  uint uVar1;
  
  uVar1 = pMagic->nValue[0] >> 0x1f;
  KSkillAutoCast::AddSkill
            (&pNpc->m_cAutoRescueSkills,(uVar1 ^ pMagic->nValue[0]) - uVar1,pMagic->nValue[2],
             (uint)(pMagic->nValue[1] == 1));
  return;
}

// ============================================================================
// KNpcAttribModify::AutoAttackSkill
// Address : 0x080ad5c0  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify15AutoAttackSkillEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AutoAttackSkill(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AutoAttackSkill
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  uint uVar1;
  
  uVar1 = pMagic->nValue[0] >> 0x1f;
  KSkillAutoCast::AddSkill
            (&pNpc->m_cAutoAttackSkills,(uVar1 ^ pMagic->nValue[0]) - uVar1,pMagic->nValue[2],0);
  return;
}

// ============================================================================
// KNpcAttribModify::AutoReplySkill
// Address : 0x080ad600  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify14AutoReplySkillEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AutoReplySkill(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AutoReplySkill
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  uint uVar1;
  
  uVar1 = pMagic->nValue[0] >> 0x1f;
  KSkillAutoCast::AddSkill
            (&pNpc->m_cAutoReplySkills,(uVar1 ^ pMagic->nValue[0]) - uVar1,pMagic->nValue[2],0);
  return;
}

// ============================================================================
// KNpcAttribModify::StatusImmunityB
// Address : 0x080ad640  |  Size: 53 bytes
// Symbol  : _ZN16KNpcAttribModify15StatusImmunityBEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StatusImmunityB(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StatusImmunityB
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentStatusImmunity = (uint)(0 < pMagic->nValue[0]);
  g_DebugLog(::::L_NPCATTRIBM_78);
  return;
}

// ============================================================================
// KNpcAttribModify::AddPoisonMagicV
// Address : 0x080ad680  |  Size: 134 bytes
// Symbol  : _ZN16KNpcAttribModify15AddPoisonMagicVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddPoisonMagicV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddPoisonMagicV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  iVar1 = (pNpc->m_MagicPoisonDamage).nValue[0] + pMagic->nValue[0];
  (pNpc->m_MagicPoisonDamage).nValue[0] = iVar1;
  if (iVar1 < 1) {
    iVar1 = 0;
    (pNpc->m_MagicPoisonDamage).nValue[0] = 0;
    (pNpc->m_MagicPoisonDamage).nValue[1] = 0;
    (pNpc->m_MagicPoisonDamage).nValue[2] = 0;
  }
  else {
    (pNpc->m_MagicPoisonDamage).nValue[1] = 0x3c;
    (pNpc->m_MagicPoisonDamage).nValue[2] = 10;
  }
  g_DebugLog(::::L_NPCATTRIBM_8,pNpc->Name,(pNpc->m_MagicPoisonDamage).nValue[2],iVar1,
             (pNpc->m_MagicPoisonDamage).nValue[1]);
  return;
}

// ============================================================================
// KNpcAttribModify::AddPhysicsMagicV
// Address : 0x080ad710  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify16AddPhysicsMagicVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddPhysicsMagicV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddPhysicsMagicV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int *piVar1;
  
  piVar1 = (pNpc->m_MagicPhysicsDamage).nValue;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  piVar1 = (pNpc->m_MagicPhysicsDamage).nValue + 2;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_77);
  return;
}

// ============================================================================
// KNpcAttribModify::AddLightingMagicV
// Address : 0x080ad750  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify17AddLightingMagicVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddLightingMagicV(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddLightingMagicV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int *piVar1;
  
  piVar1 = (pNpc->m_MagicLightDamage).nValue;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  piVar1 = (pNpc->m_MagicLightDamage).nValue + 2;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_2);
  return;
}

// ============================================================================
// KNpcAttribModify::AddFireMagicV
// Address : 0x080ad790  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify13AddFireMagicVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddFireMagicV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddFireMagicV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int *piVar1;
  
  piVar1 = (pNpc->m_MagicFireDamage).nValue;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  piVar1 = (pNpc->m_MagicFireDamage).nValue + 2;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_1);
  return;
}

// ============================================================================
// KNpcAttribModify::AddColdMagicV
// Address : 0x080ad7d0  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify13AddColdMagicVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddColdMagicV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddColdMagicV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int *piVar1;
  
  piVar1 = (pNpc->m_MagicColdDamage).nValue;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  piVar1 = (pNpc->m_MagicColdDamage).nValue + 2;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_0);
  return;
}

// ============================================================================
// KNpcAttribModify::StunP
// Address : 0x080ad810  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify5StunPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StunP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StunP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFatallyStrike = pNpc->m_CurrentFatallyStrike + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_17);
  return;
}

// ============================================================================
// KNpcAttribModify::FatallyStrikeResP
// Address : 0x080ad840  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify17FatallyStrikeResPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FatallyStrikeResP(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FatallyStrikeResP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFatallyStrikeRes = pNpc->m_CurrentFatallyStrikeRes + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_76);
  return;
}

// ============================================================================
// KNpcAttribModify::FatallyStrikeP
// Address : 0x080ad870  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify14FatallyStrikePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FatallyStrikeP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FatallyStrikeP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentStunStrike = pNpc->m_CurrentStunStrike + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_75);
  return;
}

// ============================================================================
// KNpcAttribModify::AllResMaxP
// Address : 0x080ad8a0  |  Size: 82 bytes
// Symbol  : _ZN16KNpcAttribModify10AllResMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AllResMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AllResMaxP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFireResistMax = pNpc->m_CurrentFireResistMax + pMagic->nValue[0];
  pNpc->m_CurrentColdResistMax = pNpc->m_CurrentColdResistMax + pMagic->nValue[0];
  pNpc->m_CurrentLightResistMax = pNpc->m_CurrentLightResistMax + pMagic->nValue[0];
  pNpc->m_CurrentPoisonResistMax = pNpc->m_CurrentPoisonResistMax + pMagic->nValue[0];
  pNpc->m_CurrentPhysicsResistMax = pNpc->m_CurrentPhysicsResistMax + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_74);
  return;
}

// ============================================================================
// KNpcAttribModify::PoisonResMaxP
// Address : 0x080ad900  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify13PoisonResMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PoisonResMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PoisonResMaxP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPoisonResistMax = pNpc->m_CurrentPoisonResistMax + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_73);
  return;
}

// ============================================================================
// KNpcAttribModify::LightingResMaxP
// Address : 0x080ad930  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify15LightingResMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LightingResMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LightingResMaxP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLightResistMax = pNpc->m_CurrentLightResistMax + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_72);
  return;
}

// ============================================================================
// KNpcAttribModify::FireResMaxP
// Address : 0x080ad960  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify11FireResMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FireResMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FireResMaxP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFireResistMax = pNpc->m_CurrentFireResistMax + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_71);
  return;
}

// ============================================================================
// KNpcAttribModify::ColdResMaxP
// Address : 0x080ad990  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify11ColdResMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ColdResMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ColdResMaxP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentColdResistMax = pNpc->m_CurrentColdResistMax + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_70);
  return;
}

// ============================================================================
// KNpcAttribModify::PhysicsResMaxP
// Address : 0x080ad9c0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify14PhysicsResMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PhysicsResMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PhysicsResMaxP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPhysicsResistMax = pNpc->m_CurrentPhysicsResistMax + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_69);
  return;
}

// ============================================================================
// KNpcAttribModify::ManaPotionV
// Address : 0x080ad9f0  |  Size: 147 bytes
// Symbol  : _ZN16KNpcAttribModify11ManaPotionVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ManaPotionV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ManaPotionV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  
                    /* Unresolved local var: int nX1@[???]
                       Unresolved local var: int nY1@[???]
                       Unresolved local var: int nX2@[???]
                       Unresolved local var: int nY2@[???] */
  iVar1 = pMagic->nValue[1];
  if (iVar1 < 1) {
    return;
  }
  iVar2 = (pNpc->m_ManaState).nTime;
  iVar3 = pMagic->nValue[0];
  iVar4 = iVar2;
  if (iVar2 < iVar1) {
    iVar4 = iVar1;
  }
  (pNpc->m_ManaState).nTime = iVar4;
  (pNpc->m_ManaState).nValue[0] = (iVar3 * iVar1 + iVar2 * (pNpc->m_ManaState).nValue[0]) / iVar4;
  g_DebugLog(::::L_NPCATTRIBM_68);
  return;
}

// ============================================================================
// KNpcAttribModify::LifePotionV
// Address : 0x080ada90  |  Size: 147 bytes
// Symbol  : _ZN16KNpcAttribModify11LifePotionVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LifePotionV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LifePotionV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  
                    /* Unresolved local var: int nX1@[???]
                       Unresolved local var: int nY1@[???]
                       Unresolved local var: int nX2@[???]
                       Unresolved local var: int nY2@[???] */
  iVar1 = pMagic->nValue[1];
  if (iVar1 < 1) {
    return;
  }
  iVar2 = (pNpc->m_LifeState).nTime;
  iVar3 = pMagic->nValue[0];
  iVar4 = iVar2;
  if (iVar2 < iVar1) {
    iVar4 = iVar1;
  }
  (pNpc->m_LifeState).nTime = iVar4;
  (pNpc->m_LifeState).nValue[0] = (iVar3 * iVar1 + iVar2 * (pNpc->m_LifeState).nValue[0]) / iVar4;
  g_DebugLog(::::L_NPCATTRIBM_67);
  return;
}

// ============================================================================
// KNpcAttribModify::PoisonEnhanceP
// Address : 0x080adb30  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify14PoisonEnhancePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PoisonEnhanceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PoisonEnhanceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPoisonEnhance = pNpc->m_CurrentPoisonEnhance + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_66);
  return;
}

// ============================================================================
// KNpcAttribModify::LightingEnhanceP
// Address : 0x080adb60  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify16LightingEnhancePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LightingEnhanceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LightingEnhanceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLightEnhance = pNpc->m_CurrentLightEnhance + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_65);
  return;
}

// ============================================================================
// KNpcAttribModify::FireEnhanceP
// Address : 0x080adb90  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify12FireEnhancePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FireEnhanceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FireEnhanceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFireEnhance = pNpc->m_CurrentFireEnhance + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_64);
  return;
}

// ============================================================================
// KNpcAttribModify::ColdEnhanceP
// Address : 0x080adbc0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify12ColdEnhancePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ColdEnhanceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ColdEnhanceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentColdEnhance = pNpc->m_CurrentColdEnhance + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_63);
  return;
}

// ============================================================================
// KNpcAttribModify::ArmorDefenseV
// Address : 0x080adbf0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify13ArmorDefenseVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ArmorDefenseV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ArmorDefenseV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentDefend = pNpc->m_CurrentDefend + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_62);
  return;
}

// ============================================================================
// KNpcAttribModify::FireresP
// Address : 0x080adc20  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify8FireresPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FireresP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FireresP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFireResist_Yin = pNpc->m_CurrentFireResist_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_61);
  return;
}

// ============================================================================
// KNpcAttribModify::WoodSkillV
// Address : 0x080adc50  |  Size: 38 bytes
// Symbol  : _ZN16KNpcAttribModify10WoodSkillVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void WoodSkillV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::WoodSkillV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  g_DebugLog(::::L_NPCATTRIBM_60);
  return;
}

// ============================================================================
// KNpcAttribModify::WaterSkillV
// Address : 0x080adc80  |  Size: 38 bytes
// Symbol  : _ZN16KNpcAttribModify11WaterSkillVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void WaterSkillV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::WaterSkillV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  g_DebugLog(::::L_NPCATTRIBM_59);
  return;
}

// ============================================================================
// KNpcAttribModify::VisionRadiusP
// Address : 0x080adcb0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify13VisionRadiusPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void VisionRadiusP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::VisionRadiusP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentVisionRadius = pNpc->m_CurrentVisionRadius + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_57);
  return;
}

// ============================================================================
// KNpcAttribModify::StunTimeReduceP
// Address : 0x080adce0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify15StunTimeReducePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StunTimeReduceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StunTimeReduceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentStunTimeReducePercent = pNpc->m_CurrentStunTimeReducePercent + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_56);
  return;
}

// ============================================================================
// KNpcAttribModify::StealStaminaP
// Address : 0x080add10  |  Size: 56 bytes
// Symbol  : _ZN16KNpcAttribModify13StealStaminaPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StealStaminaP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StealStaminaP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentStaminaStolen = pNpc->m_CurrentStaminaStolen + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_54);
  return;
}

// ============================================================================
// KNpcAttribModify::StealManaP
// Address : 0x080add50  |  Size: 56 bytes
// Symbol  : _ZN16KNpcAttribModify10StealManaPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StealManaP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StealManaP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentManaStolen = pNpc->m_CurrentManaStolen + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_53);
  return;
}

// ============================================================================
// KNpcAttribModify::StealLifeP
// Address : 0x080add90  |  Size: 56 bytes
// Symbol  : _ZN16KNpcAttribModify10StealLifePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StealLifeP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StealLifeP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLifeStolen = pNpc->m_CurrentLifeStolen + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_52);
  return;
}

// ============================================================================
// KNpcAttribModify::StaminaV
// Address : 0x080addd0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify8StaminaVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StaminaV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StaminaV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentStamina = pNpc->m_CurrentStamina + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_51);
  return;
}

// ============================================================================
// KNpcAttribModify::StaminaReplenishV
// Address : 0x080ade00  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify17StaminaReplenishVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StaminaReplenishV(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StaminaReplenishV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentStaminaGain = pNpc->m_CurrentStaminaGain + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_50);
  return;
}

// ============================================================================
// KNpcAttribModify::StaminaMaxV
// Address : 0x080ade30  |  Size: 119 bytes
// Symbol  : _ZN16KNpcAttribModify11StaminaMaxVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StaminaMaxV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StaminaMaxV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  iVar1 = pNpc->m_CurrentStaminaMax + pMagic->nValue[0];
  pNpc->m_CurrentStaminaMax = iVar1;
  iVar1 = (iVar1 * ::::NpcSet.m_nStaminaSitAdd) / 1000;
  pNpc->m_nCurStaminaSitAdd = iVar1;
  if (iVar1 < 1) {
    pNpc->m_nCurStaminaSitAdd = 1;
  }
  g_DebugLog(::::L_NPCATTRIBM_49,pNpc->Name,pMagic->nValue[0]);
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::StaminaMaxP
// Address : 0x080adeb0  |  Size: 181 bytes
// Symbol  : _ZN16KNpcAttribModify11StaminaMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StaminaMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StaminaMaxP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  iVar1 = (pMagic->nValue[0] * pNpc->m_StaminaMax) / 100 + pNpc->m_CurrentStaminaMax;
  pNpc->m_CurrentStaminaMax = iVar1;
  iVar1 = (iVar1 * ::::NpcSet.m_nStaminaSitAdd) / 1000;
  pNpc->m_nCurStaminaSitAdd = iVar1;
  if (iVar1 < 1) {
    pNpc->m_nCurStaminaSitAdd = 1;
  }
  g_DebugLog(::::L_NPCATTRIBM_48,pNpc->Name,pMagic->nValue[0],
             (pMagic->nValue[0] * pNpc->m_StaminaMax) / 100);
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::SlowMissleB
// Address : 0x080adf70  |  Size: 53 bytes
// Symbol  : _ZN16KNpcAttribModify11SlowMissleBEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void SlowMissleB(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::SlowMissleB
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentSlowMissle = (uint)(0 < pMagic->nValue[0]);
  g_DebugLog(::::L_NPCATTRIBM_47);
  return;
}

// ============================================================================
// KNpcAttribModify::RangeDamageReturnP
// Address : 0x080adfb0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify18RangeDamageReturnPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void RangeDamageReturnP(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::RangeDamageReturnP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentRangeDmgRetPercent = pNpc->m_CurrentRangeDmgRetPercent + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_46);
  return;
}

// ============================================================================
// KNpcAttribModify::RangeDamageReturnV
// Address : 0x080adfe0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify18RangeDamageReturnVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void RangeDamageReturnV(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::RangeDamageReturnV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentRangeDmgRet = pNpc->m_CurrentRangeDmgRet + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_45);
  return;
}

// ============================================================================
// KNpcAttribModify::PoisonTimeReduceP
// Address : 0x080ae010  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify17PoisonTimeReducePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PoisonTimeReduceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PoisonTimeReduceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPoisonTimeReducePercent =
       pNpc->m_CurrentPoisonTimeReducePercent + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_44);
  return;
}

// ============================================================================
// KNpcAttribModify::PoisonresP
// Address : 0x080ae040  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify10PoisonresPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PoisonresP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PoisonresP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPoisonResist_Yin = pNpc->m_CurrentPoisonResist_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_43);
  return;
}

// ============================================================================
// KNpcAttribModify::PoisonDamageReduceV
// Address : 0x080ae070  |  Size: 67 bytes
// Symbol  : _ZN16KNpcAttribModify19PoisonDamageReduceVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PoisonDamageReduceV(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PoisonDamageReduceV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  iVar1 = (pNpc->m_PoisonState).nValue[0] - pMagic->nValue[0];
  (pNpc->m_PoisonState).nValue[0] = iVar1;
  if (iVar1 < 1) {
    (pNpc->m_PoisonState).nTime = 0;
  }
  g_DebugLog(::::L_NPCATTRIBM_42);
  return;
}

// ============================================================================
// KNpcAttribModify::Damage2AddManaP
// Address : 0x080ae0c0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify15Damage2AddManaPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Damage2AddManaP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Damage2AddManaP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentDamage2Mana = pNpc->m_CurrentDamage2Mana + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_41);
  return;
}

// ============================================================================
// KNpcAttribModify::PhysicsresP
// Address : 0x080ae0f0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify11PhysicsresPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PhysicsresP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PhysicsresP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentPhysicsResist_Yin = pNpc->m_CurrentPhysicsResist_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_40);
  return;
}

// ============================================================================
// KNpcAttribModify::MetalSkillV
// Address : 0x080ae120  |  Size: 38 bytes
// Symbol  : _ZN16KNpcAttribModify11MetalSkillVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MetalSkillV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MetalSkillV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  g_DebugLog(::::L_NPCATTRIBM_39);
  return;
}

// ============================================================================
// KNpcAttribModify::MeleeDamageReturnV
// Address : 0x080ae150  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify18MeleeDamageReturnVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MeleeDamageReturnV(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MeleeDamageReturnV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentMeleeDmgRet = pNpc->m_CurrentMeleeDmgRet + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_38);
  return;
}

// ============================================================================
// KNpcAttribModify::MeleeDamageReturnP
// Address : 0x080ae180  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify18MeleeDamageReturnPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MeleeDamageReturnP(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MeleeDamageReturnP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentMeleeDmgRetPercent = pNpc->m_CurrentMeleeDmgRetPercent + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_37);
  return;
}

// ============================================================================
// KNpcAttribModify::ManaShieldP
// Address : 0x080ae1b0  |  Size: 53 bytes
// Symbol  : _ZN16KNpcAttribModify11ManaShieldPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ManaShieldP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ManaShieldP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentManaShield = pNpc->m_CurrentManaShield + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_36);
  return;
}

// ============================================================================
// KNpcAttribModify::ManaV
// Address : 0x080ae1f0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify5ManaVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ManaV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ManaV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentMana = pNpc->m_CurrentMana + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_35);
  return;
}

// ============================================================================
// KNpcAttribModify::ManaReplenishV
// Address : 0x080ae220  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify14ManaReplenishVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ManaReplenishV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ManaReplenishV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentManaReplenish = pNpc->m_CurrentManaReplenish + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_34);
  return;
}

// ============================================================================
// KNpcAttribModify::ManaMaxV
// Address : 0x080ae250  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify8ManaMaxVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ManaMaxV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ManaMaxV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentManaMax_Yin = pNpc->m_CurrentManaMax_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_33,pNpc->Name,pMagic->nValue[0]);
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::ManaMaxP
// Address : 0x080ae2a0  |  Size: 132 bytes
// Symbol  : _ZN16KNpcAttribModify8ManaMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ManaMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ManaMaxP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentManaMax_Yin =
       pNpc->m_CurrentManaMax_Yin + (pMagic->nValue[0] * pNpc->m_ManaMax) / 100;
  g_DebugLog(::::L_NPCATTRIBM_32,pNpc->Name,pMagic->nValue[0],
             (pMagic->nValue[0] * pNpc->m_ManaMax) / 100);
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::LightingresP
// Address : 0x080ae330  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify12LightingresPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LightingresP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LightingresP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLightResist_Yin = pNpc->m_CurrentLightResist_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_30);
  return;
}

// ============================================================================
// KNpcAttribModify::LifeV
// Address : 0x080ae360  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify5LifeVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LifeV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LifeV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLife = pNpc->m_CurrentLife + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_29);
  return;
}

// ============================================================================
// KNpcAttribModify::LifeReplenishV
// Address : 0x080ae390  |  Size: 82 bytes
// Symbol  : _ZN16KNpcAttribModify14LifeReplenishVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LifeReplenishV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LifeReplenishV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  pNpc->m_CurrentLifeReplenish = pNpc->m_CurrentLifeReplenish + pMagic->nValue[0];
  if (this->m_bIsEndProcess == 0) {
    iVar1 = pMagic->nValue[0];
    if (-1 < iVar1) goto LAB_080ae3b2;
  }
  else {
    iVar1 = pMagic->nValue[0];
    if (iVar1 < 1) goto LAB_080ae3b2;
  }
  pNpc->m_CurrentLifeHurtReplenish = pNpc->m_CurrentLifeHurtReplenish + iVar1;
LAB_080ae3b2:
  g_DebugLog(::::L_NPCATTRIBM_28);
  return;
}

// ============================================================================
// KNpcAttribModify::LifeMaxV
// Address : 0x080ae3f0  |  Size: 65 bytes
// Symbol  : _ZN16KNpcAttribModify8LifeMaxVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LifeMaxV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LifeMaxV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLifeMax_Yin = pNpc->m_CurrentLifeMax_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_27,pNpc->Name,pMagic->nValue[0]);
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::LifeMaxP
// Address : 0x080ae440  |  Size: 132 bytes
// Symbol  : _ZN16KNpcAttribModify8LifeMaxPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LifeMaxP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LifeMaxP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentLifeMax_Yin =
       pNpc->m_CurrentLifeMax_Yin + (pMagic->nValue[0] * pNpc->m_LifeMax) / 100;
  g_DebugLog(::::L_NPCATTRIBM_26,pNpc->Name,pMagic->nValue[0],
             (pMagic->nValue[0] * pNpc->m_LifeMax) / 100);
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::KnockBackP
// Address : 0x080ae4d0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify10KnockBackPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void KnockBackP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::KnockBackP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentKnockBack = pNpc->m_CurrentKnockBack + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_25);
  return;
}

// ============================================================================
// KNpcAttribModify::FreezeTimeReduceP
// Address : 0x080ae500  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify17FreezeTimeReducePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FreezeTimeReduceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FreezeTimeReduceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFreezeTimeReducePercent =
       pNpc->m_CurrentFreezeTimeReducePercent + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_24);
  return;
}

// ============================================================================
// KNpcAttribModify::FireSkillV
// Address : 0x080ae530  |  Size: 38 bytes
// Symbol  : _ZN16KNpcAttribModify10FireSkillVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FireSkillV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FireSkillV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  g_DebugLog(::::L_NPCATTRIBM_23);
  return;
}

// ============================================================================
// KNpcAttribModify::FastHitRecoverV
// Address : 0x080ae560  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify15FastHitRecoverVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FastHitRecoverV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FastHitRecoverV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentHitRecover_Yin = pNpc->m_CurrentHitRecover_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_21);
  return;
}

// ============================================================================
// KNpcAttribModify::EarthSkillV
// Address : 0x080ae590  |  Size: 38 bytes
// Symbol  : _ZN16KNpcAttribModify11EarthSkillVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void EarthSkillV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::EarthSkillV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  g_DebugLog(::::L_NPCATTRIBM_19);
  return;
}

// ============================================================================
// KNpcAttribModify::DeadlyStrikeP
// Address : 0x080ae5c0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify13DeadlyStrikePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void DeadlyStrikeP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::DeadlyStrikeP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentDeadlyStrike = pNpc->m_CurrentDeadlyStrike + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_17);
  return;
}

// ============================================================================
// KNpcAttribModify::ColdresP
// Address : 0x080ae5f0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify8ColdresPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ColdresP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ColdresP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentColdResist_Yin = pNpc->m_CurrentColdResist_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_16);
  return;
}

// ============================================================================
// KNpcAttribModify::ChangeCampV
// Address : 0x080ae620  |  Size: 83 bytes
// Symbol  : _ZN16KNpcAttribModify11ChangeCampVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ChangeCampV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ChangeCampV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if (pNpc->m_Kind == 1) {
    return;
  }
  if (pMagic->nValue[0] - 1U < 6) {
    pNpc->m_CurrentCamp = pMagic->nValue[0];
  }
  else {
    pNpc->m_CurrentCamp = pNpc->m_Camp;
  }
  g_DebugLog(::::L_NPCATTRIBM_15);
  return;
}

// ============================================================================
// KNpcAttribModify::CastSpeedV
// Address : 0x080ae680  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify10CastSpeedVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void CastSpeedV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::CastSpeedV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentCastSpeed_Yin = pNpc->m_CurrentCastSpeed_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_14);
  return;
}

// ============================================================================
// KNpcAttribModify::AttackSpeedV
// Address : 0x080ae6b0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify12AttackSpeedVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AttackSpeedV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AttackSpeedV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentAttackSpeed_Yin = pNpc->m_CurrentAttackSpeed_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_13);
  return;
}

// ============================================================================
// KNpcAttribModify::AttackRatingV
// Address : 0x080ae6e0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify13AttackRatingVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AttackRatingV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AttackRatingV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentAttackRating = pNpc->m_CurrentAttackRating + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_10);
  return;
}

// ============================================================================
// KNpcAttribModify::AttackRatingP
// Address : 0x080ae710  |  Size: 121 bytes
// Symbol  : _ZN16KNpcAttribModify13AttackRatingPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AttackRatingP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AttackRatingP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentAttackRating =
       pNpc->m_CurrentAttackRating + (pMagic->nValue[0] * pNpc->m_AttackRating) / 100;
  g_DebugLog(::::L_NPCATTRIBM_12);
  return;
}

// ============================================================================
// KNpcAttribModify::AllresP
// Address : 0x080ae790  |  Size: 82 bytes
// Symbol  : _ZN16KNpcAttribModify7AllresPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AllresP(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AllresP(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentFireResist_Yin = pNpc->m_CurrentFireResist_Yin + pMagic->nValue[0];
  pNpc->m_CurrentColdResist_Yin = pNpc->m_CurrentColdResist_Yin + pMagic->nValue[0];
  pNpc->m_CurrentLightResist_Yin = pNpc->m_CurrentLightResist_Yin + pMagic->nValue[0];
  pNpc->m_CurrentPoisonResist_Yin = pNpc->m_CurrentPoisonResist_Yin + pMagic->nValue[0];
  pNpc->m_CurrentPhysicsResist_Yin = pNpc->m_CurrentPhysicsResist_Yin + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_10);
  return;
}

// ============================================================================
// KNpcAttribModify::AddPhysicsDamageV
// Address : 0x080ae7f0  |  Size: 47 bytes
// Symbol  : _ZN16KNpcAttribModify17AddPhysicsDamageVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddPhysicsDamageV(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddPhysicsDamageV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_CurrentAddPhysicsDamage = pNpc->m_CurrentAddPhysicsDamage + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_9);
  return;
}

// ============================================================================
// KNpcAttribModify::AddPoisonDamageV
// Address : 0x080ae820  |  Size: 134 bytes
// Symbol  : _ZN16KNpcAttribModify16AddPoisonDamageVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddPoisonDamageV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddPoisonDamageV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  iVar1 = (pNpc->m_CurrentPoisonDamage).nValue[0] + pMagic->nValue[0];
  (pNpc->m_CurrentPoisonDamage).nValue[0] = iVar1;
  if (iVar1 < 1) {
    iVar1 = 0;
    (pNpc->m_CurrentPoisonDamage).nValue[0] = 0;
    (pNpc->m_CurrentPoisonDamage).nValue[1] = 0;
    (pNpc->m_CurrentPoisonDamage).nValue[2] = 0;
  }
  else {
    (pNpc->m_CurrentPoisonDamage).nValue[1] = 0x3c;
    (pNpc->m_CurrentPoisonDamage).nValue[2] = 10;
  }
  g_DebugLog(::::L_NPCATTRIBM_8,pNpc->Name,(pNpc->m_CurrentPoisonDamage).nValue[2],iVar1,
             (pNpc->m_CurrentPoisonDamage).nValue[1]);
  return;
}

// ============================================================================
// KNpcAttribModify::AddLightingDamageV
// Address : 0x080ae8b0  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify18AddLightingDamageVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddLightingDamageV(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddLightingDamageV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int *piVar1;
  
  piVar1 = (pNpc->m_CurrentLightDamage).nValue;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  piVar1 = (pNpc->m_CurrentLightDamage).nValue + 2;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_2);
  return;
}

// ============================================================================
// KNpcAttribModify::AddFireDamageV
// Address : 0x080ae8f0  |  Size: 55 bytes
// Symbol  : _ZN16KNpcAttribModify14AddFireDamageVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddFireDamageV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddFireDamageV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int *piVar1;
  
  piVar1 = (pNpc->m_CurrentFireDamage).nValue;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  piVar1 = (pNpc->m_CurrentFireDamage).nValue + 2;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  g_DebugLog(::::L_NPCATTRIBM_1);
  return;
}

// ============================================================================
// KNpcAttribModify::AddColdDamageV
// Address : 0x080ae930  |  Size: 179 bytes
// Symbol  : _ZN16KNpcAttribModify14AddColdDamageVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddColdDamageV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddColdDamageV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  
  piVar1 = (pNpc->m_CurrentColdDamage).nValue;
  *piVar1 = *piVar1 + pMagic->nValue[0];
  iVar3 = (pNpc->m_CurrentColdDamage).nValue[0];
  iVar2 = (pNpc->m_CurrentColdDamage).nValue[2] + pMagic->nValue[0];
  (pNpc->m_CurrentColdDamage).nValue[2] = iVar2;
  if ((iVar3 < 1) || (iVar2 < 1)) {
    (pNpc->m_CurrentColdDamage).nValue[0] = 0;
    (pNpc->m_CurrentColdDamage).nValue[1] = 0;
    (pNpc->m_CurrentColdDamage).nValue[2] = 0;
  }
  else {
                    /* Unresolved local var: int nColdTime@[???] */
    iVar3 = (pMagic->nValue[0] / 10) * 4 + 10;
    if (iVar3 < 0x37) {
      if (iVar3 <= (pNpc->m_CurrentColdDamage).nValue[1]) goto LAB_080ae994;
    }
    else {
      iVar3 = 0x36;
      if (0x35 < (pNpc->m_CurrentColdDamage).nValue[1]) goto LAB_080ae994;
    }
    (pNpc->m_CurrentColdDamage).nValue[1] = iVar3;
  }
LAB_080ae994:
  g_DebugLog(::::L_NPCATTRIBM_0);
  return;
}

// ============================================================================
// KNpcAttribModify::PARTNER_LuckyV
// Address : 0x080ae9f0  |  Size: 85 bytes
// Symbol  : _ZN16KNpcAttribModify14PARTNER_LuckyVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PARTNER_LuckyV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PARTNER_LuckyV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  KFightPartner *pFightPartner;
  
  if ((pNpc->m_Kind == 2) && (pNpc->m_pPartner != (KPartner *)0x0)) {
    pFightPartner = (KFightPartner *)0x0;
    iVar1 = (**pNpc->m_pPartner->_vptr_KPartner)(pNpc->m_pPartner,1,&pFightPartner);
    if ((iVar1 != 0) && (pFightPartner != (KFightPartner *)0x0)) {
      pFightPartner->m_fCurLuckAttrib = (float)pMagic->nValue[0] + pFightPartner->m_fCurLuckAttrib;
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::ChangeFeature1
// Address : 0x080aea50  |  Size: 98 bytes
// Symbol  : _ZN16KNpcAttribModify14ChangeFeature1EP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ChangeFeature1(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ChangeFeature1
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpcFeature local_2c;
  
                    /* Unresolved local var: int nNpcSettingIdx@[???]
                       Unresolved local var: KNpcFeature nfNewFeature@[???] */
  local_2c.m_eFeaturePriority = feature_prior_disguise_mask;
  local_2c.m_eFeatureState = feature_state_disguise;
  local_2c.m_eAvailableTimeType = state_time_normal;
  local_2c.m_nNpcSettingIdx = pMagic->nValue[0];
  local_2c.m_nHelmType = 0;
  local_2c.m_nArmorType = 0;
  local_2c.m_nWeaponType = 0;
  local_2c.m_nHorseType = -1;
  local_2c.m_nMantleType = -1;
  local_2c.m_nAvailableTime = 0;
  KNpc::ChangeFeature(pNpc,&local_2c);
  return;
}

// ============================================================================
// KNpcAttribModify::AddStealFeatureSkill
// Address : 0x080aeac0  |  Size: 44 bytes
// Symbol  : _ZN16KNpcAttribModify20AddStealFeatureSkillEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddStealFeatureSkill(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddStealFeatureSkill
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KSkillList::AddTemporary
            (&pNpc->m_SkillList,pMagic->nValue[1],(uint)(0 < pMagic->nValue[1]) * 2 + -1);
  return;
}

// ============================================================================
// KNpcAttribModify::AllSkillV
// Address : 0x080aeaf0  |  Size: 83 bytes
// Symbol  : _ZN16KNpcAttribModify9AllSkillVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AllSkillV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AllSkillV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KSkillList::AddTemporary(&pNpc->m_SkillList,pMagic->nValue[2],pMagic->nValue[0]);
  g_DebugLog(::::L_NPCATTRIBM_11);
  return;
}

// ============================================================================
// KNpcAttribModify::KNpcAttribModify
// Address : 0x080aeb50  |  Size: 3509 bytes
// Symbol  : _ZN16KNpcAttribModifyC1Ev
// ============================================================================
/* DWARF original prototype: void KNpcAttribModify(KNpcAttribModify * this) */

void __thiscall KNpcAttribModify::KNpcAttribModify(KNpcAttribModify *this)

{
  this->m_bIsEndProcess = 0;
  memset(this->ProcessFunc,0,0x810);
  this->ProcessFunc[0x9b].__delta = 0;
  this->ProcessFunc[0x9b].__pfn = PhysicsResMaxP;
  this->ProcessFunc[0x9c].__delta = 0;
  this->ProcessFunc[0x9c].__pfn = ColdResMaxP;
  this->ProcessFunc[0x9d].__delta = 0;
  this->ProcessFunc[0x9d].__pfn = FireResMaxP;
  this->ProcessFunc[0x9e].__delta = 0;
  this->ProcessFunc[0x9e].__pfn = LightingResMaxP;
  this->ProcessFunc[0x9f].__delta = 0;
  this->ProcessFunc[0x9f].__pfn = PoisonResMaxP;
  this->ProcessFunc[0xa0].__delta = 0;
  this->ProcessFunc[0xa0].__pfn = AllResMaxP;
  this->ProcessFunc[0x99].__delta = 0;
  this->ProcessFunc[0x99].__pfn = LifePotionV;
  this->ProcessFunc[0x9a].__delta = 0;
  this->ProcessFunc[0x9a].__pfn = ManaPotionV;
  this->ProcessFunc[0x75].__delta = 0;
  this->ProcessFunc[0x75].__pfn = MeleeDamageReturnV;
  this->ProcessFunc[0x76].__delta = 0;
  this->ProcessFunc[0x76].__pfn = MeleeDamageReturnP;
  this->ProcessFunc[0x77].__delta = 0;
  this->ProcessFunc[0x77].__pfn = RangeDamageReturnV;
  this->ProcessFunc[0x78].__delta = 0;
  this->ProcessFunc[0x78].__pfn = RangeDamageReturnP;
  this->ProcessFunc[0x86].__delta = 0;
  this->ProcessFunc[0x86].__pfn = Damage2AddManaP;
  this->ProcessFunc[0x96].__delta = 0;
  this->ProcessFunc[0x96].__pfn = ArmorDefenseV;
  this->ProcessFunc[0xa4].__delta = 0;
  this->ProcessFunc[0xa4].__pfn = PoisonEnhanceP;
  this->ProcessFunc[0xa3].__delta = 0;
  this->ProcessFunc[0xa3].__pfn = LightingEnhanceP;
  this->ProcessFunc[0xa2].__delta = 0;
  this->ProcessFunc[0xa2].__pfn = FireEnhanceP;
  this->ProcessFunc[0xa1].__delta = 0;
  this->ProcessFunc[0xa1].__pfn = ColdEnhanceP;
  this->ProcessFunc[0x1e].__delta = 0;
  this->ProcessFunc[0x1e].__pfn = ArmorDefenseV;
  this->ProcessFunc[0x55].__delta = 0;
  this->ProcessFunc[0x55].__pfn = LifeMaxV;
  this->ProcessFunc[0x56].__delta = 0;
  this->ProcessFunc[0x56].__pfn = LifeMaxP;
  this->ProcessFunc[0x57].__delta = 0;
  this->ProcessFunc[0x57].__pfn = LifeV;
  this->ProcessFunc[0x58].__delta = 0;
  this->ProcessFunc[0x58].__pfn = LifeReplenishV;
  this->ProcessFunc[0x59].__delta = 0;
  this->ProcessFunc[0x59].__pfn = ManaMaxV;
  this->ProcessFunc[0x5a].__delta = 0;
  this->ProcessFunc[0x5a].__pfn = ManaMaxP;
  this->ProcessFunc[0x5b].__delta = 0;
  this->ProcessFunc[0x5b].__pfn = ManaV;
  this->ProcessFunc[0x5c].__delta = 0;
  this->ProcessFunc[0x5c].__pfn = ManaReplenishV;
  this->ProcessFunc[0x5d].__delta = 0;
  this->ProcessFunc[0x5d].__pfn = StaminaMaxV;
  this->ProcessFunc[0x5e].__delta = 0;
  this->ProcessFunc[0x5e].__pfn = StaminaMaxP;
  this->ProcessFunc[0x5f].__delta = 0;
  this->ProcessFunc[0x5f].__pfn = StaminaV;
  this->ProcessFunc[0x60].__delta = 0;
  this->ProcessFunc[0x60].__pfn = StaminaReplenishV;
  this->ProcessFunc[0x61].__delta = 0;
  this->ProcessFunc[0x61].__pfn = StrengthV;
  this->ProcessFunc[0x62].__delta = 0;
  this->ProcessFunc[0x62].__pfn = DexterityV;
  this->ProcessFunc[99].__delta = 0;
  this->ProcessFunc[99].__pfn = VitalityV;
  this->ProcessFunc[100].__delta = 0;
  this->ProcessFunc[100].__pfn = EnergyV;
  this->ProcessFunc[0x65].__delta = 0;
  this->ProcessFunc[0x65].__pfn = PoisonresP;
  this->ProcessFunc[0x66].__delta = 0;
  this->ProcessFunc[0x66].__pfn = FireresP;
  this->ProcessFunc[0x67].__delta = 0;
  this->ProcessFunc[0x67].__pfn = LightingresP;
  this->ProcessFunc[0x68].__delta = 0;
  this->ProcessFunc[0x68].__pfn = PhysicsresP;
  this->ProcessFunc[0x69].__delta = 0;
  this->ProcessFunc[0x69].__pfn = ColdresP;
  this->ProcessFunc[0x6a].__delta = 0;
  this->ProcessFunc[0x6a].__pfn = FreezeTimeReduceP;
  this->ProcessFunc[0x6b].__delta = 0;
  this->ProcessFunc[0x6b].__pfn = BurnTimeReduceP;
  this->ProcessFunc[0x6c].__delta = 0;
  this->ProcessFunc[0x6c].__pfn = PoisonTimeReduceP;
  this->ProcessFunc[0x6d].__delta = 0;
  this->ProcessFunc[0x6d].__pfn = PoisonDamageReduceV;
  this->ProcessFunc[0x6e].__delta = 0;
  this->ProcessFunc[0x6e].__pfn = StunTimeReduceP;
  this->ProcessFunc[0x6f].__delta = 0;
  this->ProcessFunc[0x6f].__pfn = FastWalkRunP;
  this->ProcessFunc[0x70].__delta = 0;
  this->ProcessFunc[0x70].__pfn = VisionRadiusP;
  this->ProcessFunc[0x71].__delta = 0;
  this->ProcessFunc[0x71].__pfn = FastHitRecoverV;
  this->ProcessFunc[0x72].__delta = 0;
  this->ProcessFunc[0x72].__pfn = AllresP;
  this->ProcessFunc[0x38].__delta = 0;
  this->ProcessFunc[0x38].__pfn = AttackRatingV;
  this->ProcessFunc[0xa6].__delta = 0;
  this->ProcessFunc[0xa6].__pfn = AttackRatingV;
  this->ProcessFunc[0x39].__delta = 0;
  this->ProcessFunc[0x39].__pfn = AttackRatingP;
  this->ProcessFunc[0xa7].__delta = 0;
  this->ProcessFunc[0xa7].__pfn = AttackRatingP;
  this->ProcessFunc[0x73].__delta = 0;
  this->ProcessFunc[0x73].__pfn = AttackSpeedV;
  this->ProcessFunc[0x74].__delta = 0;
  this->ProcessFunc[0x74].__pfn = CastSpeedV;
  this->ProcessFunc[0x79].__delta = 0;
  this->ProcessFunc[0x79].__pfn = AddPhysicsDamageV;
  this->ProcessFunc[0x7a].__delta = 0;
  this->ProcessFunc[0x7a].__pfn = AddFireDamageV;
  this->ProcessFunc[0x7b].__delta = 0;
  this->ProcessFunc[0x7b].__pfn = AddColdDamageV;
  this->ProcessFunc[0x7c].__delta = 0;
  this->ProcessFunc[0x7c].__pfn = AddLightingDamageV;
  this->ProcessFunc[0x7d].__delta = 0;
  this->ProcessFunc[0x7d].__pfn = AddPoisonDamageV;
  this->ProcessFunc[0x7e].__delta = 0;
  this->ProcessFunc[0x7e].__pfn = AddPhysicsDamageP;
  this->ProcessFunc[0x7f].__delta = 0;
  this->ProcessFunc[0x7f].__pfn = SlowMissleB;
  this->ProcessFunc[0x80].__delta = 0;
  this->ProcessFunc[0x80].__pfn = ChangeCampV;
  this->ProcessFunc[0x87].__delta = 0;
  this->ProcessFunc[0x87].__pfn = LuckyV;
  this->ProcessFunc[0x42].__delta = 0;
  this->ProcessFunc[0x42].__pfn = StealLifeP;
  this->ProcessFunc[0x88].__delta = 0;
  this->ProcessFunc[0x88].__pfn = StealLifeP;
  this->ProcessFunc[0x44].__delta = 0;
  this->ProcessFunc[0x44].__pfn = StealStaminaP;
  this->ProcessFunc[0x8a].__delta = 0;
  this->ProcessFunc[0x8a].__pfn = StealStaminaP;
  this->ProcessFunc[0x43].__delta = 0;
  this->ProcessFunc[0x43].__pfn = StealManaP;
  this->ProcessFunc[0x89].__delta = 0;
  this->ProcessFunc[0x89].__pfn = StealManaP;
  this->ProcessFunc[0x8b].__delta = 0;
  this->ProcessFunc[0x8b].__pfn = AllSkillV;
  this->ProcessFunc[0x8c].__delta = 0;
  this->ProcessFunc[0x8c].__pfn = MetalSkillV;
  this->ProcessFunc[0x8d].__delta = 0;
  this->ProcessFunc[0x8d].__pfn = WoodSkillV;
  this->ProcessFunc[0x8e].__delta = 0;
  this->ProcessFunc[0x8e].__pfn = WaterSkillV;
  this->ProcessFunc[0x8f].__delta = 0;
  this->ProcessFunc[0x8f].__pfn = FireSkillV;
  this->ProcessFunc[0x90].__delta = 0;
  this->ProcessFunc[0x90].__pfn = EarthSkillV;
  this->ProcessFunc[0x45].__delta = 0;
  this->ProcessFunc[0x45].__pfn = KnockBackP;
  this->ProcessFunc[0x91].__delta = 0;
  this->ProcessFunc[0x91].__pfn = KnockBackP;
  this->ProcessFunc[0x46].__delta = 0;
  this->ProcessFunc[0x46].__pfn = DeadlyStrikeP;
  this->ProcessFunc[0x92].__delta = 0;
  this->ProcessFunc[0x92].__pfn = DeadlyStrikeP;
  this->ProcessFunc[0x94].__delta = 0;
  this->ProcessFunc[0x94].__pfn = BadStatusTimeReduceV;
  this->ProcessFunc[0x95].__delta = 0;
  this->ProcessFunc[0x95].__pfn = ManaShieldP;
  this->ProcessFunc[0x47].__delta = 0;
  this->ProcessFunc[0x47].__pfn = FatallyStrikeP;
  this->ProcessFunc[0x98].__delta = 0;
  this->ProcessFunc[0x98].__pfn = FatallyStrikeP;
  this->ProcessFunc[0x48].__delta = 0;
  this->ProcessFunc[0x48].__pfn = StunP;
  this->ProcessFunc[0xa8].__delta = 0;
  this->ProcessFunc[0xa8].__pfn = AddPhysicsMagicV;
  this->ProcessFunc[0xaa].__delta = 0;
  this->ProcessFunc[0xaa].__pfn = AddFireMagicV;
  this->ProcessFunc[0xa9].__delta = 0;
  this->ProcessFunc[0xa9].__pfn = AddColdMagicV;
  this->ProcessFunc[0xab].__delta = 0;
  this->ProcessFunc[0xab].__pfn = AddLightingMagicV;
  this->ProcessFunc[0xac].__delta = 0;
  this->ProcessFunc[0xac].__pfn = AddPoisonMagicV;
  this->ProcessFunc[0xad].__delta = 0;
  this->ProcessFunc[0xad].__pfn = FatallyStrikeResP;
  this->ProcessFunc[0xae].__delta = 0;
  this->ProcessFunc[0xae].__pfn = StatusImmunityB;
  this->ProcessFunc[0xaf].__delta = 0;
  this->ProcessFunc[0xaf].__pfn = ExpEnhanceV;
  this->ProcessFunc[0xb0].__delta = 0;
  this->ProcessFunc[0xb0].__pfn = ExpEnhanceP;
  this->ProcessFunc[0xce].__delta = 0;
  this->ProcessFunc[0xce].__pfn = Add120SkillExpEnhanceP;
  this->ProcessFunc[0xcf].__delta = 0;
  this->ProcessFunc[0xcf].__pfn = DecPerCastTimeHorse;
  this->ProcessFunc[0xd0].__delta = 0;
  this->ProcessFunc[0xd0].__pfn = DecPerCastTime;
  this->ProcessFunc[0xd1].__delta = 0;
  this->ProcessFunc[0xd1].__pfn = Enhance709Auto;
  this->ProcessFunc[0xd2].__delta = 0;
  this->ProcessFunc[0xd2].__pfn = Enhance708LifeP;
  this->ProcessFunc[0xd3].__delta = 0;
  this->ProcessFunc[0xd3].__pfn = Enhance93LifeV;
  this->ProcessFunc[0xd4].__delta = 0;
  this->ProcessFunc[0xd4].__pfn = Enhance711Auto;
  this->ProcessFunc[0xd5].__delta = 0;
  this->ProcessFunc[0xd5].__pfn = Enhance714Auto;
  this->ProcessFunc[0xd6].__delta = 0;
  this->ProcessFunc[0xd6].__pfn = Enhance717Auto;
  this->ProcessFunc[0xd7].__delta = 0;
  this->ProcessFunc[0xd7].__pfn = Enhance723MissP;
  this->ProcessFunc[0xb2].__delta = 0;
  this->ProcessFunc[0xb2].__pfn = SeriesEnhanceP;
  this->ProcessFunc[0xb1].__delta = 0;
  this->ProcessFunc[0xb1].__pfn = SeriesResP;
  this->ProcessFunc[0xdc].__delta = 0;
  this->ProcessFunc[0xdc].__pfn = MagicAttrib_Process_anti_stuntimereduce_p;
  this->ProcessFunc[0xdb].__delta = 0;
  this->ProcessFunc[0xdb].__pfn = MagicAttrib_Process_anti_hitrecover;
  this->ProcessFunc[0xdd].__delta = 0;
  this->ProcessFunc[0xdd].__pfn = MagicAttrib_Process_anti_poisonres_p;
  this->ProcessFunc[0xde].__delta = 0;
  this->ProcessFunc[0xde].__pfn = MagicAttrib_Process_anti_fireres_p;
  this->ProcessFunc[0xdf].__delta = 0;
  this->ProcessFunc[0xdf].__pfn = MagicAttrib_Process_anti_lightingres_p;
  this->ProcessFunc[0xe0].__delta = 0;
  this->ProcessFunc[0xe0].__pfn = MagicAttrib_Process_anti_physicsres_p;
  this->ProcessFunc[0xe1].__delta = 0;
  this->ProcessFunc[0xe1].__pfn = MagicAttrib_Process_anti_coldres_p;
  this->ProcessFunc[0xe4].__delta = 0;
  this->ProcessFunc[0xe4].__pfn = PoisonResYanP;
  this->ProcessFunc[0xe6].__delta = 0;
  this->ProcessFunc[0xe6].__pfn = FireResYanP;
  this->ProcessFunc[0xe5].__delta = 0;
  this->ProcessFunc[0xe5].__pfn = LightingResYanP;
  this->ProcessFunc[0xe7].__delta = 0;
  this->ProcessFunc[0xe7].__pfn = PhysicsResYanP;
  this->ProcessFunc[0xe8].__delta = 0;
  this->ProcessFunc[0xe8].__pfn = ColdrResYanP;
  this->ProcessFunc[0xe9].__delta = 0;
  this->ProcessFunc[0xe9].__pfn = LifeMaxYanV;
  this->ProcessFunc[0xea].__delta = 0;
  this->ProcessFunc[0xea].__pfn = LifeMaxYanP;
  this->ProcessFunc[0xeb].__delta = 0;
  this->ProcessFunc[0xeb].__pfn = ManaMaxYanV;
  this->ProcessFunc[0xec].__delta = 0;
  this->ProcessFunc[0xec].__pfn = ManaMaxYanP;
  this->ProcessFunc[0xed].__delta = 0;
  this->ProcessFunc[0xed].__pfn = SorbDamageYanP;
  this->ProcessFunc[0xee].__delta = 0;
  this->ProcessFunc[0xee].__pfn = FastWalkRunYanP;
  this->ProcessFunc[0xef].__delta = 0;
  this->ProcessFunc[0xef].__pfn = AttackSpeedYanV;
  this->ProcessFunc[0xf0].__delta = 0;
  this->ProcessFunc[0xf0].__pfn = CastSpeedYanV;
  this->ProcessFunc[0xf1].__delta = 0;
  this->ProcessFunc[0xf1].__pfn = AllResYanP;
  this->ProcessFunc[0xf2].__delta = 0;
  this->ProcessFunc[0xf2].__pfn = AntiMaxResP;
  this->ProcessFunc[0xf3].__delta = 0;
  this->ProcessFunc[0xf3].__pfn = SkillEnhanceP;
  this->ProcessFunc[0xf4].__delta = 0;
  this->ProcessFunc[0xf4].__pfn = MagicDamageP;
  this->ProcessFunc[0xf5].__delta = 0;
  this->ProcessFunc[0xf5].__pfn = FastHitRecoverYanV;
  this->ProcessFunc[0xf6].__delta = 0;
  this->ProcessFunc[0xf6].__pfn = FiveElementsEnhanceV;
  this->ProcessFunc[0xf7].__delta = 0;
  this->ProcessFunc[0xf7].__pfn = FiveElementsResistV;
  this->ProcessFunc[0xf9].__delta = 0;
  this->ProcessFunc[0xf9].__pfn = AddDamageV;
  this->ProcessFunc[0xfa].__delta = 0;
  this->ProcessFunc[0xfa].__pfn = ForbitAttack;
  this->ProcessFunc[0xfb].__delta = 0;
  this->ProcessFunc[0xfb].__pfn = FrozenAction;
  this->ProcessFunc[0xfc].__delta = 0;
  this->ProcessFunc[0xfc].__pfn = ForbitTakeMedicine;
  this->ProcessFunc[0xfd].__delta = 0;
  this->ProcessFunc[0xfd].__pfn = Invincibility;
  this->ProcessFunc[0xb4].__delta = 0;
  this->ProcessFunc[0xb4].__pfn = SetAutoAttack;
  this->ProcessFunc[0xb5].__delta = 0;
  this->ProcessFunc[0xb5].__pfn = DynamicMagicShieldV;
  this->ProcessFunc[0xb6].__delta = 0;
  this->ProcessFunc[0xb6].__pfn = NoChangedMoveSpeed;
  this->ProcessFunc[0xb7].__delta = 0;
  this->ProcessFunc[0xb7].__pfn = ExecScript;
  this->ProcessFunc[0xb8].__delta = 0;
  this->ProcessFunc[0xb8].__pfn = ChangeFeature1;
  this->ProcessFunc[0xb9].__delta = 0;
  this->ProcessFunc[0xb9].__pfn = ChangeFeature2;
  this->ProcessFunc[0xba].__delta = 0;
  this->ProcessFunc[0xba].__pfn = StealFeature;
  this->ProcessFunc[0xbb].__delta = 0;
  this->ProcessFunc[0xbb].__pfn = AddStealFeatureSkill;
  this->ProcessFunc[0xbe].__delta = 0;
  this->ProcessFunc[0xbe].__pfn = LifeReplenishP;
  this->ProcessFunc[0xbf].__delta = 0;
  this->ProcessFunc[0xbf].__pfn = IgnoreSkillP;
  this->ProcessFunc[0xd9].__delta = 0;
  this->ProcessFunc[0xd9].__pfn = IgnoreDamage;
  this->ProcessFunc[0xc0].__delta = 0;
  this->ProcessFunc[0xc0].__pfn = ReturnSkillP;
  this->ProcessFunc[0xc1].__delta = 0;
  this->ProcessFunc[0xc1].__pfn = PoisonDamageReturnV;
  this->ProcessFunc[0xc2].__delta = 0;
  this->ProcessFunc[0xc2].__pfn = PoisonDamageReturnP;
  this->ProcessFunc[0xc3].__delta = 0;
  this->ProcessFunc[0xc3].__pfn = AutoReplySkill;
  this->ProcessFunc[0xc4].__delta = 0;
  this->ProcessFunc[0xc4].__pfn = AutoAttackSkill;
  this->ProcessFunc[0xc5].__delta = 0;
  this->ProcessFunc[0xc5].__pfn = AutoRescueSkill;
  this->ProcessFunc[0xc6].__delta = 0;
  this->ProcessFunc[0xc6].__pfn = AutoDeathSkill;
  this->ProcessFunc[199].__delta = 0;
  this->ProcessFunc[199].__pfn = RandMove;
  this->ProcessFunc[200].__delta = 0;
  this->ProcessFunc[200].__pfn = Hide;
  this->ProcessFunc[0xc9].__delta = 0;
  this->ProcessFunc[0xc9].__pfn = IgnoreNegativeStateP;
  this->ProcessFunc[0xca].__delta = 0;
  this->ProcessFunc[0xca].__pfn = Poison2DecManaP;
  this->ProcessFunc[0xcb].__delta = 0;
  this->ProcessFunc[0xcb].__pfn = StaticMagicShieldV;
  this->ProcessFunc[0xcc].__delta = 0;
  this->ProcessFunc[0xcc].__pfn = StaticMagicShieldP;
  this->ProcessFunc[0xcd].__delta = 0;
  this->ProcessFunc[0xcd].__pfn = ReturnresP;
  this->ProcessFunc[0xd8].__delta = 0;
  this->ProcessFunc[0xd8].__pfn = ShowPersonInfo;
  this->ProcessFunc[0xda].__delta = 0;
  this->ProcessFunc[0xda].__pfn = SorbDamageP;
  this->ProcessFunc[0xbc].__delta = 0;
  this->ProcessFunc[0xbc].__pfn = PARTNER_LuckyV;
  this->ProcessFunc[0xbd].__delta = 0;
  this->ProcessFunc[0xbd].__pfn = ListenMsg;
  this->ProcessFunc[0xfe].__delta = 0;
  this->ProcessFunc[0xfe].__pfn = SetNotAddPKValue;
  this->ProcessFunc[0xff].__delta = 0;
  this->ProcessFunc[0xff].__pfn = AddBossDamagePrecent;
  this->ProcessFunc[0x100].__delta = 0;
  this->ProcessFunc[0x100].__pfn = PkPunishWeaken;
  this->ProcessFunc[0x101].__delta = 0;
  this->ProcessFunc[0x101].__pfn = PkPunishEnhance;
  this->ProcessFunc[0xe2].__delta = 0;
  this->ProcessFunc[0xe2].__pfn = MagicAttrib_Process_block_rate;
  this->ProcessFunc[0xe3].__delta = 0;
  this->ProcessFunc[0xe3].__pfn = MagicAttrib_Process_enhancehit_rate;
  return;
}

// ============================================================================
// KNpcAttribModify::KNpcAttribModify
// Address : 0x080af970  |  Size: 3509 bytes
// Symbol  : _ZN16KNpcAttribModifyC2Ev
// ============================================================================
/* DWARF original prototype: void KNpcAttribModify(KNpcAttribModify * this) */

void __thiscall KNpcAttribModify::KNpcAttribModify(KNpcAttribModify *this)

{
  this->m_bIsEndProcess = 0;
  memset(this->ProcessFunc,0,0x810);
  this->ProcessFunc[0x9b].__delta = 0;
  this->ProcessFunc[0x9b].__pfn = PhysicsResMaxP;
  this->ProcessFunc[0x9c].__delta = 0;
  this->ProcessFunc[0x9c].__pfn = ColdResMaxP;
  this->ProcessFunc[0x9d].__delta = 0;
  this->ProcessFunc[0x9d].__pfn = FireResMaxP;
  this->ProcessFunc[0x9e].__delta = 0;
  this->ProcessFunc[0x9e].__pfn = LightingResMaxP;
  this->ProcessFunc[0x9f].__delta = 0;
  this->ProcessFunc[0x9f].__pfn = PoisonResMaxP;
  this->ProcessFunc[0xa0].__delta = 0;
  this->ProcessFunc[0xa0].__pfn = AllResMaxP;
  this->ProcessFunc[0x99].__delta = 0;
  this->ProcessFunc[0x99].__pfn = LifePotionV;
  this->ProcessFunc[0x9a].__delta = 0;
  this->ProcessFunc[0x9a].__pfn = ManaPotionV;
  this->ProcessFunc[0x75].__delta = 0;
  this->ProcessFunc[0x75].__pfn = MeleeDamageReturnV;
  this->ProcessFunc[0x76].__delta = 0;
  this->ProcessFunc[0x76].__pfn = MeleeDamageReturnP;
  this->ProcessFunc[0x77].__delta = 0;
  this->ProcessFunc[0x77].__pfn = RangeDamageReturnV;
  this->ProcessFunc[0x78].__delta = 0;
  this->ProcessFunc[0x78].__pfn = RangeDamageReturnP;
  this->ProcessFunc[0x86].__delta = 0;
  this->ProcessFunc[0x86].__pfn = Damage2AddManaP;
  this->ProcessFunc[0x96].__delta = 0;
  this->ProcessFunc[0x96].__pfn = ArmorDefenseV;
  this->ProcessFunc[0xa4].__delta = 0;
  this->ProcessFunc[0xa4].__pfn = PoisonEnhanceP;
  this->ProcessFunc[0xa3].__delta = 0;
  this->ProcessFunc[0xa3].__pfn = LightingEnhanceP;
  this->ProcessFunc[0xa2].__delta = 0;
  this->ProcessFunc[0xa2].__pfn = FireEnhanceP;
  this->ProcessFunc[0xa1].__delta = 0;
  this->ProcessFunc[0xa1].__pfn = ColdEnhanceP;
  this->ProcessFunc[0x1e].__delta = 0;
  this->ProcessFunc[0x1e].__pfn = ArmorDefenseV;
  this->ProcessFunc[0x55].__delta = 0;
  this->ProcessFunc[0x55].__pfn = LifeMaxV;
  this->ProcessFunc[0x56].__delta = 0;
  this->ProcessFunc[0x56].__pfn = LifeMaxP;
  this->ProcessFunc[0x57].__delta = 0;
  this->ProcessFunc[0x57].__pfn = LifeV;
  this->ProcessFunc[0x58].__delta = 0;
  this->ProcessFunc[0x58].__pfn = LifeReplenishV;
  this->ProcessFunc[0x59].__delta = 0;
  this->ProcessFunc[0x59].__pfn = ManaMaxV;
  this->ProcessFunc[0x5a].__delta = 0;
  this->ProcessFunc[0x5a].__pfn = ManaMaxP;
  this->ProcessFunc[0x5b].__delta = 0;
  this->ProcessFunc[0x5b].__pfn = ManaV;
  this->ProcessFunc[0x5c].__delta = 0;
  this->ProcessFunc[0x5c].__pfn = ManaReplenishV;
  this->ProcessFunc[0x5d].__delta = 0;
  this->ProcessFunc[0x5d].__pfn = StaminaMaxV;
  this->ProcessFunc[0x5e].__delta = 0;
  this->ProcessFunc[0x5e].__pfn = StaminaMaxP;
  this->ProcessFunc[0x5f].__delta = 0;
  this->ProcessFunc[0x5f].__pfn = StaminaV;
  this->ProcessFunc[0x60].__delta = 0;
  this->ProcessFunc[0x60].__pfn = StaminaReplenishV;
  this->ProcessFunc[0x61].__delta = 0;
  this->ProcessFunc[0x61].__pfn = StrengthV;
  this->ProcessFunc[0x62].__delta = 0;
  this->ProcessFunc[0x62].__pfn = DexterityV;
  this->ProcessFunc[99].__delta = 0;
  this->ProcessFunc[99].__pfn = VitalityV;
  this->ProcessFunc[100].__delta = 0;
  this->ProcessFunc[100].__pfn = EnergyV;
  this->ProcessFunc[0x65].__delta = 0;
  this->ProcessFunc[0x65].__pfn = PoisonresP;
  this->ProcessFunc[0x66].__delta = 0;
  this->ProcessFunc[0x66].__pfn = FireresP;
  this->ProcessFunc[0x67].__delta = 0;
  this->ProcessFunc[0x67].__pfn = LightingresP;
  this->ProcessFunc[0x68].__delta = 0;
  this->ProcessFunc[0x68].__pfn = PhysicsresP;
  this->ProcessFunc[0x69].__delta = 0;
  this->ProcessFunc[0x69].__pfn = ColdresP;
  this->ProcessFunc[0x6a].__delta = 0;
  this->ProcessFunc[0x6a].__pfn = FreezeTimeReduceP;
  this->ProcessFunc[0x6b].__delta = 0;
  this->ProcessFunc[0x6b].__pfn = BurnTimeReduceP;
  this->ProcessFunc[0x6c].__delta = 0;
  this->ProcessFunc[0x6c].__pfn = PoisonTimeReduceP;
  this->ProcessFunc[0x6d].__delta = 0;
  this->ProcessFunc[0x6d].__pfn = PoisonDamageReduceV;
  this->ProcessFunc[0x6e].__delta = 0;
  this->ProcessFunc[0x6e].__pfn = StunTimeReduceP;
  this->ProcessFunc[0x6f].__delta = 0;
  this->ProcessFunc[0x6f].__pfn = FastWalkRunP;
  this->ProcessFunc[0x70].__delta = 0;
  this->ProcessFunc[0x70].__pfn = VisionRadiusP;
  this->ProcessFunc[0x71].__delta = 0;
  this->ProcessFunc[0x71].__pfn = FastHitRecoverV;
  this->ProcessFunc[0x72].__delta = 0;
  this->ProcessFunc[0x72].__pfn = AllresP;
  this->ProcessFunc[0x38].__delta = 0;
  this->ProcessFunc[0x38].__pfn = AttackRatingV;
  this->ProcessFunc[0xa6].__delta = 0;
  this->ProcessFunc[0xa6].__pfn = AttackRatingV;
  this->ProcessFunc[0x39].__delta = 0;
  this->ProcessFunc[0x39].__pfn = AttackRatingP;
  this->ProcessFunc[0xa7].__delta = 0;
  this->ProcessFunc[0xa7].__pfn = AttackRatingP;
  this->ProcessFunc[0x73].__delta = 0;
  this->ProcessFunc[0x73].__pfn = AttackSpeedV;
  this->ProcessFunc[0x74].__delta = 0;
  this->ProcessFunc[0x74].__pfn = CastSpeedV;
  this->ProcessFunc[0x79].__delta = 0;
  this->ProcessFunc[0x79].__pfn = AddPhysicsDamageV;
  this->ProcessFunc[0x7a].__delta = 0;
  this->ProcessFunc[0x7a].__pfn = AddFireDamageV;
  this->ProcessFunc[0x7b].__delta = 0;
  this->ProcessFunc[0x7b].__pfn = AddColdDamageV;
  this->ProcessFunc[0x7c].__delta = 0;
  this->ProcessFunc[0x7c].__pfn = AddLightingDamageV;
  this->ProcessFunc[0x7d].__delta = 0;
  this->ProcessFunc[0x7d].__pfn = AddPoisonDamageV;
  this->ProcessFunc[0x7e].__delta = 0;
  this->ProcessFunc[0x7e].__pfn = AddPhysicsDamageP;
  this->ProcessFunc[0x7f].__delta = 0;
  this->ProcessFunc[0x7f].__pfn = SlowMissleB;
  this->ProcessFunc[0x80].__delta = 0;
  this->ProcessFunc[0x80].__pfn = ChangeCampV;
  this->ProcessFunc[0x87].__delta = 0;
  this->ProcessFunc[0x87].__pfn = LuckyV;
  this->ProcessFunc[0x42].__delta = 0;
  this->ProcessFunc[0x42].__pfn = StealLifeP;
  this->ProcessFunc[0x88].__delta = 0;
  this->ProcessFunc[0x88].__pfn = StealLifeP;
  this->ProcessFunc[0x44].__delta = 0;
  this->ProcessFunc[0x44].__pfn = StealStaminaP;
  this->ProcessFunc[0x8a].__delta = 0;
  this->ProcessFunc[0x8a].__pfn = StealStaminaP;
  this->ProcessFunc[0x43].__delta = 0;
  this->ProcessFunc[0x43].__pfn = StealManaP;
  this->ProcessFunc[0x89].__delta = 0;
  this->ProcessFunc[0x89].__pfn = StealManaP;
  this->ProcessFunc[0x8b].__delta = 0;
  this->ProcessFunc[0x8b].__pfn = AllSkillV;
  this->ProcessFunc[0x8c].__delta = 0;
  this->ProcessFunc[0x8c].__pfn = MetalSkillV;
  this->ProcessFunc[0x8d].__delta = 0;
  this->ProcessFunc[0x8d].__pfn = WoodSkillV;
  this->ProcessFunc[0x8e].__delta = 0;
  this->ProcessFunc[0x8e].__pfn = WaterSkillV;
  this->ProcessFunc[0x8f].__delta = 0;
  this->ProcessFunc[0x8f].__pfn = FireSkillV;
  this->ProcessFunc[0x90].__delta = 0;
  this->ProcessFunc[0x90].__pfn = EarthSkillV;
  this->ProcessFunc[0x45].__delta = 0;
  this->ProcessFunc[0x45].__pfn = KnockBackP;
  this->ProcessFunc[0x91].__delta = 0;
  this->ProcessFunc[0x91].__pfn = KnockBackP;
  this->ProcessFunc[0x46].__delta = 0;
  this->ProcessFunc[0x46].__pfn = DeadlyStrikeP;
  this->ProcessFunc[0x92].__delta = 0;
  this->ProcessFunc[0x92].__pfn = DeadlyStrikeP;
  this->ProcessFunc[0x94].__delta = 0;
  this->ProcessFunc[0x94].__pfn = BadStatusTimeReduceV;
  this->ProcessFunc[0x95].__delta = 0;
  this->ProcessFunc[0x95].__pfn = ManaShieldP;
  this->ProcessFunc[0x47].__delta = 0;
  this->ProcessFunc[0x47].__pfn = FatallyStrikeP;
  this->ProcessFunc[0x98].__delta = 0;
  this->ProcessFunc[0x98].__pfn = FatallyStrikeP;
  this->ProcessFunc[0x48].__delta = 0;
  this->ProcessFunc[0x48].__pfn = StunP;
  this->ProcessFunc[0xa8].__delta = 0;
  this->ProcessFunc[0xa8].__pfn = AddPhysicsMagicV;
  this->ProcessFunc[0xaa].__delta = 0;
  this->ProcessFunc[0xaa].__pfn = AddFireMagicV;
  this->ProcessFunc[0xa9].__delta = 0;
  this->ProcessFunc[0xa9].__pfn = AddColdMagicV;
  this->ProcessFunc[0xab].__delta = 0;
  this->ProcessFunc[0xab].__pfn = AddLightingMagicV;
  this->ProcessFunc[0xac].__delta = 0;
  this->ProcessFunc[0xac].__pfn = AddPoisonMagicV;
  this->ProcessFunc[0xad].__delta = 0;
  this->ProcessFunc[0xad].__pfn = FatallyStrikeResP;
  this->ProcessFunc[0xae].__delta = 0;
  this->ProcessFunc[0xae].__pfn = StatusImmunityB;
  this->ProcessFunc[0xaf].__delta = 0;
  this->ProcessFunc[0xaf].__pfn = ExpEnhanceV;
  this->ProcessFunc[0xb0].__delta = 0;
  this->ProcessFunc[0xb0].__pfn = ExpEnhanceP;
  this->ProcessFunc[0xce].__delta = 0;
  this->ProcessFunc[0xce].__pfn = Add120SkillExpEnhanceP;
  this->ProcessFunc[0xcf].__delta = 0;
  this->ProcessFunc[0xcf].__pfn = DecPerCastTimeHorse;
  this->ProcessFunc[0xd0].__delta = 0;
  this->ProcessFunc[0xd0].__pfn = DecPerCastTime;
  this->ProcessFunc[0xd1].__delta = 0;
  this->ProcessFunc[0xd1].__pfn = Enhance709Auto;
  this->ProcessFunc[0xd2].__delta = 0;
  this->ProcessFunc[0xd2].__pfn = Enhance708LifeP;
  this->ProcessFunc[0xd3].__delta = 0;
  this->ProcessFunc[0xd3].__pfn = Enhance93LifeV;
  this->ProcessFunc[0xd4].__delta = 0;
  this->ProcessFunc[0xd4].__pfn = Enhance711Auto;
  this->ProcessFunc[0xd5].__delta = 0;
  this->ProcessFunc[0xd5].__pfn = Enhance714Auto;
  this->ProcessFunc[0xd6].__delta = 0;
  this->ProcessFunc[0xd6].__pfn = Enhance717Auto;
  this->ProcessFunc[0xd7].__delta = 0;
  this->ProcessFunc[0xd7].__pfn = Enhance723MissP;
  this->ProcessFunc[0xb2].__delta = 0;
  this->ProcessFunc[0xb2].__pfn = SeriesEnhanceP;
  this->ProcessFunc[0xb1].__delta = 0;
  this->ProcessFunc[0xb1].__pfn = SeriesResP;
  this->ProcessFunc[0xdc].__delta = 0;
  this->ProcessFunc[0xdc].__pfn = MagicAttrib_Process_anti_stuntimereduce_p;
  this->ProcessFunc[0xdb].__delta = 0;
  this->ProcessFunc[0xdb].__pfn = MagicAttrib_Process_anti_hitrecover;
  this->ProcessFunc[0xdd].__delta = 0;
  this->ProcessFunc[0xdd].__pfn = MagicAttrib_Process_anti_poisonres_p;
  this->ProcessFunc[0xde].__delta = 0;
  this->ProcessFunc[0xde].__pfn = MagicAttrib_Process_anti_fireres_p;
  this->ProcessFunc[0xdf].__delta = 0;
  this->ProcessFunc[0xdf].__pfn = MagicAttrib_Process_anti_lightingres_p;
  this->ProcessFunc[0xe0].__delta = 0;
  this->ProcessFunc[0xe0].__pfn = MagicAttrib_Process_anti_physicsres_p;
  this->ProcessFunc[0xe1].__delta = 0;
  this->ProcessFunc[0xe1].__pfn = MagicAttrib_Process_anti_coldres_p;
  this->ProcessFunc[0xe4].__delta = 0;
  this->ProcessFunc[0xe4].__pfn = PoisonResYanP;
  this->ProcessFunc[0xe6].__delta = 0;
  this->ProcessFunc[0xe6].__pfn = FireResYanP;
  this->ProcessFunc[0xe5].__delta = 0;
  this->ProcessFunc[0xe5].__pfn = LightingResYanP;
  this->ProcessFunc[0xe7].__delta = 0;
  this->ProcessFunc[0xe7].__pfn = PhysicsResYanP;
  this->ProcessFunc[0xe8].__delta = 0;
  this->ProcessFunc[0xe8].__pfn = ColdrResYanP;
  this->ProcessFunc[0xe9].__delta = 0;
  this->ProcessFunc[0xe9].__pfn = LifeMaxYanV;
  this->ProcessFunc[0xea].__delta = 0;
  this->ProcessFunc[0xea].__pfn = LifeMaxYanP;
  this->ProcessFunc[0xeb].__delta = 0;
  this->ProcessFunc[0xeb].__pfn = ManaMaxYanV;
  this->ProcessFunc[0xec].__delta = 0;
  this->ProcessFunc[0xec].__pfn = ManaMaxYanP;
  this->ProcessFunc[0xed].__delta = 0;
  this->ProcessFunc[0xed].__pfn = SorbDamageYanP;
  this->ProcessFunc[0xee].__delta = 0;
  this->ProcessFunc[0xee].__pfn = FastWalkRunYanP;
  this->ProcessFunc[0xef].__delta = 0;
  this->ProcessFunc[0xef].__pfn = AttackSpeedYanV;
  this->ProcessFunc[0xf0].__delta = 0;
  this->ProcessFunc[0xf0].__pfn = CastSpeedYanV;
  this->ProcessFunc[0xf1].__delta = 0;
  this->ProcessFunc[0xf1].__pfn = AllResYanP;
  this->ProcessFunc[0xf2].__delta = 0;
  this->ProcessFunc[0xf2].__pfn = AntiMaxResP;
  this->ProcessFunc[0xf3].__delta = 0;
  this->ProcessFunc[0xf3].__pfn = SkillEnhanceP;
  this->ProcessFunc[0xf4].__delta = 0;
  this->ProcessFunc[0xf4].__pfn = MagicDamageP;
  this->ProcessFunc[0xf5].__delta = 0;
  this->ProcessFunc[0xf5].__pfn = FastHitRecoverYanV;
  this->ProcessFunc[0xf6].__delta = 0;
  this->ProcessFunc[0xf6].__pfn = FiveElementsEnhanceV;
  this->ProcessFunc[0xf7].__delta = 0;
  this->ProcessFunc[0xf7].__pfn = FiveElementsResistV;
  this->ProcessFunc[0xf9].__delta = 0;
  this->ProcessFunc[0xf9].__pfn = AddDamageV;
  this->ProcessFunc[0xfa].__delta = 0;
  this->ProcessFunc[0xfa].__pfn = ForbitAttack;
  this->ProcessFunc[0xfb].__delta = 0;
  this->ProcessFunc[0xfb].__pfn = FrozenAction;
  this->ProcessFunc[0xfc].__delta = 0;
  this->ProcessFunc[0xfc].__pfn = ForbitTakeMedicine;
  this->ProcessFunc[0xfd].__delta = 0;
  this->ProcessFunc[0xfd].__pfn = Invincibility;
  this->ProcessFunc[0xb4].__delta = 0;
  this->ProcessFunc[0xb4].__pfn = SetAutoAttack;
  this->ProcessFunc[0xb5].__delta = 0;
  this->ProcessFunc[0xb5].__pfn = DynamicMagicShieldV;
  this->ProcessFunc[0xb6].__delta = 0;
  this->ProcessFunc[0xb6].__pfn = NoChangedMoveSpeed;
  this->ProcessFunc[0xb7].__delta = 0;
  this->ProcessFunc[0xb7].__pfn = ExecScript;
  this->ProcessFunc[0xb8].__delta = 0;
  this->ProcessFunc[0xb8].__pfn = ChangeFeature1;
  this->ProcessFunc[0xb9].__delta = 0;
  this->ProcessFunc[0xb9].__pfn = ChangeFeature2;
  this->ProcessFunc[0xba].__delta = 0;
  this->ProcessFunc[0xba].__pfn = StealFeature;
  this->ProcessFunc[0xbb].__delta = 0;
  this->ProcessFunc[0xbb].__pfn = AddStealFeatureSkill;
  this->ProcessFunc[0xbe].__delta = 0;
  this->ProcessFunc[0xbe].__pfn = LifeReplenishP;
  this->ProcessFunc[0xbf].__delta = 0;
  this->ProcessFunc[0xbf].__pfn = IgnoreSkillP;
  this->ProcessFunc[0xd9].__delta = 0;
  this->ProcessFunc[0xd9].__pfn = IgnoreDamage;
  this->ProcessFunc[0xc0].__delta = 0;
  this->ProcessFunc[0xc0].__pfn = ReturnSkillP;
  this->ProcessFunc[0xc1].__delta = 0;
  this->ProcessFunc[0xc1].__pfn = PoisonDamageReturnV;
  this->ProcessFunc[0xc2].__delta = 0;
  this->ProcessFunc[0xc2].__pfn = PoisonDamageReturnP;
  this->ProcessFunc[0xc3].__delta = 0;
  this->ProcessFunc[0xc3].__pfn = AutoReplySkill;
  this->ProcessFunc[0xc4].__delta = 0;
  this->ProcessFunc[0xc4].__pfn = AutoAttackSkill;
  this->ProcessFunc[0xc5].__delta = 0;
  this->ProcessFunc[0xc5].__pfn = AutoRescueSkill;
  this->ProcessFunc[0xc6].__delta = 0;
  this->ProcessFunc[0xc6].__pfn = AutoDeathSkill;
  this->ProcessFunc[199].__delta = 0;
  this->ProcessFunc[199].__pfn = RandMove;
  this->ProcessFunc[200].__delta = 0;
  this->ProcessFunc[200].__pfn = Hide;
  this->ProcessFunc[0xc9].__delta = 0;
  this->ProcessFunc[0xc9].__pfn = IgnoreNegativeStateP;
  this->ProcessFunc[0xca].__delta = 0;
  this->ProcessFunc[0xca].__pfn = Poison2DecManaP;
  this->ProcessFunc[0xcb].__delta = 0;
  this->ProcessFunc[0xcb].__pfn = StaticMagicShieldV;
  this->ProcessFunc[0xcc].__delta = 0;
  this->ProcessFunc[0xcc].__pfn = StaticMagicShieldP;
  this->ProcessFunc[0xcd].__delta = 0;
  this->ProcessFunc[0xcd].__pfn = ReturnresP;
  this->ProcessFunc[0xd8].__delta = 0;
  this->ProcessFunc[0xd8].__pfn = ShowPersonInfo;
  this->ProcessFunc[0xda].__delta = 0;
  this->ProcessFunc[0xda].__pfn = SorbDamageP;
  this->ProcessFunc[0xbc].__delta = 0;
  this->ProcessFunc[0xbc].__pfn = PARTNER_LuckyV;
  this->ProcessFunc[0xbd].__delta = 0;
  this->ProcessFunc[0xbd].__pfn = ListenMsg;
  this->ProcessFunc[0xfe].__delta = 0;
  this->ProcessFunc[0xfe].__pfn = SetNotAddPKValue;
  this->ProcessFunc[0xff].__delta = 0;
  this->ProcessFunc[0xff].__pfn = AddBossDamagePrecent;
  this->ProcessFunc[0x100].__delta = 0;
  this->ProcessFunc[0x100].__pfn = PkPunishWeaken;
  this->ProcessFunc[0x101].__delta = 0;
  this->ProcessFunc[0x101].__pfn = PkPunishEnhance;
  this->ProcessFunc[0xe2].__delta = 0;
  this->ProcessFunc[0xe2].__pfn = MagicAttrib_Process_block_rate;
  this->ProcessFunc[0xe3].__delta = 0;
  this->ProcessFunc[0xe3].__pfn = MagicAttrib_Process_enhancehit_rate;
  return;
}

// ============================================================================
// KNpcAttribModify::Add120SkillExpEnhanceP
// Address : 0x080b0730  |  Size: 54 bytes
// Symbol  : _ZN16KNpcAttribModify22Add120SkillExpEnhancePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Add120SkillExpEnhanceP(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Add120SkillExpEnhanceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    KPlayer::Change120SKillExpEnhanceP(::::Player + pNpc->m_nPlayerIdx,pMagic->nValue[0]);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::ExpEnhanceP
// Address : 0x080b0770  |  Size: 54 bytes
// Symbol  : _ZN16KNpcAttribModify11ExpEnhancePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ExpEnhanceP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ExpEnhanceP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    KPlayer::ChangeExpEnhanceP(::::Player + pNpc->m_nPlayerIdx,pMagic->nValue[0]);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::ExpEnhanceV
// Address : 0x080b07b0  |  Size: 60 bytes
// Symbol  : _ZN16KNpcAttribModify11ExpEnhanceVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ExpEnhanceV(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ExpEnhanceV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    KPlayer::ChangeExpEnhanceV(::::Player + pNpc->m_nPlayerIdx,pMagic->nValue[0],pMagic->nValue[2]);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::MixPoisonDamage
// Address : 0x080b07f0  |  Size: 230 bytes
// Symbol  : _ZN16KNpcAttribModify15MixPoisonDamageEP12KMagicAttribS1_
// ============================================================================
/* DWARF original prototype: void MixPoisonDamage(KNpcAttribModify * this, KMagicAttrib * pDes,
   KMagicAttrib * pSrc) */

void __thiscall
KNpcAttribModify::MixPoisonDamage(KNpcAttribModify *this,KMagicAttrib *pDes,KMagicAttrib *pSrc)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int d2;
  int t1;
  int t2;
  
                    /* Unresolved local var: int d1@[???]
                       Unresolved local var: int c1@[???]
                       Unresolved local var: int c2@[???] */
  iVar2 = pSrc->nValue[0];
  iVar3 = pDes->nValue[2];
  iVar4 = pDes->nValue[0];
  iVar5 = pSrc->nAttribType;
  iVar6 = pSrc->nValue[1];
  if ((iVar3 == 0) || (iVar4 == 0)) {
    pDes->nAttribType = pSrc->nAttribType;
    pDes->nValue[0] = pSrc->nValue[0];
    pDes->nValue[1] = pSrc->nValue[1];
    pDes->nValue[2] = pSrc->nValue[2];
  }
  else if ((iVar5 != 0) && (iVar2 != 0)) {
    iVar1 = iVar5 + iVar3;
    pDes->nValue[0] = ((iVar1 * iVar2) / iVar5 + (iVar1 * iVar4) / iVar3) / 2;
    pDes->nValue[1] =
         (iVar6 * iVar2 * iVar3 + pDes->nValue[1] * iVar4 * iVar5) / (iVar3 * iVar2 + iVar5 * iVar4)
    ;
    pDes->nValue[2] = iVar1 / 2;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::VitalityV
// Address : 0x080b08e0  |  Size: 108 bytes
// Symbol  : _ZN16KNpcAttribModify9VitalityVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void VitalityV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::VitalityV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    KPlayer::ChangeCurVitality(::::Player + pNpc->m_nPlayerIdx,pMagic->nValue[0]);
    g_DebugLog(::::L_NPCATTRIBM_58);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::StrengthV
// Address : 0x080b0950  |  Size: 108 bytes
// Symbol  : _ZN16KNpcAttribModify9StrengthVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StrengthV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StrengthV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    KPlayer::ChangeCurStrength(::::Player + pNpc->m_nPlayerIdx,pMagic->nValue[0]);
    g_DebugLog(::::L_NPCATTRIBM_55);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::EnergyV
// Address : 0x080b09c0  |  Size: 108 bytes
// Symbol  : _ZN16KNpcAttribModify7EnergyVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void EnergyV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::EnergyV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    KPlayer::ChangeCurEngergy(::::Player + pNpc->m_nPlayerIdx,pMagic->nValue[0]);
    g_DebugLog(::::L_NPCATTRIBM_20);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::DexterityV
// Address : 0x080b0a30  |  Size: 108 bytes
// Symbol  : _ZN16KNpcAttribModify10DexterityVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void DexterityV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::DexterityV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((pNpc->m_Kind == 1) && (0 < pNpc->m_nPlayerIdx)) {
    KPlayer::ChangeCurDexterity(::::Player + pNpc->m_nPlayerIdx,pMagic->nValue[0]);
    g_DebugLog(::::L_NPCATTRIBM_18);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::AntiMaxResP
// Address : 0x080b0ad0  |  Size: 50 bytes
// Symbol  : _ZN16KNpcAttribModify11AntiMaxResPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AntiMaxResP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AntiMaxResP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  int *piVar2;
  
                    /* Unresolved local var: int i@[DW_OP_reg1(ECX)] */
  iVar1 = 0;
  piVar2 = &(pNpc->m_cAntiStunTimer).nCurrentData;
  do {
    pNpc->m_cAntiRes[iVar1].nData = pNpc->m_cAntiRes[iVar1].nData + pMagic->nValue[0];
    iVar1 = iVar1 + 1;
    piVar2[2] = piVar2[1];
    piVar2 = piVar2 + 2;
  } while (iVar1 != 5);
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_anti_coldres_p
// Address : 0x080b0b10  |  Size: 32 bytes
// Symbol  : _ZN16KNpcAttribModify34MagicAttrib_Process_anti_coldres_pEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_anti_coldres_p(KNpcAttribModify * this, KNpc *
   pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_anti_coldres_p
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_cAntiRes[2].nData = pNpc->m_cAntiRes[2].nData + pMagic->nValue[0];
  pNpc->m_cAntiRes[2].nCurrentData = pNpc->m_cAntiRes[2].nData;
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_anti_physicsres_p
// Address : 0x080b0b30  |  Size: 32 bytes
// Symbol  : _ZN16KNpcAttribModify37MagicAttrib_Process_anti_physicsres_pEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_anti_physicsres_p(KNpcAttribModify * this,
   KNpc * pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_anti_physicsres_p
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_cAntiRes[0].nData = pNpc->m_cAntiRes[0].nData + pMagic->nValue[0];
  pNpc->m_cAntiRes[0].nCurrentData = pNpc->m_cAntiRes[0].nData;
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_anti_lightingres_p
// Address : 0x080b0b50  |  Size: 32 bytes
// Symbol  : _ZN16KNpcAttribModify38MagicAttrib_Process_anti_lightingres_pEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_anti_lightingres_p(KNpcAttribModify * this,
   KNpc * pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_anti_lightingres_p
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_cAntiRes[3].nData = pNpc->m_cAntiRes[3].nData + pMagic->nValue[0];
  pNpc->m_cAntiRes[3].nCurrentData = pNpc->m_cAntiRes[3].nData;
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_anti_fireres_p
// Address : 0x080b0b70  |  Size: 32 bytes
// Symbol  : _ZN16KNpcAttribModify34MagicAttrib_Process_anti_fireres_pEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_anti_fireres_p(KNpcAttribModify * this, KNpc *
   pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_anti_fireres_p
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_cAntiRes[1].nData = pNpc->m_cAntiRes[1].nData + pMagic->nValue[0];
  pNpc->m_cAntiRes[1].nCurrentData = pNpc->m_cAntiRes[1].nData;
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_anti_poisonres_p
// Address : 0x080b0b90  |  Size: 32 bytes
// Symbol  : _ZN16KNpcAttribModify36MagicAttrib_Process_anti_poisonres_pEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_anti_poisonres_p(KNpcAttribModify * this, KNpc
   * pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_anti_poisonres_p
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  pNpc->m_cAntiRes[4].nData = pNpc->m_cAntiRes[4].nData + pMagic->nValue[0];
  pNpc->m_cAntiRes[4].nCurrentData = pNpc->m_cAntiRes[4].nData;
  return;
}

// ============================================================================
// KNpcAttribModify::MagicAttrib_Process_anti_stuntimereduce_p
// Address : 0x080b0bb0  |  Size: 32 bytes
// Symbol  : _ZN16KNpcAttribModify41MagicAttrib_Process_anti_stuntimereduce_pEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void MagicAttrib_Process_anti_stuntimereduce_p(KNpcAttribModify * this,
   KNpc * pLauncher, KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::MagicAttrib_Process_anti_stuntimereduce_p
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  (pNpc->m_cAntiStunTimer).nData = (pNpc->m_cAntiStunTimer).nData + pMagic->nValue[0];
  (pNpc->m_cAntiStunTimer).nCurrentData = (pNpc->m_cAntiStunTimer).nData;
  return;
}

// ============================================================================
// KNpcAttribModify::FastWalkRunYanP
// Address : 0x080b0bd0  |  Size: 205 bytes
// Symbol  : _ZN16KNpcAttribModify15FastWalkRunYanPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FastWalkRunYanP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FastWalkRunYanP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
  iVar2 = pNpc->m_CurrentMoveSpeedEnhance_Yin;
  iVar3 = pNpc->m_CurrentMoveSpeedEnhance_Yan;
  iVar1 = iVar2;
  if (iVar2 < iVar3) {
    iVar1 = iVar3;
  }
  pNpc->m_CurrentWalkSpeed = pNpc->m_CurrentWalkSpeed - (iVar1 * pNpc->m_WalkSpeed) / 100;
  iVar1 = iVar2;
  if (iVar2 < iVar3) {
    iVar1 = iVar3;
  }
  pNpc->m_CurrentRunSpeed = pNpc->m_CurrentRunSpeed - (iVar1 * pNpc->m_RunSpeed) / 100;
  iVar3 = iVar3 + pMagic->nValue[0];
  pNpc->m_CurrentMoveSpeedEnhance_Yan = iVar3;
  iVar1 = iVar3;
  if (iVar3 < iVar2) {
    iVar1 = iVar2;
  }
  pNpc->m_CurrentWalkSpeed = pNpc->m_CurrentWalkSpeed + (iVar1 * pNpc->m_WalkSpeed) / 100;
  if (iVar2 < iVar3) {
    iVar2 = iVar3;
  }
  pNpc->m_CurrentRunSpeed = pNpc->m_CurrentRunSpeed + (iVar2 * pNpc->m_RunSpeed) / 100;
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::FastWalkRunP
// Address : 0x080b0ca0  |  Size: 238 bytes
// Symbol  : _ZN16KNpcAttribModify12FastWalkRunPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void FastWalkRunP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::FastWalkRunP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
  iVar3 = pNpc->m_CurrentMoveSpeedEnhance_Yin;
  iVar1 = pNpc->m_CurrentMoveSpeedEnhance_Yan;
  iVar2 = iVar3;
  if (iVar3 < iVar1) {
    iVar2 = iVar1;
  }
  pNpc->m_CurrentWalkSpeed = pNpc->m_CurrentWalkSpeed - (iVar2 * pNpc->m_WalkSpeed) / 100;
  iVar2 = iVar3;
  if (iVar3 < iVar1) {
    iVar2 = iVar1;
  }
  pNpc->m_CurrentRunSpeed = pNpc->m_CurrentRunSpeed - (iVar2 * pNpc->m_RunSpeed) / 100;
  iVar3 = iVar3 + pMagic->nValue[0];
  pNpc->m_CurrentMoveSpeedEnhance_Yin = iVar3;
  iVar2 = iVar3;
  if (iVar3 < iVar1) {
    iVar2 = iVar1;
  }
  pNpc->m_CurrentWalkSpeed = pNpc->m_CurrentWalkSpeed + (iVar2 * pNpc->m_WalkSpeed) / 100;
  if (iVar3 < iVar1) {
    iVar3 = iVar1;
  }
  pNpc->m_CurrentRunSpeed = pNpc->m_CurrentRunSpeed + (iVar3 * pNpc->m_RunSpeed) / 100;
  g_DebugLog(::::L_NPCATTRIBM_22,pNpc->Name,pMagic->nValue[0]);
  KNpc::SyncAttributes(pNpc);
  return;
}

// ============================================================================
// KNpcAttribModify::LuckyV
// Address : 0x080b0d90  |  Size: 102 bytes
// Symbol  : _ZN16KNpcAttribModify6LuckyVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LuckyV(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LuckyV(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if (pNpc->m_Kind == 1) {
    KPlayer::ChangeCurLucky(::::Player + pNpc->m_nPlayerIdx,pMagic->nValue[0]);
    g_DebugLog(::::L_NPCATTRIBM_31);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::ShowPersonInfo
// Address : 0x080b0ea0  |  Size: 60 bytes
// Symbol  : _ZN16KNpcAttribModify14ShowPersonInfoEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ShowPersonInfo(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ShowPersonInfo
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  if (pNpc->m_Kind == 1) {
    iVar1 = KNpc::GetPlayerIdx(pNpc);
    ::::Player[iVar1].m_bShowPersonInfo = (uint)(0 < pMagic->nValue[0]);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::Hide
// Address : 0x080b0ee0  |  Size: 53 bytes
// Symbol  : _ZN16KNpcAttribModify4HideEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void Hide(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::Hide(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  if ((this->m_bIsEndProcess == 0) || (pNpc->m_nHideMode != 0)) {
    KNpc::SetHide(pNpc,pNpc->m_nHideMode + pMagic->nValue[0]);
    return;
  }
  return;
}

// ============================================================================
// KNpcAttribModify::SetAutoAttack
// Address : 0x080b0f20  |  Size: 223 bytes
// Symbol  : _ZN16KNpcAttribModify13SetAutoAttackEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void SetAutoAttack(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::SetAutoAttack
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  undefined1 local_22;
  undefined1 uStack_21;
  undefined1 uStack_20;
  int iStack_1f;
  undefined1 uStack_1b;
  undefined4 local_1a;
  undefined4 local_16;
  undefined4 local_12;
  undefined4 local_e;
  undefined2 local_a;
  
                    /* Unresolved local var: anon_struct.dwarf_38a994 AT@[???]
                       Unresolved local var: anon_struct.dwarf_38a92c * _pAT@[???] */
  if (pNpc->m_Kind != 1) {
    return;
  }
  local_1a = 0;
  local_16 = 0;
  local_12 = 0;
  local_e = 0;
  local_a = 0;
  local_22 = 0xab;
  uStack_21 = 1;
  uStack_20 = pMagic->nValue[0] == 1;
  if ((bool)uStack_20) {
    iVar1 = pNpc->m_nPlayerIdx;
    ::::Player[iVar1].m_eAutoAttackNpc = autoattacknpc_normal;
    iStack_1f = pMagic->nValue[1];
  }
  else {
    iVar1 = pNpc->m_nPlayerIdx;
    iStack_1f = 0;
    ::::Player[iVar1].m_eAutoAttackNpc = autoattacknpc_no;
  }
  uStack_1b = uStack_20;
  KPlayer::SendData(::::Player + iVar1,&local_22,0x1a);
  return;
}

// ============================================================================
// KNpcAttribModify::StaticMagicShieldP
// Address : 0x080b1000  |  Size: 87 bytes
// Symbol  : _ZN16KNpcAttribModify18StaticMagicShieldPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StaticMagicShieldP(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StaticMagicShieldP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  
  if (this->m_bIsEndProcess != 0) {
    pNpc->m_CurrentStaticMagicShield = 0;
    return;
  }
  iVar1 = pNpc->m_CurrentManaMax_Yin;
  if (pNpc->m_CurrentManaMax_Yin < pNpc->m_CurrentManaMax_Yan) {
    iVar1 = pNpc->m_CurrentManaMax_Yan;
  }
  pNpc->m_CurrentStaticMagicShield =
       pNpc->m_CurrentStaticMagicShield + (iVar1 * pMagic->nValue[0]) / 100;
  return;
}

// ============================================================================
// KNpcAttribModify::StealFeature
// Address : 0x080b1060  |  Size: 457 bytes
// Symbol  : _ZN16KNpcAttribModify12StealFeatureEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void StealFeature(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::StealFeature
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int *piVar1;
  char cVar2;
  int iVar3;
  int iVar4;
  BOOL BVar5;
  int iVar6;
  KItem *pKVar7;
  LPSTR lpRString;
  KPlayer *this_00;
  CHAR local_2c8 [512];
  undefined1 local_c8;
  undefined2 local_c7;
  undefined1 local_c5;
  DWORD local_c4;
  int local_c0;
  int local_bc;
  KNpcFeature local_44;
  anon_struct_dwarf_236924 local_1c;
  
                    /* Unresolved local var: int nPlayer@[???]
                       Unresolved local var: int nNpcSettingIdx@[???]
                       Unresolved local var: char[512] buf@[???]
                       Unresolved local var: char * pBuf@[???]
                       Unresolved local var: anon_struct.dwarf_39cfab pos@[???]
                       Unresolved local var: KItem * pMask@[???]
                       Unresolved local var: MIX_PROTOCOL data@[???]
                       Unresolved local var: KNpcFeature nfNewFeature@[???] */
  if (((pLauncher != (KNpc *)0x0) && (iVar4 = KNpc::GetPlayerIdx(pLauncher), 0 < iVar4)) &&
     (BVar5 = KNpc::IsFeatureChanged(pNpc), BVar5 != 0)) {
    iVar3 = (pNpc->m_Feature).m_nNpcSettingIdx;
    lpRString = local_2c8;
    KIniFile::GetString(&::::g_UtilitiesSetting,"DisguiseMask","ForbitFeature","",lpRString,0x200);
LAB_080b10da:
    cVar2 = *lpRString;
    while (cVar2 != '\0') {
                    /* Unresolved local var: int nForbitFeature@[???] */
      iVar6 = __strtol_internal(lpRString,0,10,0);
      if (iVar3 == iVar6) {
        return;
      }
      do {
        cVar2 = *lpRString;
        if (cVar2 == '\0') goto LAB_080b10da;
        lpRString = lpRString + 1;
      } while (cVar2 != ',');
      cVar2 = *lpRString;
    }
    local_1c.nPlace = 2;
    local_1c.nX = 0xb;
    pKVar7 = KItemList::GetItemFromPlace(&::::Player[iVar4].m_ItemList,&local_1c);
    if (((pKVar7 != (KItem *)0x0) && (pKVar7->m_aryBaseAttrib[6].nAttribType == 0xbb)) &&
       (0 < pKVar7->m_aryBaseAttrib[6].nValue[0])) {
      piVar1 = pKVar7->m_aryBaseAttrib[6].nValue;
      *piVar1 = *piVar1 + -1;
      this_00 = ::::Player + iVar4;
      pKVar7->m_aryBaseAttrib[0].nValue[0] = iVar3;
      local_c8 = 0xc4;
      local_c5 = 2;
      local_c4 = pKVar7->m_dwID;
      local_c7 = 0xf;
      local_bc = pKVar7->m_aryBaseAttrib[6].nValue[0];
      local_c0 = iVar3;
      KPlayer::SendData(this_00,&local_c8,0x10);
      local_44.m_nAvailableTime = 0;
      local_44.m_nHelmType = 0;
      local_44.m_nArmorType = 0;
      local_44.m_nWeaponType = 0;
      local_44.m_nHorseType = -1;
      local_44.m_nMantleType = -1;
      local_44.m_eFeaturePriority = feature_prior_disguise_mask;
      local_44.m_eFeatureState = feature_state_disguise;
      local_44.m_eAvailableTimeType = state_time_normal;
      local_44.m_nNpcSettingIdx = iVar3;
      KNpc::ChangeFeature(pLauncher,&local_44);
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::ChangeFeature2
// Address : 0x080b1230  |  Size: 97 bytes
// Symbol  : _ZN16KNpcAttribModify14ChangeFeature2EP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ChangeFeature2(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ChangeFeature2
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  KNpcFeature local_2c;
  
                    /* Unresolved local var: int nNpcSettingIdx@[???]
                       Unresolved local var: KNpcFeature nfNewFeature@[???] */
  local_2c.m_eFeaturePriority = feature_prior_disguise_mask;
  local_2c.m_eFeatureState = feature_state_disguise;
  local_2c.m_eAvailableTimeType = state_time_gametime;
  local_2c.m_nNpcSettingIdx = pMagic->nValue[0];
  local_2c.m_nHelmType = 0;
  local_2c.m_nArmorType = 0;
  local_2c.m_nWeaponType = 0;
  local_2c.m_nHorseType = -1;
  local_2c.m_nMantleType = -1;
  local_2c.m_nAvailableTime = pMagic->nValue[1];
  KNpc::ChangeFeature(pNpc,&local_2c);
  return;
}

// ============================================================================
// KNpcAttribModify::ExecScript
// Address : 0x080b12a0  |  Size: 254 bytes
// Symbol  : _ZN16KNpcAttribModify10ExecScriptEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ExecScript(KNpcAttribModify * this, KNpc * pLauncher, KNpc * pNpc,
   KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ExecScript(KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  DWORD dwScriptId;
  KLuaCall local_18;
  
                    /* Unresolved local var: int nCallState@[???]
                       Unresolved local var: int nScriptID@[???]
                       Unresolved local var: KLuaScript * pScript@[???] */
  iVar1 = pMagic->nValue[2];
  dwScriptId = pMagic->nValue[0];
  if (iVar1 != 0) {
    if (iVar1 < 0) {
      if (iVar1 == -1) {
        return;
      }
      dwScriptId = -dwScriptId;
    }
    local_18.m_pScript = KLuaScriptSet::GetScript(&::::g_ScriptSet,dwScriptId);
    if (local_18.m_pScript != (KLuaScript *)0x0) {
                    /* Unresolved local var: KLuaCall cCall@[???] */
      local_18.m_nTopIndex = 0;
      local_18.m_bAutoClean = 1;
      lua_gettopindex((local_18.m_pScript)->m_LuaState,&local_18.m_nTopIndex);
                    /* try { // try from 080b1336 to 080b133a has its CatchHandler @ 080b1375 */
      KLuaCall::FormatCall
                (&local_18,"OnMagicAttrib",(int *)0x0,"ddd",iVar1,pNpc->m_Index,pLauncher->m_Index);
      if (local_18.m_bAutoClean != 0) {
        lua_settop((local_18.m_pScript)->m_LuaState,local_18.m_nTopIndex);
      }
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::LifeReplenishP
// Address : 0x080b13a0  |  Size: 250 bytes
// Symbol  : _ZN16KNpcAttribModify14LifeReplenishPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void LifeReplenishP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::LifeReplenishP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  LPCSTR local_18;
  allocator local_13 [3];
  
                    /* Unresolved local var: string strInfo@[???] */
  pNpc->m_CurrentLifeReplenishPercent = pNpc->m_CurrentLifeReplenishPercent + pMagic->nValue[0];
                    /* try { // try from 080b13d4 to 080b13d8 has its CatchHandler @ 080b1468 */
  std::string::string((string *)&local_18,::::L_NPCATTRIBM_28,local_13);
                    /* try { // try from 080b13ec to 080b140c has its CatchHandler @ 080b1450 */
  std::string::append((char *)&local_18,0x824f315);
  g_DebugLog(local_18,pNpc->Name,pMagic->nValue[0]);
  if ((allocator *)(local_18 + -0xc) != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
                    /* try { // try from 080b1436 to 080b143a has its CatchHandler @ 080b1470 */
    iVar1 = __gnu_cxx::__exchange_and_add((int *)(local_18 + -4),-1);
    if (iVar1 < 1) {
      std::string::_Rep::_M_destroy((allocator *)(local_18 + -0xc));
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::ReturnSkillP
// Address : 0x080b14a0  |  Size: 250 bytes
// Symbol  : _ZN16KNpcAttribModify12ReturnSkillPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void ReturnSkillP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::ReturnSkillP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  LPCSTR local_18;
  allocator local_13 [3];
  
                    /* Unresolved local var: string strInfo@[???] */
  pNpc->m_CurrentReturnSkillPercent = pNpc->m_CurrentReturnSkillPercent + pMagic->nValue[0];
                    /* try { // try from 080b14d4 to 080b14d8 has its CatchHandler @ 080b1568 */
  std::string::string((string *)&local_18,::::L_NPCATTRIBM_10,local_13);
                    /* try { // try from 080b14ec to 080b150c has its CatchHandler @ 080b1550 */
  std::string::append((char *)&local_18,0x824f31f);
  g_DebugLog(local_18,pNpc->Name,pMagic->nValue[0]);
  if ((allocator *)(local_18 + -0xc) != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
                    /* try { // try from 080b1536 to 080b153a has its CatchHandler @ 080b1570 */
    iVar1 = __gnu_cxx::__exchange_and_add((int *)(local_18 + -4),-1);
    if (iVar1 < 1) {
      std::string::_Rep::_M_destroy((allocator *)(local_18 + -0xc));
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::IgnoreSkillP
// Address : 0x080b15a0  |  Size: 250 bytes
// Symbol  : _ZN16KNpcAttribModify12IgnoreSkillPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void IgnoreSkillP(KNpcAttribModify * this, KNpc * pLauncher, KNpc *
   pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::IgnoreSkillP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  LPCSTR local_18;
  allocator local_13 [3];
  
                    /* Unresolved local var: string strInfo@[???] */
  pNpc->m_CurrentIgnoreSkillPercent = pNpc->m_CurrentIgnoreSkillPercent + pMagic->nValue[0];
                    /* try { // try from 080b15d4 to 080b15d8 has its CatchHandler @ 080b1668 */
  std::string::string((string *)&local_18,::::L_NPCATTRIBM_10,local_13);
                    /* try { // try from 080b15ec to 080b160c has its CatchHandler @ 080b1650 */
  std::string::append((char *)&local_18,0x824f335);
  g_DebugLog(local_18,pNpc->Name,pMagic->nValue[0]);
  if ((allocator *)(local_18 + -0xc) != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
                    /* try { // try from 080b1636 to 080b163a has its CatchHandler @ 080b1670 */
    iVar1 = __gnu_cxx::__exchange_and_add((int *)(local_18 + -4),-1);
    if (iVar1 < 1) {
      std::string::_Rep::_M_destroy((allocator *)(local_18 + -0xc));
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::PoisonDamageReturnP
// Address : 0x080b16a0  |  Size: 250 bytes
// Symbol  : _ZN16KNpcAttribModify19PoisonDamageReturnPEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PoisonDamageReturnP(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PoisonDamageReturnP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  LPCSTR local_18;
  allocator local_13 [3];
  
                    /* Unresolved local var: string strInfo@[???] */
  pNpc->m_CurrentPoisonDmgRetPercent = pNpc->m_CurrentPoisonDmgRetPercent + pMagic->nValue[0];
                    /* try { // try from 080b16d4 to 080b16d8 has its CatchHandler @ 080b1768 */
  std::string::string((string *)&local_18,::::L_NPCATTRIBM_46,local_13);
                    /* try { // try from 080b16ec to 080b170c has its CatchHandler @ 080b1750 */
  std::string::append((char *)&local_18,0x824f34b);
  g_DebugLog(local_18,pNpc->Name,pMagic->nValue[0]);
  if ((allocator *)(local_18 + -0xc) != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
                    /* try { // try from 080b1736 to 080b173a has its CatchHandler @ 080b1770 */
    iVar1 = __gnu_cxx::__exchange_and_add((int *)(local_18 + -4),-1);
    if (iVar1 < 1) {
      std::string::_Rep::_M_destroy((allocator *)(local_18 + -0xc));
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::PoisonDamageReturnV
// Address : 0x080b17a0  |  Size: 250 bytes
// Symbol  : _ZN16KNpcAttribModify19PoisonDamageReturnVEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void PoisonDamageReturnV(KNpcAttribModify * this, KNpc * pLauncher,
   KNpc * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::PoisonDamageReturnV
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  int iVar1;
  LPCSTR local_18;
  allocator local_13 [3];
  
                    /* Unresolved local var: string strInfo@[???] */
  pNpc->m_CurrentPoisonDmgRet = pNpc->m_CurrentPoisonDmgRet + pMagic->nValue[0];
                    /* try { // try from 080b17d4 to 080b17d8 has its CatchHandler @ 080b1868 */
  std::string::string((string *)&local_18,::::L_NPCATTRIBM_45,local_13);
                    /* try { // try from 080b17ec to 080b180c has its CatchHandler @ 080b1850 */
  std::string::append((char *)&local_18,0x824f34b);
  g_DebugLog(local_18,pNpc->Name,pMagic->nValue[0]);
  if ((allocator *)(local_18 + -0xc) != (allocator *)&std::string::_Rep::_S_empty_rep_storage) {
                    /* try { // try from 080b1836 to 080b183a has its CatchHandler @ 080b1870 */
    iVar1 = __gnu_cxx::__exchange_and_add((int *)(local_18 + -4),-1);
    if (iVar1 < 1) {
      std::string::_Rep::_M_destroy((allocator *)(local_18 + -0xc));
    }
  }
  return;
}

// ============================================================================
// KNpcAttribModify::AddPhysicsDamageP
// Address : 0x080b18a0  |  Size: 1603 bytes
// Symbol  : _ZN16KNpcAttribModify17AddPhysicsDamagePEP4KNpcS1_P12KMagicAttrib
// ============================================================================
/* DWARF original prototype: void AddPhysicsDamageP(KNpcAttribModify * this, KNpc * pLauncher, KNpc
   * pNpc, KMagicAttrib * pMagic) */

void __thiscall
KNpcAttribModify::AddPhysicsDamageP
          (KNpcAttribModify *this,KNpc *pLauncher,KNpc *pNpc,KMagicAttrib *pMagic)

{
  uint uVar1;
  int iVar2;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_c4;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_c0;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_bc;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_b8;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_b4;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_b0;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_ac;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_a8;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_a4;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_a0;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_9c;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_98;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_94;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_90;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_8c;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_88;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_84 [4];
  pair<const_int,int> local_74;
  pair<const_int,int> local_6c;
  pair<const_int,int> local_64;
  pair<const_int,int> local_5c;
  pair<const_int,int> local_54;
  pair<const_int,int> local_4c;
  pair<const_int,int> local_44;
  pair<const_int,int> local_3c;
  int local_34;
  int local_30;
  int local_2c;
  int local_28;
  int local_24;
  int local_20;
  int local_1c;
  int local_18;
  int local_14;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> It@[???]
                       Unresolved local var: int nType@[???] */
  if ((AddPhysicsDamageP(KNpc*,KNpc*,KMagicAttrib*)::mapMeleeWeaponType2Idx == '\0') &&
     (iVar2 = __cxa_guard_acquire(&AddPhysicsDamageP(KNpc*,KNpc*,KMagicAttrib*)::
                                   mapMeleeWeaponType2Idx), iVar2 != 0)) {
    AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_node_count = 0;
    AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header._M_color = _S_red;
    AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header._M_parent =
         (_Rb_tree_node_base *)0x0;
    AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header._M_left =
         &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header;
    AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header._M_right =
         &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header;
    __cxa_guard_release(&AddPhysicsDamageP(KNpc*,KNpc*,KMagicAttrib*)::mapMeleeWeaponType2Idx);
    __cxa_atexit(::__tcf_0,0,&__dso_handle);
  }
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_30 = 0;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(local_84,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_30);
  if ((local_84[0]._M_node == &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) ||
     (local_30 < (int)local_84[0]._M_node[1]._M_color)) {
    local_74.second = 0;
    local_74.first = local_30;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_88,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,local_84[0],&local_74)
    ;
    local_84[0]._M_node = local_88._M_node;
  }
  local_84[0]._M_node[1]._M_parent = (_Rb_tree_node_base *)0x0;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_2c = 1;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(&local_8c,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_2c);
  if ((local_8c._M_node == &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) ||
     (local_2c < (int)local_8c._M_node[1]._M_color)) {
    local_6c.second = 0;
    local_6c.first = local_2c;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_90,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,local_8c,&local_6c);
    local_8c._M_node = local_90._M_node;
  }
  local_8c._M_node[1]._M_parent = (_Rb_tree_node_base *)&DAT_00000001;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_28 = 2;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(&local_94,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_28);
  if ((local_94._M_node == &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) ||
     (local_28 < (int)local_94._M_node[1]._M_color)) {
    local_64.second = 0;
    local_64.first = local_28;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_98,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,local_94,&local_64);
    local_94._M_node = local_98._M_node;
  }
  local_94._M_node[1]._M_parent = (_Rb_tree_node_base *)&DAT_00000002;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_24 = 3;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(&local_9c,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_24);
  if ((local_9c._M_node == &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) ||
     (local_24 < (int)local_9c._M_node[1]._M_color)) {
    local_5c.second = 0;
    local_5c.first = local_24;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_a0,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,local_9c,&local_5c);
    local_9c._M_node = local_a0._M_node;
  }
  local_9c._M_node[1]._M_parent = (_Rb_tree_node_base *)0x3;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_20 = 4;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(&local_a4,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_20);
  if ((local_a4._M_node == &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) ||
     (local_20 < (int)local_a4._M_node[1]._M_color)) {
    local_54.second = 0;
    local_54.first = local_20;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_a8,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,local_a4,&local_54);
    local_a4._M_node = local_a8._M_node;
  }
  local_a4._M_node[1]._M_parent = (_Rb_tree_node_base *)&DAT_00000004;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_1c = 5;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(&local_ac,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_1c);
  if ((local_ac._M_node == &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) ||
     (local_1c < (int)local_ac._M_node[1]._M_color)) {
    local_4c.second = 0;
    local_4c.first = local_1c;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_b0,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,local_ac,&local_4c);
    local_ac._M_node = local_b0._M_node;
  }
  local_ac._M_node[1]._M_parent = (_Rb_tree_node_base *)0x5;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_18 = 10;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(&local_b4,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_18);
  if ((local_b4._M_node == &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) ||
     (local_18 < (int)local_b4._M_node[1]._M_color)) {
    local_44.second = 0;
    local_44.first = local_18;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_b8,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,local_b4,&local_44);
    local_b4._M_node = local_b8._M_node;
  }
  local_b4._M_node[1]._M_parent = (_Rb_tree_node_base *)0x6;
  uVar1 = pMagic->nValue[2] >> 0x1f;
  local_34 = (uVar1 ^ pMagic->nValue[2]) - uVar1;
  switch(local_34) {
  case 0:
  case 1:
  case 2:
  case 3:
  case 4:
  case 5:
  case 10:
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::find(&local_c4,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_34);
    if (local_c4._M_node != &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) {
      pNpc->m_CurrentMeleeEnhance[(int)local_c4._M_node[1]._M_parent] =
           pNpc->m_CurrentMeleeEnhance[(int)local_c4._M_node[1]._M_parent] + pMagic->nValue[0];
      g_DebugLog(::::L_NPCATTRIBM_7,pNpc->Name,local_34,pMagic->nValue[0]);
    }
    break;
  case 6:
    iVar2 = 0;
    do {
                    /* Unresolved local var: int i@[???] */
      pNpc->m_CurrentMeleeEnhance[iVar2] = pNpc->m_CurrentMeleeEnhance[iVar2] + pMagic->nValue[0];
      iVar2 = iVar2 + 1;
    } while (iVar2 != 7);
    pNpc->m_CurrentHandEnhance = pNpc->m_CurrentHandEnhance + pMagic->nValue[0];
    pNpc->m_CurrentRangeEnhance = pNpc->m_CurrentRangeEnhance + pMagic->nValue[0];
    g_DebugLog(::::L_NPCATTRIBM_3,pNpc->Name,pMagic->nValue[0]);
    return;
  case 7:
    pNpc->m_CurrentRangeEnhance = pNpc->m_CurrentRangeEnhance + pMagic->nValue[0];
    g_DebugLog(::::L_NPCATTRIBM_4,pNpc->Name,pMagic->nValue[0]);
    return;
  case 8:
    iVar2 = 0;
    do {
                    /* Unresolved local var: int i@[???] */
      pNpc->m_CurrentMeleeEnhance[iVar2] = pNpc->m_CurrentMeleeEnhance[iVar2] + pMagic->nValue[0];
      iVar2 = iVar2 + 1;
    } while (iVar2 != 7);
    g_DebugLog(::::L_NPCATTRIBM_6,pNpc->Name,pMagic->nValue[0]);
    return;
  case 9:
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
    pNpc->m_CurrentHandEnhance = pNpc->m_CurrentHandEnhance + pMagic->nValue[0];
    local_14 = 10;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::lower_bound(&local_bc,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,&local_14);
    if ((local_bc._M_node == &AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t._M_impl._M_header) ||
       (local_14 < (int)local_bc._M_node[1]._M_color)) {
      local_3c.second = 0;
      local_3c.first = local_14;
      std::
      _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
      ::insert_unique(&local_c0,&AddPhysicsDamageP::mapMeleeWeaponType2Idx._M_t,local_bc,&local_3c);
      local_bc._M_node = local_c0._M_node;
    }
    pNpc->m_CurrentMeleeEnhance[(int)local_bc._M_node[1]._M_parent] =
         pNpc->m_CurrentMeleeEnhance[(int)local_bc._M_node[1]._M_parent] + pMagic->nValue[0];
    g_DebugLog(::::L_NPCATTRIBM_5,pNpc->Name,pMagic->nValue[0]);
    return;
  }
  return;
}
