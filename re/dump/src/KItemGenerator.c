/*
 * KItemGenerator
 * Sinh do thuong/xanh/hoang kim/thuoc tinh (toan bo 36 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_66ecf6fd8a0941936089772088a600eaaa8ee4d3c22bd3d47d332e8c74644ce8)
 * Functions: 36/36 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x080715e0  (   5 bytes)  KItemGenerator::SortSuiteEquip  [ok]
// 0x080715f0  (  94 bytes)  KItemGenerator::Gen_TownPortal  [ok]
// 0x08071650  (  88 bytes)  KItemGenerator::GetMedicineCommonAttrib  [ok]
// 0x080716b0  (  29 bytes)  KItemGenerator::_RecordGenTime  [ok]
// 0x080716d0  ( 194 bytes)  KItemGenerator::Gen_Quest  [ok]
// 0x080717a0  ( 297 bytes)  KItemGenerator::Gen_MagicOrScript  [ok]
// 0x080718d0  (  63 bytes)  KItemGenerator::KItemGenerator  [ok]
// 0x08071910  (  71 bytes)  KItemGenerator::~KItemGenerator  [ok]
// 0x08071960  (  71 bytes)  KItemGenerator::~KItemGenerator  [ok]
// 0x080719b0  ( 139 bytes)  KItemGenerator::Gen_Medicine  [ok]
// 0x08071a40  ( 149 bytes)  KItemGenerator::GetExtSuiteId  [ok]
// 0x08071ae0  ( 227 bytes)  KItemGenerator::CheckNewItemMagicAttrib  [ok]
// 0x08071bd0  (  63 bytes)  KItemGenerator::KItemGenerator  [ok]
// 0x08071c10  ( 498 bytes)  KItemGenerator::SetPlatinaItemMagicAttributes  [ok]
// 0x08071e10  ( 498 bytes)  KItemGenerator::SetPlatinaItemMagicAttributes  [ok]
// 0x08072010  ( 502 bytes)  KItemGenerator::Gen_GoldEquipment  [ok]
// 0x08072210  ( 115 bytes)  KItemGenerator::GetGoldItemMAScales  [ok]
// 0x08072290  ( 163 bytes)  KItemGenerator::GetPlatinaItemMagicAttributes  [ok]
// 0x08072340  ( 307 bytes)  KItemGenerator::GetPlatinaItemAttributes  [ok]
// 0x08072480  ( 585 bytes)  KItemGenerator::MakePlatinaItem  [ok]
// 0x080726d0  ( 226 bytes)  KItemGenerator::UpgradeGoldToPlatinaEquip  [ok]
// 0x080727c0  ( 201 bytes)  KItemGenerator::Gen_PlatinaEquipment  [ok]
// 0x08072890  ( 233 bytes)  KItemGenerator::GetEquipmentProp  [ok]
// 0x08072980  ( 135 bytes)  KItemGenerator::GetEquipmentCommonAttrib  [ok]
// 0x08072a10  ( 982 bytes)  KItemGenerator::Gen_MagicAttrib  [ok]
// 0x08072df0  ( 806 bytes)  KItemGenerator::Gen_Equipment  [ok]
// 0x08073120  ( 465 bytes)  KItemGenerator::Gen_EnchasableEquipment  [ok]
// 0x08073300  ( 289 bytes)  KItemGenerator::Gen_BrokenEquipForOrg  [ok]
// 0x08073430  ( 116 bytes)  KItemGenerator::Gen_BrokenEquip  [ok]
// 0x080734b0  ( 507 bytes)  KItemGenerator::Gen_Item  [ok]
// 0x080736b0  (  76 bytes)  KItemGenerator::Gen_ExistEquipment  [ok]
// 0x08073700  (  93 bytes)  KItemGenerator::RandomCast  [ok]
// 0x08073760  ( 375 bytes)  KItemGenerator::UpgradePlatinaEquip  [ok]
// 0x080738e0  (1077 bytes)  KItemGenerator::InitCheckAttrib  [ok]
// 0x08073d20  ( 331 bytes)  KItemGenerator::Init  [ok]
// 0x08073e70  (1090 bytes)  KItemGenerator::GetGoldEquipSuiteID  [ok]

// ============================================================================
// KItemGenerator::SortSuiteEquip
// Address : 0x080715e0  |  Size: 5 bytes
// Symbol  : _ZN14KItemGenerator14SortSuiteEquipEP16KEquipPropTblIdxi
// ============================================================================
/* DWARF original prototype: void SortSuiteEquip(KItemGenerator * this, KEquipPropTblIdx *
   pRecordIndexs, int n) */

void __thiscall
KItemGenerator::SortSuiteEquip(KItemGenerator *this,KEquipPropTblIdx *pRecordIndexs,int n)

{
  return;
}

// ============================================================================
// KItemGenerator::Gen_TownPortal
// Address : 0x080715f0  |  Size: 94 bytes
// Symbol  : _ZN14KItemGenerator14Gen_TownPortalEP5KItem
// ============================================================================
/* DWARF original prototype: BOOL Gen_TownPortal(KItemGenerator * this, KItem * pItem) */

BOOL __thiscall KItemGenerator::Gen_TownPortal(KItemGenerator *this,KItem *pItem)

{
  anon_struct_dwarf_1d53d6 *sData;
  int iVar1;
  anon_struct_dwarf_40297 *paVar2;
  
  paVar2 = &pItem->m_GeneratorParam;
                    /* Unresolved local var: BOOL bEC@[???]
                       Unresolved local var: anon_struct.dwarf_206151 * pPortal@[???] */
  for (iVar1 = 9; iVar1 != 0; iVar1 = iVar1 + -1) {
    paVar2->uRandomSeed = 0;
    paVar2 = (anon_struct_dwarf_40297 *)paVar2->nGeneratorLevel;
  }
  sData = _BPT_GetRecord<KBASICPROP_TOWNPORTAL>
                    (0,(this->m_BPTLib).m_BPTTownPortal.super_KBasicPropertyTable.m_nNumOfEntries,
                     (this->m_BPTLib).m_BPTTownPortal.super_KBasicPropertyTable.m_pBuf);
  if (sData != (anon_struct_dwarf_1d53d6 *)0x0) {
    KItem::operator=(pItem,sData);
  }
  return (uint)(sData != (anon_struct_dwarf_1d53d6 *)0x0);
}

// ============================================================================
// KItemGenerator::GetMedicineCommonAttrib
// Address : 0x08071650  |  Size: 88 bytes
// Symbol  : _ZN14KItemGenerator23GetMedicineCommonAttribEiiP5KItem
// ============================================================================
/* DWARF original prototype: BOOL GetMedicineCommonAttrib(KItemGenerator * this, int nDetailType,
   int nLevel, KItem * pItem) */

BOOL __thiscall
KItemGenerator::GetMedicineCommonAttrib
          (KItemGenerator *this,int nDetailType,int nLevel,KItem *pItem)

{
  KBASICPROP_MEDICINE *sData;
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KBASICPROP_MEDICINE * pMed@[???] */
  if (pItem != (KItem *)0x0) {
    sData = _BPT_GetRecord<KBASICPROP_MEDICINE>
                      (nDetailType * 5 + -1 + nLevel,
                       (this->m_BPTLib).m_BPTMedicine.super_KBasicPropertyTable.m_nNumOfEntries,
                       (this->m_BPTLib).m_BPTMedicine.super_KBasicPropertyTable.m_pBuf);
    if (sData != (KBASICPROP_MEDICINE *)0x0) {
      KItem::operator=(pItem,sData);
      return 1;
    }
  }
  return 0;
}

// ============================================================================
// KItemGenerator::_RecordGenTime
// Address : 0x080716b0  |  Size: 29 bytes
// Symbol  : _ZN14KItemGenerator14_RecordGenTimeEP5KItem
// ============================================================================
/* DWARF original prototype: void _RecordGenTime(KItemGenerator * this, KItem * pItem) */

void __thiscall KItemGenerator::_RecordGenTime(KItemGenerator *this,KItem *pItem)

{
  DWORD DVar1;
  
                    /* Unresolved local var: DWORD dwTime@[???] */
  DVar1 = time((time_t *)0x0);
  pItem->m_dwGenTime = DVar1;
  return;
}

// ============================================================================
// KItemGenerator::Gen_Quest
// Address : 0x080716d0  |  Size: 194 bytes
// Symbol  : _ZN14KItemGenerator9Gen_QuestEiP5KItem
// ============================================================================
/* DWARF original prototype: BOOL Gen_Quest(KItemGenerator * this, int nDetailType, KItem * pItem)
    */

BOOL __thiscall KItemGenerator::Gen_Quest(KItemGenerator *this,int nDetailType,KItem *pItem)

{
  int iVar1;
  UINT UVar2;
  anon_struct_dwarf_206009 *sData;
  
                    /* Unresolved local var: BOOL bEC@[???]
                       Unresolved local var: anon_struct.dwarf_206009 * pQuest@[???] */
  (pItem->m_GeneratorParam).nGeneratorLevel[0] = 0;
  (pItem->m_GeneratorParam).nGeneratorLevel[1] = 0;
  (pItem->m_GeneratorParam).nGeneratorLevel[2] = 0;
  (pItem->m_GeneratorParam).nGeneratorLevel[3] = 0;
  (pItem->m_GeneratorParam).nGeneratorLevel[4] = 0;
  (pItem->m_GeneratorParam).nGeneratorLevel[5] = 0;
  UVar2 = g_GetRandomSeed();
  (pItem->m_GeneratorParam).uRandomSeed = UVar2;
  iVar1 = this->m_nVersion;
  (pItem->m_GeneratorParam).nLuck = 0;
  (pItem->m_GeneratorParam).nVersion = iVar1;
  sData = _BPT_GetRecord<KBASICPROP_QUEST>
                    (nDetailType,
                     (this->m_BPTLib).m_BPTQuest.super_KBasicPropertyTable.m_nNumOfEntries,
                     (this->m_BPTLib).m_BPTQuest.super_KBasicPropertyTable.m_pBuf);
  if (sData != (anon_struct_dwarf_206009 *)0x0) {
    KItem::operator=(pItem,(anon_struct_dwarf_1d528e *)sData);
    _RecordGenTime(this,pItem);
    g_Random(1);
  }
  return (uint)(sData != (anon_struct_dwarf_206009 *)0x0);
}

// ============================================================================
// KItemGenerator::Gen_MagicOrScript
// Address : 0x080717a0  |  Size: 297 bytes
// Symbol  : _ZN14KItemGenerator17Gen_MagicOrScriptEiiiiP5KItemPKi
// ============================================================================
/* DWARF original prototype: BOOL Gen_MagicOrScript(KItemGenerator * this, int nDetailType, int
   nParticularType, int nSeries, int nLevel, KItem * pItem, int * pnaryMALevel) */

BOOL __thiscall
KItemGenerator::Gen_MagicOrScript
          (KItemGenerator *this,int nDetailType,int nParticularType,int nSeries,int nLevel,
          KItem *pItem,int *pnaryMALevel)

{
  int iVar1;
  UINT UVar2;
  KBASICPROP_MAGICORSCRIPT *__src;
  KBASICPROP_MAGICORSCRIPT local_cc;
  
                    /* Unresolved local var: BOOL bEC@[???]
                       Unresolved local var: KBASICPROP_MAGICORSCRIPT MagicScript@[???]
                       Unresolved local var: KBASICPROP_MAGICORSCRIPT * pMagicScript@[???] */
  if (pnaryMALevel == (int *)0x0) {
    (pItem->m_GeneratorParam).nGeneratorLevel[0] = 0;
    (pItem->m_GeneratorParam).nGeneratorLevel[1] = 0;
    (pItem->m_GeneratorParam).nGeneratorLevel[2] = 0;
    (pItem->m_GeneratorParam).nGeneratorLevel[3] = 0;
    (pItem->m_GeneratorParam).nGeneratorLevel[4] = 0;
    (pItem->m_GeneratorParam).nGeneratorLevel[5] = 0;
  }
  else {
    (pItem->m_GeneratorParam).nGeneratorLevel[0] = *pnaryMALevel;
    (pItem->m_GeneratorParam).nGeneratorLevel[1] = pnaryMALevel[1];
    (pItem->m_GeneratorParam).nGeneratorLevel[2] = pnaryMALevel[2];
    (pItem->m_GeneratorParam).nGeneratorLevel[3] = pnaryMALevel[3];
    (pItem->m_GeneratorParam).nGeneratorLevel[4] = pnaryMALevel[4];
    (pItem->m_GeneratorParam).nGeneratorLevel[5] = pnaryMALevel[5];
  }
  UVar2 = g_GetRandomSeed();
  (pItem->m_GeneratorParam).uRandomSeed = UVar2;
  iVar1 = this->m_nVersion;
  (pItem->m_GeneratorParam).nLuck = 0;
  (pItem->m_GeneratorParam).nVersion = iVar1;
  __src = KBPT_MagicOrScript::FindRecord
                    (&(this->m_BPTLib).m_BPTMagicOrScript,nDetailType,nParticularType);
  if (__src != (KBASICPROP_MAGICORSCRIPT *)0x0) {
    memcpy(&local_cc,__src,0xbc);
    local_cc.super_KBASICPROP_BASEDATA.m_nLevel = nLevel;
    KItem::operator=(pItem,&local_cc);
    (pItem->m_CommonAttrib).nSeries = nSeries;
    _RecordGenTime(this,pItem);
    g_Random(1);
  }
  return (uint)(__src != (KBASICPROP_MAGICORSCRIPT *)0x0);
}

// ============================================================================
// KItemGenerator::KItemGenerator
// Address : 0x080718d0  |  Size: 63 bytes
// Symbol  : _ZN14KItemGeneratorC1Ev
// ============================================================================
/* DWARF original prototype: void KItemGenerator(KItemGenerator * this) */

void __thiscall KItemGenerator::KItemGenerator(KItemGenerator *this)

{
  _Rb_tree_node_base *p_Var1;
  
  KLibOfBPT::KLibOfBPT(&this->m_BPTLib);
  p_Var1 = &(this->m_mapCheckNewItem)._M_t._M_impl._M_header;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_node_count = 0;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_right = p_Var1;
  return;
}

// ============================================================================
// KItemGenerator::~KItemGenerator
// Address : 0x08071910  |  Size: 71 bytes
// Symbol  : _ZN14KItemGeneratorD1Ev
// ============================================================================
/* DWARF original prototype: void ~KItemGenerator(KItemGenerator * this, int __in_chrg) */

void __thiscall KItemGenerator::~KItemGenerator(KItemGenerator *this,int __in_chrg)

{
                    /* try { // try from 0807192f to 08071933 has its CatchHandler @ 08071945 */
  std::
  _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
  ::_M_erase(&(this->m_mapCheckNewItem)._M_t,
             (_Rb_tree_node<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> *)
             (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_parent);
  KLibOfBPT::~KLibOfBPT(&this->m_BPTLib,__in_chrg);
  return;
}

// ============================================================================
// KItemGenerator::~KItemGenerator
// Address : 0x08071960  |  Size: 71 bytes
// Symbol  : _ZN14KItemGeneratorD2Ev
// ============================================================================
/* DWARF original prototype: void ~KItemGenerator(KItemGenerator * this, int __in_chrg) */

void __thiscall KItemGenerator::~KItemGenerator(KItemGenerator *this,int __in_chrg)

{
                    /* try { // try from 0807197f to 08071983 has its CatchHandler @ 08071995 */
  std::
  _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
  ::_M_erase(&(this->m_mapCheckNewItem)._M_t,
             (_Rb_tree_node<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> *)
             (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_parent);
  KLibOfBPT::~KLibOfBPT(&this->m_BPTLib,__in_chrg);
  return;
}

// ============================================================================
// KItemGenerator::Gen_Medicine
// Address : 0x080719b0  |  Size: 139 bytes
// Symbol  : _ZN14KItemGenerator12Gen_MedicineEiiiP5KItem
// ============================================================================
/* DWARF original prototype: BOOL Gen_Medicine(KItemGenerator * this, int nDetailType, int nLevel,
   int nVersion, KItem * pItem) */

BOOL __thiscall
KItemGenerator::Gen_Medicine
          (KItemGenerator *this,int nDetailType,int nLevel,int nVersion,KItem *pItem)

{
  int iVar1;
  UINT UVar2;
  KBASICPROP_MEDICINE *sData;
  
                    /* Unresolved local var: BOOL bEC@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: KBASICPROP_MEDICINE * pMed@[???] */
  UVar2 = g_GetRandomSeed();
  (pItem->m_GeneratorParam).uRandomSeed = UVar2;
  iVar1 = this->m_nVersion;
  (pItem->m_GeneratorParam).nLuck = 0;
  (pItem->m_GeneratorParam).nVersion = iVar1;
  sData = _BPT_GetRecord<KBASICPROP_MEDICINE>
                    (nDetailType * 5 + -1 + nLevel,
                     (this->m_BPTLib).m_BPTMedicine.super_KBasicPropertyTable.m_nNumOfEntries,
                     (this->m_BPTLib).m_BPTMedicine.super_KBasicPropertyTable.m_pBuf);
  if (sData != (KBASICPROP_MEDICINE *)0x0) {
    KItem::operator=(pItem,sData);
    g_Random(1);
  }
  return (uint)(sData != (KBASICPROP_MEDICINE *)0x0);
}

// ============================================================================
// KItemGenerator::GetExtSuiteId
// Address : 0x08071a40  |  Size: 149 bytes
// Symbol  : _ZN14KItemGenerator13GetExtSuiteIdE16KEquipPropTblIdxRiS1_Pi
// ============================================================================
/* DWARF original prototype: void GetExtSuiteId(KItemGenerator * this, KEquipPropTblIdx
   pRecordIndex, int * nSuiteId, int * nSuiteNo, int * anSkillId) */

void __thiscall
KItemGenerator::GetExtSuiteId
          (KItemGenerator *this,KEquipPropTblIdx pRecordIndex,int *nSuiteId,int *nSuiteNo,
          int *anSkillId)

{
  KBASICPROP_EQUIP_PLATINA *pKVar1;
  
  if (pRecordIndex.nQuality == 1) {
                    /* Unresolved local var: KBASICPROP_EQUIPMENT_GOLD * pEquip@[DW_OP_reg0(EAX)] */
    pKVar1 = (KBASICPROP_EQUIP_PLATINA *)
             _BPT_GetRecord<KBASICPROP_EQUIPMENT_GOLD>
                       (pRecordIndex.nRecordIdx,
                        (this->m_BPTLib).m_BPTGoldEq.super_KBasicPropertyTable.m_nNumOfEntries,
                        (this->m_BPTLib).m_BPTGoldEq.super_KBasicPropertyTable.m_pBuf);
  }
  else {
    if (pRecordIndex.nQuality != 4) {
      return;
    }
                    /* Unresolved local var: KBASICPROP_EQUIP_PLATINA * pEquip@[???] */
    pKVar1 = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                       (pRecordIndex.nRecordIdx,
                        (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.m_nNumOfEntries
                        ,(this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.m_pBuf);
  }
  *nSuiteId = (pKVar1->super_KBASICPROP_EQUIP_EXT_SUITE).m_nExtSuiteID;
  *nSuiteNo = (pKVar1->super_KBASICPROP_EQUIP_EXT_SUITE).m_nExtSuiteNo;
  *anSkillId = (pKVar1->super_KBASICPROP_EQUIP_EXT_SUITE).m_anExtMagicIndex[0];
  anSkillId[1] = (pKVar1->super_KBASICPROP_EQUIP_EXT_SUITE).m_anExtMagicIndex[1];
  return;
}

// ============================================================================
// KItemGenerator::CheckNewItemMagicAttrib
// Address : 0x08071ae0  |  Size: 227 bytes
// Symbol  : _ZN14KItemGenerator23CheckNewItemMagicAttribEP12KMagicAttribi
// ============================================================================
/* DWARF original prototype: BOOL CheckNewItemMagicAttrib(KItemGenerator * this, KMagicAttrib *
   pGenAttrib, int nVersion) */

BOOL __thiscall
KItemGenerator::CheckNewItemMagicAttrib(KItemGenerator *this,KMagicAttrib *pGenAttrib,int nVersion)

{
  int param3;
  int param2;
  KMagicAttrib *__k;
  int i;
  _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> local_34 [3];
  _Rb_tree_node_base *local_28 [6];
  
                    /* Unresolved local var: KMagicAttrib * pAttrib@[???] */
  if (pGenAttrib != (KMagicAttrib *)0x0) {
    if ((this->m_mapCheckNewItem)._M_t._M_impl._M_node_count != 0) {
      i = 0;
      __k = pGenAttrib;
      while( true ) {
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>
                       I@[???] */
        if (0 < pGenAttrib->nAttribType) {
          std::
          _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
          ::find(local_34,&(this->m_mapCheckNewItem)._M_t,&__k->nAttribType);
          if (&(this->m_mapCheckNewItem)._M_t._M_impl._M_header != local_34[0]._M_node) {
                    /* Unresolved local var: TCheckNewItemAttrib CheckAttrib@[???] */
            local_28[0] = local_34[0]._M_node[1]._M_parent;
            local_28[1] = local_34[0]._M_node[1]._M_left;
            local_28[2] = local_34[0]._M_node[1]._M_right;
            local_28[3] = (_Rb_tree_node_base *)local_34[0]._M_node[2]._M_color;
            local_28[4] = local_34[0]._M_node[2]._M_parent;
            param2 = 0;
            local_28[5] = local_34[0]._M_node[2]._M_left;
            do {
                    /* Unresolved local var: int j@[???] */
              if ((local_28[param2] != (_Rb_tree_node_base *)0xffffffff) &&
                 ((param3 = pGenAttrib->nValue[param2], param3 <= (int)local_28[param2 + 3] ||
                  ((int)local_28[param2] <= param3)))) {
                printf("CheckNewItemMagicAttrib: When Creating NewItem, Found MagicAttribData Beyond Limit , so ReNew. Item\'s MagicType %d, Value%d = %d\n"
                       ,__k->nAttribType,param2,param3);
                return 0;
              }
              param2 = param2 + 1;
            } while (param2 != 3);
          }
        }
        i = i + 1;
        __k = __k + 2;
        if (i == 6) break;
        pGenAttrib = pGenAttrib + 1;
      }
    }
  }
  return 1;
}

// ============================================================================
// KItemGenerator::KItemGenerator
// Address : 0x08071bd0  |  Size: 63 bytes
// Symbol  : _ZN14KItemGeneratorC2Ev
// ============================================================================
/* DWARF original prototype: void KItemGenerator(KItemGenerator * this) */

void __thiscall KItemGenerator::KItemGenerator(KItemGenerator *this)

{
  _Rb_tree_node_base *p_Var1;
  
  KLibOfBPT::KLibOfBPT(&this->m_BPTLib);
  p_Var1 = &(this->m_mapCheckNewItem)._M_t._M_impl._M_header;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_node_count = 0;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_right = p_Var1;
  return;
}

// ============================================================================
// KItemGenerator::SetPlatinaItemMagicAttributes
// Address : 0x08071c10  |  Size: 498 bytes
// Symbol  : _ZN14KItemGenerator29SetPlatinaItemMagicAttributesEPK24KBASICPROP_EQUIP_PLATINA18PLATINA_ITEM_LEVELP12KMagicAttribPi
// ============================================================================
/* DWARF original prototype: void SetPlatinaItemMagicAttributes(KItemGenerator * this,
   KBASICPROP_EQUIP_PLATINA * pProp, PLATINA_ITEM_LEVEL nLevel, KMagicAttrib * pAttribute, int *
   pnCurDurability) */

void __thiscall
KItemGenerator::SetPlatinaItemMagicAttributes
          (KItemGenerator *this,KBASICPROP_EQUIP_PLATINA *pProp,PLATINA_ITEM_LEVEL nLevel,
          KMagicAttrib *pAttribute,int *pnCurDurability)

{
  int iVar1;
  anon_struct_dwarf_1d4798 *paVar2;
  anon_struct_dwarf_1d4798 *paVar3;
  int iVar4;
  int iVar5;
  anon_struct_dwarf_1d4540 *local_cc;
  int i;
  anon_struct_dwarf_1d4540 local_b8 [6];
  
                    /* Unresolved local var: anon_struct.dwarf_205275[6] arMAParams@[???]
                       Unresolved local var: int nStepCount@[???] */
  memset(local_b8,0,0xa8);
  local_cc = local_b8;
  i = 0;
  do {
                    /* Unresolved local var: int nMinIndex@[???]
                       Unresolved local var: int nMaxIndex@[???]
                       Unresolved local var: anon_struct.dwarf_2054cd * pMinMagic@[???]
                       Unresolved local var: anon_struct.dwarf_2054cd * pMaxMagic@[???] */
    iVar5 = pProp->m_anMagicIndex[i][0];
    iVar4 = pProp->m_anMagicIndex[i][1];
    if ((0 < iVar5) && (0 < iVar4)) {
      paVar2 = _BPT_GetRecord<KMAGICATTRIB_TABFILE>
                         (iVar5 + -1,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_nNumOfEntries,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_pBuf);
      paVar3 = _BPT_GetRecord<KMAGICATTRIB_TABFILE>
                         (iVar4 + -1,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_nNumOfEntries,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_pBuf);
      if ((paVar2 != (anon_struct_dwarf_1d4798 *)0x0) && (paVar3 != (anon_struct_dwarf_1d4798 *)0x0)
         ) {
                    /* Unresolved local var: anon_struct.dwarf_205275 * pMin@[???]
                       Unresolved local var: anon_struct.dwarf_205275 * pMax@[???]
                       Unresolved local var: anon_struct.dwarf_205275 * pDst@[???] */
        local_cc->nPropKind = (paVar2->m_MagicAttrib).nPropKind;
        iVar5 = 1;
        do {
                    /* Unresolved local var: int j@[???] */
          iVar4 = (paVar3->m_MagicAttrib).aryRange[iVar5 + -1].nMin;
          iVar1 = (paVar2->m_MagicAttrib).aryRange[iVar5 + -1].nMin;
          if (nLevel == MIN_PLATINA_LEVEL) {
            local_cc->aryRange[iVar5 + -1].nMin = iVar1;
            iVar4 = (paVar2->m_MagicAttrib).aryRange[iVar5 + -1].nMax;
          }
          else if (nLevel == MAX_PLATINA_LEVEL) {
            local_cc->aryRange[iVar5 + -1].nMin = iVar4;
            iVar4 = (paVar3->m_MagicAttrib).aryRange[iVar5 + -1].nMax;
          }
          else {
            if (iVar4 != iVar1) {
              iVar4 = (int)((iVar4 - iVar1) * nLevel) / 10 + iVar1;
            }
            iVar1 = (paVar2->m_MagicAttrib).aryRange[iVar5 + -1].nMax;
            local_cc->aryRange[iVar5 + -1].nMin = iVar4;
            iVar4 = (paVar3->m_MagicAttrib).aryRange[iVar5 + -1].nMax;
            if (iVar4 != iVar1) {
              iVar4 = (int)((iVar4 - iVar1) * nLevel) / 10 + iVar1;
            }
          }
          local_cc->aryRange[iVar5 + -1].nMax = iVar4;
          iVar5 = iVar5 + 1;
        } while (iVar5 != 4);
      }
    }
    i = i + 1;
    local_cc = local_cc + 1;
  } while (i != 6);
  KItem::SetAttribute_MA(local_b8,pAttribute,6,pnCurDurability,(KMAGICATTR_SCALE *)0x0);
  return;
}

// ============================================================================
// KItemGenerator::SetPlatinaItemMagicAttributes
// Address : 0x08071e10  |  Size: 498 bytes
// Symbol  : _ZN14KItemGenerator29SetPlatinaItemMagicAttributesEPK24KBASICPROP_EQUIP_PLATINAP16KMAGICATTR_SCALE18PLATINA_ITEM_LEVELP12KMagicAttribPi
// ============================================================================
/* DWARF original prototype: void SetPlatinaItemMagicAttributes(KItemGenerator * this,
   KBASICPROP_EQUIP_PLATINA * pProp, KMAGICATTR_SCALE * pScales, PLATINA_ITEM_LEVEL nLevel,
   KMagicAttrib * pAttribute, int * pnCurDurability) */

void __thiscall
KItemGenerator::SetPlatinaItemMagicAttributes
          (KItemGenerator *this,KBASICPROP_EQUIP_PLATINA *pProp,KMAGICATTR_SCALE *pScales,
          PLATINA_ITEM_LEVEL nLevel,KMagicAttrib *pAttribute,int *pnCurDurability)

{
  int iVar1;
  anon_struct_dwarf_1d4798 *paVar2;
  anon_struct_dwarf_1d4798 *paVar3;
  int iVar4;
  int iVar5;
  anon_struct_dwarf_1d4540 *local_cc;
  int i;
  anon_struct_dwarf_1d4540 local_b8 [6];
  
                    /* Unresolved local var: anon_struct.dwarf_205275[6] arMAParams@[???]
                       Unresolved local var: int nStepCount@[???] */
  memset(local_b8,0,0xa8);
  local_cc = local_b8;
  i = 0;
  do {
                    /* Unresolved local var: int nMinIndex@[???]
                       Unresolved local var: int nMaxIndex@[???]
                       Unresolved local var: anon_struct.dwarf_2054cd * pMinMagic@[???]
                       Unresolved local var: anon_struct.dwarf_2054cd * pMaxMagic@[???] */
    iVar5 = pProp->m_anMagicIndex[i][0];
    iVar4 = pProp->m_anMagicIndex[i][1];
    if ((0 < iVar5) && (0 < iVar4)) {
      paVar2 = _BPT_GetRecord<KMAGICATTRIB_TABFILE>
                         (iVar5 + -1,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_nNumOfEntries,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_pBuf);
      paVar3 = _BPT_GetRecord<KMAGICATTRIB_TABFILE>
                         (iVar4 + -1,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_nNumOfEntries,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_pBuf);
      if ((paVar2 != (anon_struct_dwarf_1d4798 *)0x0) && (paVar3 != (anon_struct_dwarf_1d4798 *)0x0)
         ) {
                    /* Unresolved local var: anon_struct.dwarf_205275 * pMin@[???]
                       Unresolved local var: anon_struct.dwarf_205275 * pMax@[???]
                       Unresolved local var: anon_struct.dwarf_205275 * pDst@[???] */
        local_cc->nPropKind = (paVar2->m_MagicAttrib).nPropKind;
        iVar5 = 1;
        do {
                    /* Unresolved local var: int j@[???] */
          iVar4 = (paVar3->m_MagicAttrib).aryRange[iVar5 + -1].nMin;
          iVar1 = (paVar2->m_MagicAttrib).aryRange[iVar5 + -1].nMin;
          if (nLevel == MIN_PLATINA_LEVEL) {
            local_cc->aryRange[iVar5 + -1].nMin = iVar1;
            iVar4 = (paVar2->m_MagicAttrib).aryRange[iVar5 + -1].nMax;
          }
          else if (nLevel == MAX_PLATINA_LEVEL) {
            local_cc->aryRange[iVar5 + -1].nMin = iVar4;
            iVar4 = (paVar3->m_MagicAttrib).aryRange[iVar5 + -1].nMax;
          }
          else {
            if (iVar4 != iVar1) {
              iVar4 = (int)((iVar4 - iVar1) * nLevel) / 10 + iVar1;
            }
            iVar1 = (paVar2->m_MagicAttrib).aryRange[iVar5 + -1].nMax;
            local_cc->aryRange[iVar5 + -1].nMin = iVar4;
            iVar4 = (paVar3->m_MagicAttrib).aryRange[iVar5 + -1].nMax;
            if (iVar4 != iVar1) {
              iVar4 = (int)((iVar4 - iVar1) * nLevel) / 10 + iVar1;
            }
          }
          local_cc->aryRange[iVar5 + -1].nMax = iVar4;
          iVar5 = iVar5 + 1;
        } while (iVar5 != 4);
      }
    }
    i = i + 1;
    local_cc = local_cc + 1;
  } while (i != 6);
  KItem::SetAttribute_MA_Scale(pScales,local_b8,pAttribute,6,pnCurDurability);
  return;
}

// ============================================================================
// KItemGenerator::Gen_GoldEquipment
// Address : 0x08072010  |  Size: 502 bytes
// Symbol  : _ZN14KItemGenerator17Gen_GoldEquipmentEiP5KItemiP16KMAGICATTR_SCALE
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: BOOL Gen_GoldEquipment(KItemGenerator * this, int nDetailType, KItem *
   pItem, BOOL bNewEq, KMAGICATTR_SCALE * pScales) */

BOOL __thiscall
KItemGenerator::Gen_GoldEquipment
          (KItemGenerator *this,int nDetailType,KItem *pItem,BOOL bNewEq,KMAGICATTR_SCALE *pScales)

{
  UINT nSeed;
  UINT UVar1;
  KBASICPROP_EQUIPMENT_GOLD *pData;
  anon_struct_dwarf_1d4798 *paVar2;
  int iVar3;
  UINT uOldSeed;
  anon_struct_dwarf_1d4540 local_b8 [6];
  
                    /* Unresolved local var: KBASICPROP_EQUIPMENT_GOLD * pGoldEq@[???]
                       Unresolved local var: anon_struct.dwarf_205275[6] arMACorePara@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int nCount@[???] */
  nSeed = g_GetRandomSeed();
  if (bNewEq == 0) {
    g_RandomSeed((pItem->m_GeneratorParam).uRandomSeed);
  }
  else {
    UVar1 = g_GetRandomSeed();
    (pItem->m_GeneratorParam).uRandomSeed = UVar1;
    (pItem->m_GeneratorParam).nVersion = this->m_nVersion;
  }
  pData = _BPT_GetRecord<KBASICPROP_EQUIPMENT_GOLD>
                    (nDetailType,
                     (this->m_BPTLib).m_BPTGoldEq.super_KBasicPropertyTable.m_nNumOfEntries,
                     (this->m_BPTLib).m_BPTGoldEq.super_KBasicPropertyTable.m_pBuf);
  if (pData == (KBASICPROP_EQUIPMENT_GOLD *)0x0) {
    KSG_LogFile::printf_t
              (&::::g_NewLogFile,
               "KItemGenerator::Gen_GoldEquipment Error:nDetailType(%d), bNewEq(%d)",nDetailType,
               bNewEq);
    return 0;
  }
  KItem::SetAttrib_CBR(pItem,(KBASICPROP_EQUIPMENT *)pData);
  (pItem->m_CommonAttrib).nRecordIndex = nDetailType;
  (pItem->m_CommonAttrib).nItemQuality = 1;
  iVar3 = 0;
  pItem->m_nBelongSuiteID =
       (pData->super_KBASICPROP_EQUIP_EXT_SUITE).super_KBASICPROP_EQUIP_SUITE.m_nSuiteID;
  memset(local_b8,0,0xa8);
  do {
                    /* Unresolved local var: anon_struct.dwarf_2054cd * pMagic@[???] */
    if (-1 < pData->m_naryMagicIndex[0]) {
      paVar2 = _BPT_GetRecord<KMAGICATTRIB_TABFILE>
                         (pData->m_naryMagicIndex[0] + -1,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_nNumOfEntries,
                          (this->m_BPTLib).m_BPTGoldEqMagicAttrib.super_KBPT_MagicAttrib_TF.
                          super_KBasicPropertyTable.m_pBuf);
      if (paVar2 != (anon_struct_dwarf_1d4798 *)0x0) {
        *(int *)((int)local_b8[0].aryRange + iVar3 + -4) = (paVar2->m_MagicAttrib).nPropKind;
        *(int *)((int)&local_b8[0].aryRange[0].nMin + iVar3) =
             (paVar2->m_MagicAttrib).aryRange[0].nMin;
        *(int *)((int)&local_b8[0].aryRange[0].nMax + iVar3) =
             (paVar2->m_MagicAttrib).aryRange[0].nMax;
        *(int *)((int)&local_b8[0].aryRange[1].nMin + iVar3) =
             (paVar2->m_MagicAttrib).aryRange[1].nMin;
        *(int *)((int)&local_b8[0].aryRange[1].nMax + iVar3) =
             (paVar2->m_MagicAttrib).aryRange[1].nMax;
        *(int *)((int)&local_b8[0].aryRange[2].nMin + iVar3) =
             (paVar2->m_MagicAttrib).aryRange[2].nMin;
        *(int *)((int)&local_b8[0].aryRange[2].nMax + iVar3) =
             (paVar2->m_MagicAttrib).aryRange[2].nMax;
      }
    }
    iVar3 = iVar3 + 0x1c;
    pData = (KBASICPROP_EQUIPMENT_GOLD *)
            ((pData->super_KBASICPROP_EQUIP_EXT_SUITE).super_KBASICPROP_EQUIP_SUITE.
             super_KBASICPROP_EQUIPMENT.super_KBASICPROP_BASEDATA.m_szName + 4);
  } while (iVar3 != 0xa8);
  KItem::SetAttrib_MA(pItem,local_b8,pScales);
  KItem::SetExtSuiteAttrib(pItem);
  _RecordGenTime(this,pItem);
  if (bNewEq == 0) {
    g_RandomSeed(nSeed);
    return 1;
  }
  return 1;
}

// ============================================================================
// KItemGenerator::GetGoldItemMAScales
// Address : 0x08072210  |  Size: 115 bytes
// Symbol  : _ZN14KItemGenerator19GetGoldItemMAScalesEjiP16KMAGICATTR_SCALE
// ============================================================================
/* DWARF original prototype: BOOL GetGoldItemMAScales(KItemGenerator * this, UINT nRandSeed, int
   nRecordIndex, KMAGICATTR_SCALE * pScales) */

BOOL __thiscall
KItemGenerator::GetGoldItemMAScales
          (KItemGenerator *this,UINT nRandSeed,int nRecordIndex,KMAGICATTR_SCALE *pScales)

{
  BOOL BVar1;
  KItem local_284;
  
                    /* Unresolved local var: KItem item@[???] */
  KItem::KItem(&local_284);
  local_284.m_GeneratorParam.uRandomSeed = nRandSeed;
                    /* try { // try from 08072256 to 0807225a has its CatchHandler @ 08072271 */
  BVar1 = Gen_GoldEquipment(this,nRecordIndex,&local_284,0,pScales);
  KItem::~KItem(&local_284,nRecordIndex);
  return BVar1;
}

// ============================================================================
// KItemGenerator::GetPlatinaItemMagicAttributes
// Address : 0x08072290  |  Size: 163 bytes
// Symbol  : _ZN14KItemGenerator29GetPlatinaItemMagicAttributesEPK5KItemi18PLATINA_ITEM_LEVELP12KMagicAttrib
// ============================================================================
/* DWARF original prototype: BOOL GetPlatinaItemMagicAttributes(KItemGenerator * this, KItem *
   pItem, int nRecordIdx, PLATINA_ITEM_LEVEL nLevel, KMagicAttrib * attrs) */

BOOL __thiscall
KItemGenerator::GetPlatinaItemMagicAttributes
          (KItemGenerator *this,KItem *pItem,int nRecordIdx,PLATINA_ITEM_LEVEL nLevel,
          KMagicAttrib *attrs)

{
  KBASICPROP_EQUIP_PLATINA *pProp;
  BOOL BVar1;
  KMAGICATTR_SCALE local_a0 [18];
  
                    /* Unresolved local var: KBASICPROP_EQUIP_PLATINA * pPlatinaProp@[???]
                       Unresolved local var: KMAGICATTR_SCALE[18] aScales@[???] */
  pProp = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                    (nRecordIdx,
                     (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.m_nNumOfEntries,
                     (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.m_pBuf);
  if ((pProp == (KBASICPROP_EQUIP_PLATINA *)0x0) ||
     (BVar1 = GetGoldItemMAScales(this,(pItem->m_GeneratorParam).uRandomSeed,nRecordIdx,local_a0),
     BVar1 == 0)) {
    return 0;
  }
  SetPlatinaItemMagicAttributes(this,pProp,local_a0,nLevel,attrs,(int *)0x0);
  return 1;
}

// ============================================================================
// KItemGenerator::GetPlatinaItemAttributes
// Address : 0x08072340  |  Size: 307 bytes
// Symbol  : _ZN14KItemGenerator24GetPlatinaItemAttributesEPK5KItemi18PLATINA_ITEM_LEVELP15KITEM_ATTRIBUTE
// ============================================================================
/* DWARF original prototype: BOOL GetPlatinaItemAttributes(KItemGenerator * this, KItem * pItem, int
   nRecordIdx, PLATINA_ITEM_LEVEL nLevel, KITEM_ATTRIBUTE * pAttribute) */

BOOL __thiscall
KItemGenerator::GetPlatinaItemAttributes
          (KItemGenerator *this,KItem *pItem,int nRecordIdx,PLATINA_ITEM_LEVEL nLevel,
          KITEM_ATTRIBUTE *pAttribute)

{
  int iVar1;
  KBASICPROP_EQUIP_PLATINA *pProp;
  BOOL BVar2;
  KMAGICATTR_SCALE local_a0 [18];
  
                    /* Unresolved local var: KBASICPROP_EQUIP_PLATINA * pPlatinaProp@[???]
                       Unresolved local var: KMAGICATTR_SCALE[18] aScales@[???] */
  pProp = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                    (nRecordIdx,
                     (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.m_nNumOfEntries,
                     (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.m_pBuf);
  if ((pProp == (KBASICPROP_EQUIP_PLATINA *)0x0) ||
     (BVar2 = GetGoldItemMAScales(this,(pItem->m_GeneratorParam).uRandomSeed,nRecordIdx,local_a0),
     BVar2 == 0)) {
    return 0;
  }
  iVar1 = (pProp->super_KBASICPROP_EQUIP_EXT_SUITE).super_KBASICPROP_EQUIP_SUITE.m_nSuiteID;
  pAttribute->dwLeftTime = 0xffffffff;
  pAttribute->nSuiteID = iVar1;
  KItem::SetAttribute_Common((KBASICPROP_BASEDATA *)pProp,(anon_struct_dwarf_1d5b9f *)pAttribute);
  KItem::SetAttribute_Base
            ((anon_struct_dwarf_1d44ee *)
             (pProp->super_KBASICPROP_EQUIP_EXT_SUITE).super_KBASICPROP_EQUIP_SUITE.
             super_KBASICPROP_EQUIPMENT.m_aryPropBasic,pAttribute->aattrBase,7,
             pAttribute->pnCurDurability,pAttribute->pnMaxDurability,&pAttribute->dwLeftTime);
  KItem::SetAttribute_Req
            ((anon_struct_dwarf_1d4517 *)
             (pProp->super_KBASICPROP_EQUIP_EXT_SUITE).super_KBASICPROP_EQUIP_SUITE.
             super_KBASICPROP_EQUIPMENT.m_aryPropReq,pAttribute->aattrLimit,6);
  SetPlatinaItemMagicAttributes
            (this,pProp,local_a0,nLevel,pAttribute->aattrMagic,pAttribute->pnCurDurability);
  return 1;
}

// ============================================================================
// KItemGenerator::MakePlatinaItem
// Address : 0x08072480  |  Size: 585 bytes
// Symbol  : _ZN14KItemGenerator15MakePlatinaItemEP5KItemi18PLATINA_ITEM_LEVEL
// ============================================================================
/* DWARF original prototype: BOOL MakePlatinaItem(KItemGenerator * this, KItem * pItem, int
   nRecordIdx, PLATINA_ITEM_LEVEL nLevel) */

BOOL __thiscall
KItemGenerator::MakePlatinaItem
          (KItemGenerator *this,KItem *pItem,int nRecordIdx,PLATINA_ITEM_LEVEL nLevel)

{
  KMagicAttrib *pKVar1;
  KMagicAttrib *pKVar2;
  BOOL BVar3;
  int iVar4;
  BOOL BVar5;
  int iVar6;
  KITEM_ATTRIBUTE local_1d4;
  
                    /* Unresolved local var: KITEM_ATTRIBUTE attr@[???] */
  pKVar2 = local_1d4.aattrBase + 1;
  pKVar1 = local_1d4.aattrLimit + 1;
  do {
    pKVar2[-1].nAttribType = 0;
    pKVar2[-1].nValue[2] = 0;
    pKVar2[-1].nValue[1] = 0;
    pKVar2[-1].nValue[0] = 0;
    pKVar2 = pKVar2 + 1;
  } while (pKVar2 != pKVar1);
  pKVar2 = local_1d4.aattrMagic + 1;
  do {
    pKVar1[-1].nAttribType = 0;
    pKVar1[-1].nValue[2] = 0;
    pKVar1[-1].nValue[1] = 0;
    pKVar1[-1].nValue[0] = 0;
    pKVar1 = pKVar1 + 1;
  } while (pKVar1 != pKVar2);
  do {
    pKVar2[-1].nAttribType = 0;
    pKVar2[-1].nValue[2] = 0;
    pKVar2[-1].nValue[1] = 0;
    pKVar2[-1].nValue[0] = 0;
    pKVar2 = pKVar2 + 1;
  } while ((KITEM_ATTRIBUTE *)pKVar2 != &local_1d4 + 1);
  memset(&local_1d4,0,0x1c4);
  local_1d4.pnCurDurability = &pItem->m_nCurrentDur;
  local_1d4.pnMaxDurability = &pItem->m_nMaxDurability;
  BVar3 = GetPlatinaItemAttributes(this,pItem,nRecordIdx,nLevel,&local_1d4);
  BVar5 = 0;
  if (BVar3 != 0) {
    if (5 < (int)nLevel) {
      pKVar2 = local_1d4.aattrMagic;
      do {
                    /* Unresolved local var: KMagicAttrib * pMagicAttrs@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: KMagicAttrib * pBasicAttrs@[???]
                       Unresolved local var: int nFree@[???] */
        if (*(int *)((int)pKVar2 + ((int)&local_1d4 - (int)&local_1d4)) == 0x2b) {
          pKVar2->nAttribType = 0xda;
          pKVar2->nValue[0] = 5;
          pKVar2->nValue[1] = -1;
          pKVar2->nValue[2] = -1;
          break;
        }
        pKVar2 = pKVar2 + 1;
      } while (pKVar2 != (KMagicAttrib *)&local_1d4.nSuiteID);
      iVar4 = 0;
      iVar6 = -1;
      pKVar2 = local_1d4.aattrBase;
      do {
        if (pKVar2->nAttribType < 1) {
          if (iVar6 < 0) {
            iVar6 = iVar4;
          }
        }
        else if (pKVar2->nAttribType == 0x1f) goto LAB_080725f9;
        iVar4 = iVar4 + 1;
        pKVar2 = pKVar2 + 1;
      } while (iVar4 != 7);
      if (-1 < iVar6) {
        local_1d4.aattrBase[iVar6].nAttribType = 0x1f;
        local_1d4.aattrBase[iVar6].nValue[0] = -1;
        local_1d4.aattrBase[iVar6].nValue[1] = -1;
        local_1d4.aattrBase[iVar6].nValue[2] = -1;
      }
LAB_080725f9:
      pItem->m_nCurrentDur = 0x50;
      pItem->m_nMaxDurability = 0x50;
    }
    pItem->m_dwLeftUsageTime = local_1d4.dwLeftTime;
    pItem->m_nBelongSuiteID = local_1d4.nSuiteID;
    memcpy(pItem,&local_1d4,0x84);
    memcpy(pItem->m_aryBaseAttrib,local_1d4.aattrBase,0x70);
    memcpy(pItem->m_aryRequireAttrib,local_1d4.aattrLimit,0x60);
    memcpy(pItem->m_aryMagicAttrib,local_1d4.aattrMagic,0x60);
    BVar5 = 1;
    (pItem->m_CommonAttrib).nItemQuality = 4;
  }
  return BVar5;
}

// ============================================================================
// KItemGenerator::UpgradeGoldToPlatinaEquip
// Address : 0x080726d0  |  Size: 226 bytes
// Symbol  : _ZN14KItemGenerator25UpgradeGoldToPlatinaEquipEP5KItem
// ============================================================================
/* DWARF original prototype: BOOL UpgradeGoldToPlatinaEquip(KItemGenerator * this, KItem * pItem) */

BOOL __thiscall KItemGenerator::UpgradeGoldToPlatinaEquip(KItemGenerator *this,KItem *pItem)

{
  int iVar1;
  int nRecordIdx;
  BOOL BVar2;
  UINT nSeed;
  int iVar3;
  DWORD DVar4;
  
                    /* Unresolved local var: PLATINA_ITEM_LEVEL nLevel@[???]
                       Unresolved local var: int nRecordIndex@[???]
                       Unresolved local var: int nCurDurability@[???]
                       Unresolved local var: int nMaxDurability@[???]
                       Unresolved local var: UINT nOldSeed@[???] */
  BVar2 = 0;
  if ((pItem->m_CommonAttrib).nItemQuality == 1) {
    iVar1 = pItem->m_nMaxDurability;
    nRecordIdx = (pItem->m_CommonAttrib).nRecordIndex;
    iVar3 = pItem->m_nCurrentDur;
    nSeed = g_GetRandomSeed();
    g_RandomSeed((pItem->m_GeneratorParam).uRandomSeed);
    BVar2 = MakePlatinaItem(this,pItem,nRecordIdx,MIN_PLATINA_LEVEL);
    if (BVar2 == 0) {
      g_RandomSeed(nSeed);
      BVar2 = 0;
    }
    else {
      if (0xffff < iVar3) {
        iVar3 = 0xffff;
      }
      pItem->m_nCurrentDur = iVar3;
                    /* Unresolved local var: BYTE btOldValue@[???] */
      pItem->m_arybtExParam[0] = '\0';
      (pItem->m_CommonAttrib).nRecordIndex = nRecordIdx;
      pItem->m_nMaxDurability = iVar1;
      g_RandomSeed(nSeed);
      DVar4 = gCalcItemExchangeValue(pItem);
      pItem->m_dwExchangeValue = DVar4;
      DVar4 = gCalcItemFortuneValue(pItem);
      pItem->m_dwFortuneValue = DVar4;
      BVar2 = 1;
    }
  }
  return BVar2;
}

// ============================================================================
// KItemGenerator::Gen_PlatinaEquipment
// Address : 0x080727c0  |  Size: 201 bytes
// Symbol  : _ZN14KItemGenerator20Gen_PlatinaEquipmentEiP5KItemi
// ============================================================================
/* DWARF original prototype: BOOL Gen_PlatinaEquipment(KItemGenerator * this, int nRecordIdx, KItem
   * pItem, BOOL bNewEq) */

BOOL __thiscall
KItemGenerator::Gen_PlatinaEquipment(KItemGenerator *this,int nRecordIdx,KItem *pItem,BOOL bNewEq)

{
  UINT nSeed;
  UINT UVar1;
  BOOL BVar2;
  BOOL BVar3;
  UINT uOldSeed;
  
  nSeed = g_GetRandomSeed();
  if (bNewEq == 0) {
    g_RandomSeed((pItem->m_GeneratorParam).uRandomSeed);
  }
  else {
    UVar1 = g_GetRandomSeed();
    (pItem->m_GeneratorParam).uRandomSeed = UVar1;
    (pItem->m_GeneratorParam).nVersion = this->m_nVersion;
  }
  if (10 < pItem->m_arybtExParam[0]) {
                    /* Unresolved local var: BYTE btOldValue@[???] */
    pItem->m_arybtExParam[0] = '\n';
  }
  BVar2 = MakePlatinaItem(this,pItem,nRecordIdx,(uint)pItem->m_arybtExParam[0]);
  BVar3 = 0;
  if (BVar2 != 0) {
    (pItem->m_CommonAttrib).nRecordIndex = nRecordIdx;
    KItem::SetExtSuiteAttrib(pItem);
    _RecordGenTime(this,pItem);
    BVar3 = 1;
    if (bNewEq == 0) {
      g_RandomSeed(nSeed);
      BVar3 = 1;
    }
  }
  return BVar3;
}

// ============================================================================
// KItemGenerator::GetEquipmentProp
// Address : 0x08072890  |  Size: 233 bytes
// Symbol  : _ZN14KItemGenerator16GetEquipmentPropEiii
// ============================================================================
/* DWARF original prototype: KBASICPROP_EQUIPMENT * GetEquipmentProp(KItemGenerator * this, int
   nDetailType, int nParticularType, int nLevel) */

KBASICPROP_EQUIPMENT * __thiscall
KItemGenerator::GetEquipmentProp
          (KItemGenerator *this,int nDetailType,int nParticularType,int nLevel)

{
  KLibOfBPT *pKVar1;
  KBPT_Equipment *pKVar2;
  KBASICPROP_EQUIPMENT *pKVar3;
  
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KBASICPROP_EQUIPMENT * pEqu@[???] */
  switch(nDetailType) {
  case 0:
    pKVar2 = &(this->m_BPTLib).m_BPTMeleeWeapon;
    break;
  case 1:
    pKVar2 = &(this->m_BPTLib).m_BPTRangeWeapon;
    break;
  case 2:
    pKVar2 = &(this->m_BPTLib).m_BPTArmor;
    break;
  case 3:
    pKVar2 = &(this->m_BPTLib).m_BPTRing;
    break;
  case 4:
    pKVar2 = &(this->m_BPTLib).m_BPTAmulet;
    break;
  case 5:
    pKVar2 = &(this->m_BPTLib).m_BPTBoot;
    break;
  case 6:
    pKVar2 = &(this->m_BPTLib).m_BPTBelt;
    break;
  case 7:
    pKVar2 = &(this->m_BPTLib).m_BPTHelm;
    break;
  case 8:
    pKVar2 = &(this->m_BPTLib).m_BPTCuff;
    break;
  case 9:
    pKVar2 = &(this->m_BPTLib).m_BPTPendant;
    break;
  case 10:
    pKVar2 = &(this->m_BPTLib).m_BPTHorse;
    break;
  case 0xb:
    pKVar1 = &this->m_BPTLib;
    nDetailType = (this->m_BPTLib).m_BPTMask.super_KBasicPropertyTable.m_nNumOfEntries;
    this = (KItemGenerator *)nParticularType;
    nParticularType = (int)(pKVar1->m_BPTMask).super_KBasicPropertyTable.m_pBuf;
    goto LAB_080728e2;
  case 0xc:
    pKVar2 = &(this->m_BPTLib).m_BPTMantle;
    break;
  case 0xd:
    pKVar2 = &(this->m_BPTLib).m_BPTSignet;
    break;
  case 0xe:
    pKVar2 = &(this->m_BPTLib).m_BPTSHIPIN;
    break;
  default:
    return (KBASICPROP_EQUIPMENT *)0x0;
  }
  nDetailType = (pKVar2->super_KBasicPropertyTable).m_nNumOfEntries;
  this = (KItemGenerator *)(nParticularType * 10 + nLevel + -1);
  nParticularType = (int)(pKVar2->super_KBasicPropertyTable).m_pBuf;
LAB_080728e2:
  pKVar3 = _BPT_GetRecord<KBASICPROP_EQUIPMENT>((int)this,nDetailType,(void *)nParticularType);
  return pKVar3;
}

// ============================================================================
// KItemGenerator::GetEquipmentCommonAttrib
// Address : 0x08072980  |  Size: 135 bytes
// Symbol  : _ZN14KItemGenerator24GetEquipmentCommonAttribEiiiiP5KItem
// ============================================================================
/* DWARF original prototype: BOOL GetEquipmentCommonAttrib(KItemGenerator * this, int nDetailType,
   int nParticularType, int nLevel, int nSeries, KItem * pItem) */

BOOL __thiscall
KItemGenerator::GetEquipmentCommonAttrib
          (KItemGenerator *this,int nDetailType,int nParticularType,int nLevel,int nSeries,
          KItem *pItem)

{
  BOOL BVar1;
  KBASICPROP_EQUIPMENT *pData;
  
                    /* Unresolved local var: KBASICPROP_EQUIPMENT * pEqu@[???] */
  BVar1 = 0;
  if (pItem != (KItem *)0x0) {
    pData = GetEquipmentProp(this,nDetailType,nParticularType,nLevel);
    if (pData == (KBASICPROP_EQUIPMENT *)0x0) {
      KSG_LogFile::printf_t
                (&::::g_NewLogFile,
                 "KItemGenerator::GetEquipmentCommonAttrib Error:nDetailType(%d), PartType(%d), Level(%d)"
                 ,nDetailType,nParticularType,nLevel);
      BVar1 = 0;
    }
    else {
      KItem::SetAttrib_CBR(pItem,pData);
      (pItem->m_CommonAttrib).nSeries = nSeries;
      BVar1 = 1;
    }
  }
  return BVar1;
}

// ============================================================================
// KItemGenerator::Gen_MagicAttrib
// Address : 0x08072a10  |  Size: 982 bytes
// Symbol  : _ZN14KItemGenerator15Gen_MagicAttribEiPKiiiP12KMagicAttribi
// ============================================================================
/* DWARF original prototype: BOOL Gen_MagicAttrib(KItemGenerator * this, int nType, int *
   pnaryMALevel, int nSeriesReq, int nLucky, KMagicAttrib * pnaryMA, int nGameVersion) */

BOOL __thiscall
KItemGenerator::Gen_MagicAttrib
          (KItemGenerator *this,int nType,int *pnaryMALevel,int nSeriesReq,int nLucky,
          KMagicAttrib *pnaryMA,int nGameVersion)

{
  int iVar1;
  int iVar2;
  KBPT_ClassMAIT *this_00;
  UINT UVar3;
  uint uVar4;
  anon_struct_dwarf_1d4798 *paVar5;
  int iVar6;
  UINT UVar7;
  int iVar8;
  int *piVar9;
  uint uVar10;
  int iVar11;
  BOOL BVar12;
  uint in_stack_ffffff78;
  uint local_58;
  int local_50;
  int *local_48;
  int *local_44;
  int aiStack_38 [7];
  KBPT_ClassMAIT local_1c;
  
                    /* Unresolved local var: int nResult@[???]
                       Unresolved local var: KBPT_ClassMAIT SelectedMagicTable@[???]
                       Unresolved local var: anon_struct.dwarf_2054cd *[6] pMagicAttrTable@[???]
                       Unresolved local var: int i@[???] */
  KBPT_ClassMAIT::KBPT_ClassMAIT(&local_1c);
  if ((pnaryMALevel == (int *)0x0) || (pnaryMA == (KMagicAttrib *)0x0)) {
    BVar12 = 0;
  }
  else {
                    /* Unresolved local var: KBPT_ClassMAIT * pCMITItem@[???]
                       Unresolved local var: int nCMITItemCount@[???]
                       Unresolved local var: int j@[???]
                       Unresolved local var: int nDecide@[???]
                       Unresolved local var: int nSelectedCount@[???]
                       Unresolved local var: int nLuckyItemIndex@[???]
                       Unresolved local var: anon_struct.dwarf_2054cd * pMAItem@[???] */
    aiStack_38[1] = 0;
    aiStack_38[2] = 0;
    aiStack_38[3] = 0;
    aiStack_38[4] = 0;
    local_44 = pnaryMA->nValue + 2;
    aiStack_38[5] = 0;
    aiStack_38[6] = 0;
    local_48 = pnaryMALevel;
    local_58 = 0;
    do {
      if (*local_48 == 0) {
LAB_08072d8d:
        if ((int)local_58 < 6) {
          piVar9 = pnaryMA[local_58].nValue + 1;
          do {
            local_58 = local_58 + 1;
            ((KMagicAttrib *)(piVar9 + -2))->nAttribType = 0;
            piVar9[-1] = 0;
            *piVar9 = 0;
            piVar9[1] = 0;
            piVar9 = piVar9 + 4;
          } while (local_58 != 6);
        }
        break;
      }
                    /* try { // try from 08072aba to 08072ce2 has its CatchHandler @ 08072dd1 */
      KBPT_ClassMAIT::Clear(&local_1c);
      in_stack_ffffff78 = ~local_58 & 1;
      uVar4 = in_stack_ffffff78;
      this_00 = KLibOfBPT::GetCMIT(&this->m_BPTLib,in_stack_ffffff78,nType,nSeriesReq,*local_48);
      if (this_00 == (KBPT_ClassMAIT *)0x0) {
        g_DebugLog("[GenMagicAttrib] GetCMIT Error, nPrefixPostfix = %d, nType = %d, nSeries = %d, nLevel = %d"
                   ,in_stack_ffffff78,nType,nSeriesReq,*local_48);
        goto LAB_08072d8d;
      }
      iVar6 = this_00->m_nNumOfValidData;
      if (nGameVersion < 4) {
        if (nGameVersion < 2) {
          UVar3 = g_Random(100);
        }
        else {
          UVar3 = g_Random(1000000);
        }
        local_50 = (int)UVar3 / (nLucky / 5 + 1);
        in_stack_ffffff78 = uVar4;
      }
      else {
                    /* try { // try from 08072d39 to 08072d8c has its CatchHandler @ 08072dd1 */
        UVar3 = g_Random(1000000);
        local_50 = (int)(UVar3 * 100) / (nLucky * 10 + 100);
        in_stack_ffffff78 = uVar4;
      }
      if (0 < iVar6) {
        iVar11 = 0;
        do {
                    /* Unresolved local var: int nMAIndex@[???]
                       Unresolved local var: anon_struct.dwarf_2054cd * pMAItem@[???]
                       Unresolved local var: int k@[???] */
          uVar4 = KBPT_ClassMAIT::Get(this_00,iVar11);
          in_stack_ffffff78 =
               (this->m_BPTLib).m_BPTMagicAttrib.super_KBasicPropertyTable.m_nNumOfEntries;
          paVar5 = _BPT_GetRecord<KMAGICATTRIB_TABFILE>
                             (uVar4,in_stack_ffffff78,
                              (this->m_BPTLib).m_BPTMagicAttrib.super_KBasicPropertyTable.m_pBuf);
          if (((paVar5 != (anon_struct_dwarf_1d4798 *)0x0) && (paVar5->m_nUseFlag == 0)) &&
             (local_50 < paVar5->m_DropRate[nType])) {
            if (0 < (int)local_58) {
              uVar10 = 0;
              do {
                if ((aiStack_38[uVar10 + 1] != 0) &&
                   (*(int *)(aiStack_38[uVar10 + 1] + 0x15c) == (paVar5->m_MagicAttrib).nPropKind))
                goto LAB_08072bb1;
                uVar10 = uVar10 + 1;
              } while (uVar10 != local_58);
            }
            KBPT_ClassMAIT::Insert(&local_1c,uVar4);
            in_stack_ffffff78 = uVar4;
          }
LAB_08072bb1:
          iVar11 = iVar11 + 1;
        } while (iVar11 != iVar6);
      }
      if (local_1c.m_nNumOfValidData == 0) goto LAB_08072d8d;
      UVar3 = g_Random(local_1c.m_nNumOfValidData);
      iVar6 = KBPT_ClassMAIT::Get(&local_1c,UVar3);
      in_stack_ffffff78 =
           (this->m_BPTLib).m_BPTMagicAttrib.super_KBasicPropertyTable.m_nNumOfEntries;
      paVar5 = _BPT_GetRecord<KMAGICATTRIB_TABFILE>
                         (iVar6,in_stack_ffffff78,
                          (this->m_BPTLib).m_BPTMagicAttrib.super_KBasicPropertyTable.m_pBuf);
      if (paVar5 == (anon_struct_dwarf_1d4798 *)0x0) goto LAB_08072d8d;
      paVar5->m_nUseFlag = 1;
      aiStack_38[local_58 + 1] = (int)paVar5;
      ((KMagicAttrib *)(local_44 + -3))->nAttribType = (paVar5->m_MagicAttrib).nPropKind;
      iVar6 = (paVar5->m_MagicAttrib).aryRange[0].nMin;
      UVar7 = g_Random(((paVar5->m_MagicAttrib).aryRange[0].nMax + 1) - iVar6);
      local_44[-2] = UVar7 + iVar6;
      iVar6 = (paVar5->m_MagicAttrib).aryRange[1].nMin;
      UVar7 = g_Random(((paVar5->m_MagicAttrib).aryRange[1].nMax + 1) - iVar6);
      local_44[-1] = UVar7 + iVar6;
      iVar6 = (paVar5->m_MagicAttrib).aryRange[2].nMin;
      UVar7 = g_Random(((paVar5->m_MagicAttrib).aryRange[2].nMax + 1) - iVar6);
      iVar6 = UVar7 + iVar6;
      iVar11 = local_44[-1];
      *local_44 = iVar6;
      iVar1 = local_44[-2];
      iVar2 = ((KMagicAttrib *)(local_44 + -3))->nAttribType;
      iVar8 = KBPT_ClassMAIT::Get(&local_1c,UVar3);
      in_stack_ffffff78 = local_58;
      g_DebugLog("[GenMagicAttrib] pnaryMA[%d]: (%d:%s), nAttribType = %d, nValue[0] = %d, nValue[1] = %d, nValue[2] = %d,"
                 ,local_58,iVar8,paVar5->m_szName,iVar2,iVar1,iVar11,iVar6);
      local_58 = local_58 + 1;
      local_48 = local_48 + 1;
      local_44 = local_44 + 4;
    } while (local_58 != 6);
    iVar6 = 1;
    do {
      piVar9 = aiStack_38 + iVar6;
      if (*piVar9 == 0) break;
      iVar6 = iVar6 + 1;
      *(undefined4 *)(*piVar9 + 0x1a8) = 0;
    } while (iVar6 != 7);
    BVar12 = 1;
  }
  KBPT_ClassMAIT::~KBPT_ClassMAIT(&local_1c,in_stack_ffffff78);
  return BVar12;
}

// ============================================================================
// KItemGenerator::Gen_Equipment
// Address : 0x08072df0  |  Size: 806 bytes
// Symbol  : _ZN14KItemGenerator13Gen_EquipmentEiiiiPKiiP5KItemi
// ============================================================================
/* DWARF original prototype: BOOL Gen_Equipment(KItemGenerator * this, int nDetailType, int
   nParticularType, int nSeriesReq, int nLevel, int * pnaryMALevel, int nLucky, KItem * pResultItem,
   BOOL bNewEq) */

BOOL __thiscall
KItemGenerator::Gen_Equipment
          (KItemGenerator *this,int nDetailType,int nParticularType,int nSeriesReq,int nLevel,
          int *pnaryMALevel,int nLucky,KItem *pResultItem,BOOL bNewEq)

{
  int nGameVersion;
  UINT nSeed;
  char *pData;
  undefined1 *puVar1;
  BOOL BVar2;
  char *pcVar3;
  KItem *this_00;
  undefined1 local_res0;
  KItem *__in_chrg;
  KItem *pnaryMA;
  BOOL bEC;
  UINT uOldSeed;
  int nGenCount;
  KItem local_2e8;
  undefined4 local_70 [4];
  undefined1 local_60 [80];
  
                    /* Unresolved local var: KItem * pItem@[???]
                       Unresolved local var: KItem NewItem@[???] */
  nSeed = g_GetRandomSeed();
  bEC = 1;
  nGenCount = 0;
  do {
                    /* Unresolved local var: int nGameVersion@[???]
                       Unresolved local var: KBASICPROP_EQUIPMENT * pEqu@[???] */
    KItem::KItem(&local_2e8);
    if (bNewEq == 0) {
                    /* try { // try from 08072fbb to 08072fbf has its CatchHandler @ 080730fe */
      g_RandomSeed((pResultItem->m_GeneratorParam).uRandomSeed);
      this_00 = pResultItem;
    }
    else {
      memcpy(&local_2e8,pResultItem,0x278);
                    /* try { // try from 08072e56 to 08072f87 has its CatchHandler @ 080730fe */
      local_2e8.m_GeneratorParam.uRandomSeed = g_GetRandomSeed();
      local_2e8.m_GeneratorParam.nLuck = nLucky;
      local_2e8.m_GeneratorParam.nVersion = this->m_nVersion;
      this_00 = &local_2e8;
    }
    if (pnaryMALevel != (int *)0x0 && nDetailType != 0xb) {
      (this_00->m_GeneratorParam).nGeneratorLevel[0] = *pnaryMALevel;
      (this_00->m_GeneratorParam).nGeneratorLevel[1] = pnaryMALevel[1];
      (this_00->m_GeneratorParam).nGeneratorLevel[2] = pnaryMALevel[2];
      (this_00->m_GeneratorParam).nGeneratorLevel[3] = pnaryMALevel[3];
      (this_00->m_GeneratorParam).nGeneratorLevel[4] = pnaryMALevel[4];
      (this_00->m_GeneratorParam).nGeneratorLevel[5] = pnaryMALevel[5];
    }
    else if (bNewEq != 0) {
      (this_00->m_GeneratorParam).nGeneratorLevel[0] = 0;
      (this_00->m_GeneratorParam).nGeneratorLevel[1] = 0;
      (this_00->m_GeneratorParam).nGeneratorLevel[2] = 0;
      (this_00->m_GeneratorParam).nGeneratorLevel[3] = 0;
      (this_00->m_GeneratorParam).nGeneratorLevel[4] = 0;
      (this_00->m_GeneratorParam).nGeneratorLevel[5] = 0;
    }
    nGameVersion = (this_00->m_GeneratorParam).nVersion;
    pData = (char *)GetEquipmentProp(this,nDetailType,nParticularType,nLevel);
    if ((KItem *)pData == (KItem *)0x0) {
      pcVar3 = "New";
      if (bNewEq == 0) {
        pcVar3 = "Exist";
      }
      pData = "KItemGenerator::Gen_Equipment(%s) Error:nDetailType(%d), PartType(%d), Level(%d)";
                    /* try { // try from 0807309f to 080730fb has its CatchHandler @ 080730fe */
      KSG_LogFile::printf_t
                (&::::g_NewLogFile,
                 "KItemGenerator::Gen_Equipment(%s) Error:nDetailType(%d), PartType(%d), Level(%d)",
                 pcVar3,nDetailType,nParticularType,nLevel);
      bEC = 0;
LAB_080730ae:
      if (bNewEq == 0) {
        g_RandomSeed(nSeed);
        this_00 = (KItem *)pData;
      }
      else {
        _RecordGenTime(this,this_00);
        memcpy(pResultItem,this_00,0x278);
      }
      goto LAB_08073047;
    }
    KItem::SetAttrib_CBR(this_00,(KBASICPROP_EQUIPMENT *)pData);
    (this_00->m_CommonAttrib).nSeries = nSeriesReq;
    if (pnaryMALevel == (int *)0x0 || nDetailType == 0xb) goto LAB_080730ae;
    puVar1 = local_60;
    pnaryMA = (KItem *)local_70;
    do {
                    /* Unresolved local var: KMagicAttrib[6] sMA@[???] */
      *(undefined4 *)(puVar1 + -0x10) = 0;
      *(undefined4 *)(puVar1 + -4) = 0;
      *(undefined4 *)(puVar1 + -8) = 0;
      *(undefined4 *)(puVar1 + -0xc) = 0;
      puVar1 = puVar1 + 0x10;
    } while (puVar1 != &local_res0);
    pData = (char *)nDetailType;
    bEC = Gen_MagicAttrib(this,nDetailType,pnaryMALevel,nSeriesReq,nLucky,(KMagicAttrib *)pnaryMA,
                          nGameVersion);
    if (bEC == 0) goto LAB_080730ae;
    if (bNewEq == 0) {
LAB_080730f0:
      KItem::SetAttrib_MA(this_00,(KMagicAttrib *)pnaryMA);
      pData = (char *)pnaryMA;
      goto LAB_080730ae;
    }
    __in_chrg = pnaryMA;
    BVar2 = CheckNewItemMagicAttrib(this,(KMagicAttrib *)pnaryMA,nGameVersion);
    if (BVar2 != 0) goto LAB_080730f0;
    g_Random(100);
    nGenCount = nGenCount + 1;
    if (nGenCount == 0x15) {
      bEC = 0;
      this_00 = __in_chrg;
LAB_08073047:
      KItem::~KItem(&local_2e8,(int)this_00);
      return bEC;
    }
    KItem::~KItem(&local_2e8,(int)__in_chrg);
  } while( true );
}

// ============================================================================
// KItemGenerator::Gen_EnchasableEquipment
// Address : 0x08073120  |  Size: 465 bytes
// Symbol  : _ZN14KItemGenerator23Gen_EnchasableEquipmentEiiiiPKiiP5KItemi
// ============================================================================
/* DWARF original prototype: BOOL Gen_EnchasableEquipment(KItemGenerator * this, int nDetailType,
   int nParticularType, int nSeriesReq, int nLevel, int * pnaryMALevel, int nLucky, KItem * pItem,
   BOOL bNewEq) */

BOOL __thiscall
KItemGenerator::Gen_EnchasableEquipment
          (KItemGenerator *this,int nDetailType,int nParticularType,int nSeriesReq,int nLevel,
          int *pnaryMALevel,int nLucky,KItem *pItem,BOOL bNewEq)

{
  BOOL BVar1;
  anon_struct_dwarf_20555e *paVar2;
  UINT nSeed;
  BOOL BVar3;
  int iVar4;
  anon_struct_dwarf_1d4540 local_b8 [6];
  
  BVar1 = Gen_Equipment(this,nDetailType,nParticularType,nSeriesReq,nLevel,(int *)0x0,nLucky,pItem,
                        bNewEq);
  BVar3 = 0;
  if (BVar1 != 0) {
    if ((pnaryMALevel == (int *)0x0) || (nDetailType == 0xb)) {
      (pItem->m_GeneratorParam).nGeneratorLevel[0] = 0;
      (pItem->m_GeneratorParam).nGeneratorLevel[1] = 0;
      (pItem->m_GeneratorParam).nGeneratorLevel[2] = 0;
      (pItem->m_GeneratorParam).nGeneratorLevel[3] = 0;
      (pItem->m_GeneratorParam).nGeneratorLevel[4] = 0;
      (pItem->m_GeneratorParam).nGeneratorLevel[5] = 0;
    }
    else {
                    /* Unresolved local var: anon_struct.dwarf_20555e * pMagicLevel@[???]
                       Unresolved local var: anon_struct.dwarf_205275[6] arMACorePara@[???]
                       Unresolved local var: UINT uOldSeed@[???] */
      (pItem->m_GeneratorParam).nGeneratorLevel[0] = *pnaryMALevel;
      (pItem->m_GeneratorParam).nGeneratorLevel[1] = pnaryMALevel[1];
      (pItem->m_GeneratorParam).nGeneratorLevel[2] = pnaryMALevel[2];
      (pItem->m_GeneratorParam).nGeneratorLevel[3] = pnaryMALevel[3];
      (pItem->m_GeneratorParam).nGeneratorLevel[4] = pnaryMALevel[4];
      iVar4 = 0;
      (pItem->m_GeneratorParam).nGeneratorLevel[5] = pnaryMALevel[5];
      memset(local_b8,0,0xa8);
      do {
                    /* Unresolved local var: int i@[???] */
        if ((short)*pnaryMALevel < 1) break;
        paVar2 = _BPT_GetRecord<KMAGICATTRIB_LEVEL_INFO>
                           (*pnaryMALevel + -1,
                            (this->m_BPTLib).m_BPTMagicAttribLevel.super_KBPT_MagicAttrib_TF.
                            super_KBasicPropertyTable.m_nNumOfEntries,
                            (this->m_BPTLib).m_BPTMagicAttribLevel.super_KBPT_MagicAttrib_TF.
                            super_KBasicPropertyTable.m_pBuf);
        if (paVar2 != (anon_struct_dwarf_20555e *)0x0) {
          *(int *)((int)local_b8[0].aryRange + iVar4 + -4) = (paVar2->m_MagicAttrib).nPropKind;
          *(int *)((int)&local_b8[0].aryRange[0].nMin + iVar4) =
               (paVar2->m_MagicAttrib).aryRange[0].nMin;
          *(int *)((int)&local_b8[0].aryRange[0].nMax + iVar4) =
               (paVar2->m_MagicAttrib).aryRange[0].nMax;
          *(int *)((int)&local_b8[0].aryRange[1].nMin + iVar4) =
               (paVar2->m_MagicAttrib).aryRange[1].nMin;
          *(int *)((int)&local_b8[0].aryRange[1].nMax + iVar4) =
               (paVar2->m_MagicAttrib).aryRange[1].nMax;
          *(int *)((int)&local_b8[0].aryRange[2].nMin + iVar4) =
               (paVar2->m_MagicAttrib).aryRange[2].nMin;
          *(int *)((int)&local_b8[0].aryRange[2].nMax + iVar4) =
               (paVar2->m_MagicAttrib).aryRange[2].nMax;
        }
        iVar4 = iVar4 + 0x1c;
        pnaryMALevel = pnaryMALevel + 1;
      } while (iVar4 != 0xa8);
      nSeed = g_GetRandomSeed();
      g_RandomSeed((pItem->m_GeneratorParam).uRandomSeed);
      KItem::SetAttrib_MA(pItem,local_b8,(KMAGICATTR_SCALE *)0x0);
      g_RandomSeed(nSeed);
    }
    (pItem->m_CommonAttrib).nItemQuality = 2;
    BVar3 = 1;
  }
  return BVar3;
}

// ============================================================================
// KItemGenerator::Gen_BrokenEquipForOrg
// Address : 0x08073300  |  Size: 289 bytes
// Symbol  : _ZN14KItemGenerator21Gen_BrokenEquipForOrgEiiiiiPKiiP5KItemi
// ============================================================================
/* DWARF original prototype: BOOL Gen_BrokenEquipForOrg(KItemGenerator * this, int nItemQuality, int
   nDetailType, int nParticularType, int nSeriesReq, int nLevel, int * pnaryMALevel, int nLucky,
   KItem * pItem, BOOL bNewEq) */

BOOL __thiscall
KItemGenerator::Gen_BrokenEquipForOrg
          (KItemGenerator *this,int nItemQuality,int nDetailType,int nParticularType,int nSeriesReq,
          int nLevel,int *pnaryMALevel,int nLucky,KItem *pItem,BOOL bNewEq)

{
  BOOL BVar1;
  
                    /* Unresolved local var: BOOL bOK@[???] */
  if (nItemQuality == 1) {
    BVar1 = Gen_GoldEquipment(this,nDetailType,pItem,bNewEq,(KMAGICATTR_SCALE *)0x0);
    return BVar1;
  }
  if (nItemQuality < 2) {
    if (nItemQuality == 0) {
      BVar1 = Gen_Equipment(this,nDetailType,nParticularType,nSeriesReq,nLevel,pnaryMALevel,nLucky,
                            pItem,bNewEq);
      return BVar1;
    }
  }
  else {
    if (nItemQuality == 2) {
      BVar1 = Gen_EnchasableEquipment
                        (this,nDetailType,nParticularType,nSeriesReq,nLevel,pnaryMALevel,nLucky,
                         pItem,bNewEq);
      return BVar1;
    }
    if (nItemQuality == 4) {
      BVar1 = Gen_PlatinaEquipment(this,nDetailType,pItem,bNewEq);
      return BVar1;
    }
  }
  return 0;
}

// ============================================================================
// KItemGenerator::Gen_BrokenEquip
// Address : 0x08073430  |  Size: 116 bytes
// Symbol  : _ZN14KItemGenerator15Gen_BrokenEquipEiiiiiPKiiP5KItemi
// ============================================================================
/* DWARF original prototype: BOOL Gen_BrokenEquip(KItemGenerator * this, int nItemQuality, int
   nDetailType, int nParticularType, int nSeriesReq, int nLevel, int * pnaryMALevel, int nLucky,
   KItem * pItem, BOOL bNewEq) */

BOOL __thiscall
KItemGenerator::Gen_BrokenEquip
          (KItemGenerator *this,int nItemQuality,int nDetailType,int nParticularType,int nSeriesReq,
          int nLevel,int *pnaryMALevel,int nLucky,KItem *pItem,BOOL bNewEq)

{
  BOOL BVar1;
  
                    /* Unresolved local var: BOOL bOK@[???] */
  BVar1 = Gen_BrokenEquipForOrg
                    (this,nItemQuality,nDetailType,nParticularType,nSeriesReq,nLevel,pnaryMALevel,
                     nLucky,pItem,bNewEq);
  if (BVar1 == 0) {
    return 0;
  }
  BVar1 = KItem::ModifyBrokenFlag(pItem,1);
  return BVar1;
}

// ============================================================================
// KItemGenerator::Gen_Item
// Address : 0x080734b0  |  Size: 507 bytes
// Symbol  : _ZN14KItemGenerator8Gen_ItemEP5KItemiiiiiiPKiii
// ============================================================================
/* DWARF original prototype: BOOL Gen_Item(KItemGenerator * this, KItem * pItem, int nItemGenre, int
   nItemQuality, int nDetailType, int nParticularType, int nSeries, int nLevel, int * pnaryMALevel,
   int nLuck, BOOL bNewEq) */

BOOL __thiscall
KItemGenerator::Gen_Item
          (KItemGenerator *this,KItem *pItem,int nItemGenre,int nItemQuality,int nDetailType,
          int nParticularType,int nSeries,int nLevel,int *pnaryMALevel,int nLuck,BOOL bNewEq)

{
  BOOL BVar1;
  
                    /* Unresolved local var: BOOL bOk@[???] */
  if (pItem == (KItem *)0x0) {
switchD_080734f0_caseD_2:
    BVar1 = 0;
  }
  else {
    switch(nItemGenre) {
    case 0:
      if (nItemQuality == 1) {
        BVar1 = Gen_GoldEquipment(this,nDetailType,pItem,bNewEq,(KMAGICATTR_SCALE *)0x0);
      }
      else if (nItemQuality == 4) {
        BVar1 = Gen_PlatinaEquipment(this,nDetailType,pItem,bNewEq);
      }
      else if (nItemQuality == 2) {
        BVar1 = Gen_EnchasableEquipment
                          (this,nDetailType,nParticularType,nSeries,nLevel,pnaryMALevel,nLuck,pItem,
                           bNewEq);
      }
      else {
        if (nItemQuality != 0) goto switchD_080734f0_caseD_2;
        BVar1 = Gen_Equipment(this,nDetailType,nParticularType,nSeries,nLevel,pnaryMALevel,nLuck,
                              pItem,bNewEq);
      }
      break;
    case 1:
      BVar1 = Gen_Medicine(this,nDetailType,nLevel,this->m_nVersion,pItem);
      break;
    default:
      goto switchD_080734f0_caseD_2;
    case 4:
      BVar1 = Gen_Quest(this,nDetailType,pItem);
      break;
    case 5:
      BVar1 = Gen_TownPortal(this,pItem);
      break;
    case 6:
      BVar1 = Gen_MagicOrScript(this,nDetailType,nParticularType,nSeries,nLevel,pItem,pnaryMALevel);
      break;
    case 7:
      BVar1 = Gen_BrokenEquip(this,nItemQuality,nDetailType,nParticularType,nSeries,nLevel,
                              pnaryMALevel,nLuck,pItem,bNewEq);
    }
    if ((BVar1 != 0) && (nItemQuality == 3)) {
      (pItem->m_CommonAttrib).nItemQuality = 3;
    }
  }
  return BVar1;
}

// ============================================================================
// KItemGenerator::Gen_ExistEquipment
// Address : 0x080736b0  |  Size: 76 bytes
// Symbol  : _ZN14KItemGenerator18Gen_ExistEquipmentEiiiiPKiiP5KItem
// ============================================================================
/* DWARF original prototype: BOOL Gen_ExistEquipment(KItemGenerator * this, int nDetailType, int
   nParticularType, int nSeriesReq, int nLevel, int * pnaryMALevel, int nLucky, KItem * pItem) */

BOOL __thiscall
KItemGenerator::Gen_ExistEquipment
          (KItemGenerator *this,int nDetailType,int nParticularType,int nSeriesReq,int nLevel,
          int *pnaryMALevel,int nLucky,KItem *pItem)

{
  BOOL BVar1;
  
  BVar1 = Gen_Equipment(this,nDetailType,nParticularType,nSeriesReq,nLevel,pnaryMALevel,nLucky,pItem
                        ,0);
  return BVar1;
}

// ============================================================================
// KItemGenerator::RandomCast
// Address : 0x08073700  |  Size: 93 bytes
// Symbol  : _ZN14KItemGenerator10RandomCastEPKhiRi
// ============================================================================
/* DWARF original prototype: BOOL RandomCast(KItemGenerator * this, BYTE * pRateList, int nMaxCount,
   int * nIndex) */

BOOL __thiscall
KItemGenerator::RandomCast(KItemGenerator *this,BYTE *pRateList,int nMaxCount,int *nIndex)

{
  UINT UVar1;
  int iVar2;
  uint uVar3;
  
                    /* Unresolved local var: int nRandom@[???]
                       Unresolved local var: int nPercent@[DW_OP_reg2(EDX)] */
  UVar1 = g_Random(100);
                    /* Unresolved local var: int i@[DW_OP_reg1(ECX)] */
  if (nMaxCount < 1) {
    return 0;
  }
  uVar3 = (uint)*pRateList;
  iVar2 = 0;
  if ((int)uVar3 < (int)(UVar1 + 1)) {
    iVar2 = 0;
    do {
      iVar2 = iVar2 + 1;
      if (iVar2 == nMaxCount) {
        return 0;
      }
      uVar3 = uVar3 + pRateList[iVar2];
    } while ((int)uVar3 < (int)(UVar1 + 1));
  }
  *nIndex = iVar2;
  return 1;
}

// ============================================================================
// KItemGenerator::UpgradePlatinaEquip
// Address : 0x08073760  |  Size: 375 bytes
// Symbol  : _ZN14KItemGenerator19UpgradePlatinaEquipEP5KItem
// ============================================================================
/* DWARF original prototype: BOOL UpgradePlatinaEquip(KItemGenerator * this, KItem * pItem) */

BOOL __thiscall KItemGenerator::UpgradePlatinaEquip(KItemGenerator *this,KItem *pItem)

{
  int iVar1;
  int nRecordIdx;
  BOOL BVar2;
  UINT UVar3;
  KPLATINA_MAGICRATE_VAL *pKVar4;
  DWORD DVar5;
  uint nOldLevel;
  int local_24;
  int local_14;
  
                    /* Unresolved local var: PLATINA_ITEM_LEVEL nCurLevel@[???]
                       Unresolved local var: PLATINA_ITEM_LEVEL nNewLevel@[???]
                       Unresolved local var: int nRecordIndex@[???]
                       Unresolved local var: int nCurDurability@[???]
                       Unresolved local var: int nMaxDurability@[???]
                       Unresolved local var: UINT nOldSeed@[???] */
  nOldLevel = (uint)pItem->m_arybtExParam[0];
  if (((pItem->m_CommonAttrib).nItemQuality == 4) && (nOldLevel < 10)) {
    iVar1 = pItem->m_nMaxDurability;
    nRecordIdx = (pItem->m_CommonAttrib).nRecordIndex;
    UVar3 = g_GetRandomSeed();
    g_RandomSeed((pItem->m_GeneratorParam).uRandomSeed);
    BVar2 = MakePlatinaItem(this,pItem,nRecordIdx,nOldLevel + 1);
    if (BVar2 == 0) {
      g_RandomSeed(UVar3);
      BVar2 = 0;
    }
    else {
      (pItem->m_CommonAttrib).nRecordIndex = nRecordIdx;
      KPlatinaDurability::ChangeDurability(&KPlatinaDurability::ms_inst,pItem,nOldLevel,iVar1);
                    /* Unresolved local var: BYTE btOldValue@[???] */
      pItem->m_arybtExParam[0] = (BYTE)(nOldLevel + 1);
      g_RandomSeed(UVar3);
      local_24 = 0;
      do {
                    /* Unresolved local var: int i@[???]
                       Unresolved local var: KPLATINA_MAGICRATE_VAL * pMagic@[???]
                       Unresolved local var: int nIndex@[???]
                       Unresolved local var: int nRandom@[???] */
        iVar1 = local_24 + 1;
        pKVar4 = KSkillManager::FindPlatinaMagicRate(&::::g_SkillManager,nRecordIdx,nOldLevel,iVar1)
        ;
        local_14 = 0;
        if (pKVar4 != (KPLATINA_MAGICRATE_VAL *)0x0) {
          UVar3 = g_Random(100);
          if ((int)(UVar3 + 1) <= (int)(uint)pKVar4->byActiveRate) {
            BVar2 = RandomCast(this,pKVar4->byRate,3,&local_14);
            if (BVar2 != 0) {
              pItem->m_wPlatinaMagicIdx[local_24] = pKVar4->wMagicIdx[local_14];
            }
          }
        }
        local_24 = iVar1;
      } while (iVar1 != 2);
      DVar5 = gCalcItemExchangeValue(pItem);
      pItem->m_dwExchangeValue = DVar5;
      DVar5 = gCalcItemFortuneValue(pItem);
      pItem->m_dwFortuneValue = DVar5;
      BVar2 = 1;
    }
  }
  else {
    BVar2 = 0;
  }
  return BVar2;
}

// ============================================================================
// KItemGenerator::InitCheckAttrib
// Address : 0x080738e0  |  Size: 1077 bytes
// Symbol  : _ZN14KItemGenerator15InitCheckAttribEi
// ============================================================================
/* DWARF original prototype: BOOL InitCheckAttrib(KItemGenerator * this, int nVersion) */

BOOL __thiscall KItemGenerator::InitCheckAttrib(KItemGenerator *this,int nVersion)

{
  _Rb_tree_node_base *param5;
  bool bVar1;
  _Rb_tree_node_base *p_Var2;
  BOOL BVar3;
  _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> _Var4;
  char *FileName;
  int param3;
  map<int,KItemGenerator::TCheckNewItemAttrib,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
  *this_00;
  int local_26c;
  _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> local_264;
  _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> local_260;
  _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> local_25c;
  _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> local_258;
  _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> local_254;
  char local_250 [300];
  char local_124 [80];
  map<int,KItemGenerator::TCheckNewItemAttrib,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
  local_d4 [3];
  KTabFile local_84;
  pair<const_int,KItemGenerator::TCheckNewItemAttrib> local_64;
  pair<const_int,KItemGenerator::TCheckNewItemAttrib> local_48;
  _Rb_tree_color local_2c [7];
  
                    /* Unresolved local var: BOOL bEC@[???]
                       Unresolved local var: char[80] szFileName@[???]
                       Unresolved local var: char[80] szTABFilePath@[???]
                       Unresolved local var: KTabFile TabFile@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int nMagicType@[???]
                       Unresolved local var: int[6] nValue@[???] */
  this_00 = &this->m_mapCheckNewItem;
  std::
  _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
  ::_M_erase(&this_00->_M_t,
             (_Rb_tree_node<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_> *)
             (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_parent);
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_node_count = 0;
  p_Var2 = &(this->m_mapCheckNewItem)._M_t._M_impl._M_header;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_left = p_Var2;
  (this->m_mapCheckNewItem)._M_t._M_impl._M_header._M_right = p_Var2;
  sprintf(local_124,"\\settings\\item\\%03d",nVersion);
  g_UnitePathAndName(local_124,"\\magicattrib_limit.txt",(LPSTR)local_d4);
  KTabFile::KTabFile(&local_84);
  FileName = (char *)local_d4;
                    /* try { // try from 0807396f to 08073ccb has its CatchHandler @ 08073d03 */
  BVar3 = KTabFile::Load(&local_84,FileName);
  if (BVar3 == 0) {
    BVar3 = 0;
  }
  else {
    local_2c[6] = 0;
    if (0 < local_84.m_Height + -1) {
      local_26c = 0;
      p_Var2 = &(this->m_mapCheckNewItem)._M_t._M_impl._M_header;
      do {
                    /* Unresolved local var: char[300] szMsg@[???]
                       Unresolved local var: char *[297] MAGIC_ATTRIB_STRING@[???]
                       Unresolved local var: BOOL bShow@[???] */
        FileName = (char *)(local_26c + 2);
        KTabFile::GetInteger(&local_84,(int)FileName,1,0,(int *)(local_2c + 6));
        KTabFile::GetInteger(&local_84,(int)FileName,2,-1,(int *)local_2c);
        KTabFile::GetInteger(&local_84,(int)FileName,3,-1,(int *)(local_2c + 1));
        KTabFile::GetInteger(&local_84,(int)FileName,4,-1,(int *)(local_2c + 2));
        KTabFile::GetInteger(&local_84,(int)FileName,5,-1,(int *)(local_2c + 3));
        KTabFile::GetInteger(&local_84,(int)FileName,6,-1,(int *)(local_2c + 4));
        KTabFile::GetInteger(&local_84,(int)FileName,7,-1,(int *)(local_2c + 5));
        if (local_2c[6] - 1 < 0x127) {
          std::
          _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
          ::find(&local_254,&this_00->_M_t,(int *)(local_2c + 6));
          if (local_254._M_node != p_Var2) {
            puts("mapCheckNewItemAttrib Have Same Check Data in magicattrib_limit.txt!!!");
          }
          param3 = 0;
          sprintf(local_250,"NewItem MagicType Limit: %s",::::MAGIC_ATTRIB_STRING[local_2c[6]]);
          bVar1 = false;
          do {
                    /* Unresolved local var: int j@[???]
                       Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>
                       __i@[???] */
            std::
            _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
            ::lower_bound(&local_258,&this_00->_M_t,(int *)(local_2c + 6));
            if ((local_258._M_node == p_Var2) ||
               (_Var4._M_node = local_258._M_node,
               (int)local_2c[6] < (int)local_258._M_node[1]._M_color)) {
              local_64.second.nMinValue[2] = 0;
              local_64.second.nMinValue[1] = 0;
              local_64.second.nMinValue[0] = 0;
              local_64.second.nMaxValue[2] = 0;
              local_64.second.nMaxValue[1] = 0;
              local_64.second.nMaxValue[0] = 0;
              local_64.first = local_2c[6];
              std::
              _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
              ::insert_unique(&local_25c,&this_00->_M_t,local_258,&local_64);
              _Var4._M_node = local_25c._M_node;
            }
            (&_Var4._M_node[2]._M_color)[param3] = local_2c[param3 * 2];
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>
                       __i@[???] */
            FileName = (char *)this_00;
            std::
            _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
            ::lower_bound(&local_260,&this_00->_M_t,(int *)(local_2c + 6));
            if ((local_260._M_node == p_Var2) ||
               (_Var4._M_node = local_260._M_node,
               (int)local_2c[6] < (int)local_260._M_node[1]._M_color)) {
              local_48.second.nMinValue[2] = 0;
              local_48.second.nMinValue[1] = 0;
              local_48.second.nMinValue[0] = 0;
              local_48.second.nMaxValue[2] = 0;
              local_48.second.nMaxValue[1] = 0;
              local_48.second.nMaxValue[0] = 0;
              FileName = (char *)this_00;
              local_48.first = local_2c[6];
              std::
              _Rb_tree<int,std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>,std::_Select1st<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>,std::less<int>,std::allocator<std::pair<const_int,_KItemGenerator::TCheckNewItemAttrib>_>_>
              ::insert_unique(&local_264,&this_00->_M_t,local_260,&local_48);
              _Var4._M_node = local_264._M_node;
            }
            param5 = (_Rb_tree_node_base *)local_2c[param3 * 2 + 1];
            (&_Var4._M_node[1]._M_parent)[param3] = param5;
            if ((local_2c[param3 * 2] != ~_S_red) || (param5 != (_Rb_tree_node_base *)0xffffffff)) {
              FileName = "%s v%d :[%d,%d]";
              sprintf(local_250,"%s v%d :[%d,%d]",local_250,param3,local_2c[param3 * 2],(int)param5)
              ;
              bVar1 = true;
            }
            param3 = param3 + 1;
          } while (param3 != 3);
          if (bVar1) {
            puts(local_250);
          }
        }
        local_26c = local_26c + 1;
      } while (local_26c < local_84.m_Height + -1);
    }
    BVar3 = 1;
  }
  KTabFile::~KTabFile(&local_84,(int)FileName);
  return BVar3;
}

// ============================================================================
// KItemGenerator::Init
// Address : 0x08073d20  |  Size: 331 bytes
// Symbol  : _ZN14KItemGenerator4InitEi
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: BOOL Init(KItemGenerator * this, int nVersion) */

BOOL __thiscall KItemGenerator::Init(KItemGenerator *this,int nVersion)

{
  int iVar1;
  BOOL BVar2;
  int iVar3;
  
  this->m_nVersion = nVersion;
  BVar2 = KLibOfBPT::Init(&this->m_BPTLib,nVersion);
  iVar3 = 0;
  if (BVar2 == 0) {
    return 0;
  }
  iVar1 = (this->m_BPTLib).m_BPTMeleeWeapon.super_KBasicPropertyTable.m_nNumOfEntries;
switchD_08073d5a_caseD_0:
                    /* Unresolved local var: int i@[???] */
  this->m_EquipNumOfEntries[0] = iVar1;
LAB_08073d52:
  iVar3 = iVar3 + 1;
  do {
    switch(iVar3) {
    case 0:
      goto switchD_08073d5a_caseD_0;
    case 1:
      goto switchD_08073d5a_caseD_1;
    case 2:
      this->m_EquipNumOfEntries[2] =
           (this->m_BPTLib).m_BPTArmor.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 3:
      this->m_EquipNumOfEntries[3] =
           (this->m_BPTLib).m_BPTRing.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 4:
      this->m_EquipNumOfEntries[4] =
           (this->m_BPTLib).m_BPTAmulet.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 5:
      this->m_EquipNumOfEntries[5] =
           (this->m_BPTLib).m_BPTBoot.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 6:
      this->m_EquipNumOfEntries[6] =
           (this->m_BPTLib).m_BPTBelt.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 7:
      this->m_EquipNumOfEntries[7] =
           (this->m_BPTLib).m_BPTHelm.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 8:
      this->m_EquipNumOfEntries[8] =
           (this->m_BPTLib).m_BPTCuff.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 9:
      this->m_EquipNumOfEntries[9] =
           (this->m_BPTLib).m_BPTPendant.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 10:
      this->m_EquipNumOfEntries[10] =
           (this->m_BPTLib).m_BPTHorse.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 0xb:
      this->m_EquipNumOfEntries[0xb] =
           (this->m_BPTLib).m_BPTMask.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 0xc:
      this->m_EquipNumOfEntries[0xc] =
           (this->m_BPTLib).m_BPTMantle.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 0xd:
      this->m_EquipNumOfEntries[0xd] =
           (this->m_BPTLib).m_BPTSignet.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d52;
    case 0xe:
      this->m_EquipNumOfEntries[0xe] =
           (this->m_BPTLib).m_BPTSHIPIN.super_KBasicPropertyTable.m_nNumOfEntries;
      goto LAB_08073d69;
    default:
      iVar3 = iVar3 + 1;
      if (0xe < iVar3) {
LAB_08073d69:
        this->m_MedNumOfEntries =
             (this->m_BPTLib).m_BPTMedicine.super_KBasicPropertyTable.m_nNumOfEntries;
        InitCheckAttrib(this,nVersion);
        return 1;
      }
    }
  } while( true );
switchD_08073d5a_caseD_1:
  this->m_EquipNumOfEntries[1] =
       (this->m_BPTLib).m_BPTRangeWeapon.super_KBasicPropertyTable.m_nNumOfEntries;
  goto LAB_08073d52;
}

// ============================================================================
// KItemGenerator::GetGoldEquipSuiteID
// Address : 0x08073e70  |  Size: 1090 bytes
// Symbol  : _ZN14KItemGenerator19GetGoldEquipSuiteIDEPK16KEquipPropTblIdxiP9TRingInfo
// ============================================================================
/* WARNING: Type propagation algorithm not settling */
/* DWARF original prototype: int GetGoldEquipSuiteID(KItemGenerator * this, KEquipPropTblIdx *
   pRecordIndexs, int nIdxCount, TRingInfo * Rings) */

int __thiscall
KItemGenerator::GetGoldEquipSuiteID
          (KItemGenerator *this,KEquipPropTblIdx *pRecordIndexs,int nIdxCount,TRingInfo *Rings)

{
  _Rb_tree_node_base *p_Var1;
  KEquipPropTblIdx **ppKVar2;
  int *__k;
  vector<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_> *pvVar3;
  __normal_iterator<KEquipPropTblIdx*,std::vector<KEquipPropTblIdx,_std::allocator<KEquipPropTblIdx>_>_>
  _Var4;
  KBASICPROP_EQUIP_PLATINA *pKVar5;
  KSUITE_EQUIPMENT *pKVar6;
  int iVar7;
  int iVar8;
  _Rb_tree_node_base **local_6c;
  int local_64;
  int local_60;
  _Rb_tree_color local_50;
  _Rb_tree_node_base *local_44;
  int local_40;
  int local_3c;
  _Rb_tree_node_base *local_38;
  _Rb_tree_const_iterator<std::pair<const_int,_int>_> local_34 [2];
  _Rb_tree<int,std::pair<const_int,_KSUITE_EQUIPMENT>,std::_Select1st<std::pair<const_int,_KSUITE_EQUIPMENT>_>,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
  local_2c;
  _Rb_tree_color local_14;
  
                    /* Unresolved local var: MAP_SUITE_GOLDEQUIP mpIncomingSuite@[???]
                       Unresolved local var: int nIncomingSuiteCount@[???]
                       Unresolved local var: int i@[???]
                       Unresolved local var: int nSuiteID@[???] */
  if ((pRecordIndexs == (KEquipPropTblIdx *)0x0) || (nIdxCount < 1)) {
    return -1;
  }
  p_Var1 = &local_2c._M_impl._M_header;
  iVar8 = 0;
  local_2c._M_impl._M_node_count = 0;
  local_2c._M_impl._M_header._M_color = _S_red;
  local_2c._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  local_64 = 0;
  local_2c._M_impl._M_header._M_left = p_Var1;
  local_2c._M_impl._M_header._M_right = p_Var1;
LAB_08073edc:
  do {
    if (-1 < pRecordIndexs->nRecordIdx) {
      local_14 = _S_red;
      if (pRecordIndexs->nQuality == 1) {
                    /* Unresolved local var: KBASICPROP_EQUIPMENT_GOLD * pEquip@[???] */
        pKVar5 = (KBASICPROP_EQUIP_PLATINA *)
                 _BPT_GetRecord<KBASICPROP_EQUIPMENT_GOLD>
                           (pRecordIndexs->nRecordIdx,
                            (this->m_BPTLib).m_BPTGoldEq.super_KBasicPropertyTable.m_nNumOfEntries,
                            (this->m_BPTLib).m_BPTGoldEq.super_KBasicPropertyTable.m_pBuf);
      }
      else {
                    /* Unresolved local var: KEquipPropTblIdx * pIdx@[???]
                       Unresolved local var: int nSuiteID@[???] */
        if (pRecordIndexs->nQuality != 4) goto LAB_08073ec9;
        pKVar5 = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                           (pRecordIndexs->nRecordIdx,
                            (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.
                            m_nNumOfEntries,
                            (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.m_pBuf);
      }
      if (pKVar5 != (KBASICPROP_EQUIP_PLATINA *)0x0) {
                    /* Unresolved local var: KBASICPROP_EQUIP_PLATINA * pEquip@[???] */
        local_14 = (pKVar5->super_KBASICPROP_EQUIP_EXT_SUITE).super_KBASICPROP_EQUIP_SUITE.
                   m_nSuiteID;
      }
      if (0 < (int)local_14) {
                    /* try { // try from 08073f33 to 0807417e has its CatchHandler @ 0807429c */
        pKVar6 = std::
                 map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
                 ::operator[]((map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
                               *)&local_2c,(int *)&local_14);
        pvVar3 = (vector<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_> *)
                 ((int)&pKVar6->m_aryvItem[0].
                        super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>.
                        _M_impl._M_start + local_64);
        _Var4._M_current =
             (pvVar3->super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>).
             _M_impl._M_finish;
        if (_Var4._M_current ==
            (pvVar3->super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>)._M_impl
            ._M_end_of_storage) {
                    /* try { // try from 08074273 to 0807428c has its CatchHandler @ 0807429c */
          std::vector<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>::_M_insert_aux
                    (pvVar3,_Var4,pRecordIndexs);
        }
        else {
          if (_Var4._M_current != (KEquipPropTblIdx *)0x0) {
            iVar7 = pRecordIndexs->nQuality;
            (_Var4._M_current)->nRecordIdx = pRecordIndexs->nRecordIdx;
            (_Var4._M_current)->nQuality = iVar7;
          }
          ppKVar2 = &(pvVar3->super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>
                     )._M_impl._M_finish;
          *ppKVar2 = *ppKVar2 + 1;
        }
        pKVar6 = std::
                 map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
                 ::operator[]((map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
                               *)&local_2c,(int *)&local_14);
        pKVar6->m_nItemCount = pKVar6->m_nItemCount + 1;
        iVar8 = iVar8 + 1;
        local_64 = local_64 + 0xc;
        pRecordIndexs = pRecordIndexs + 1;
        if (iVar8 == nIdxCount) break;
        goto LAB_08073edc;
      }
    }
LAB_08073ec9:
    iVar8 = iVar8 + 1;
    pRecordIndexs = pRecordIndexs + 1;
    local_64 = local_64 + 0xc;
  } while (iVar8 != nIdxCount);
  iVar8 = 0;
LAB_08073f9b:
  do {
    iVar7 = (Rings->tblidx).nQuality;
    if (iVar7 == 1) {
                    /* Unresolved local var: KBASICPROP_EQUIPMENT_GOLD * pEquip@[???] */
      pKVar5 = (KBASICPROP_EQUIP_PLATINA *)
               _BPT_GetRecord<KBASICPROP_EQUIPMENT_GOLD>
                         ((Rings->tblidx).nRecordIdx,
                          (this->m_BPTLib).m_BPTGoldEq.super_KBasicPropertyTable.m_nNumOfEntries,
                          (this->m_BPTLib).m_BPTGoldEq.super_KBasicPropertyTable.m_pBuf);
joined_r0x08074200:
      if (pKVar5 != (KBASICPROP_EQUIP_PLATINA *)0x0) {
                    /* Unresolved local var: KBASICPROP_EQUIP_PLATINA * pEquip@[???] */
        Rings->nSuiteID =
             (pKVar5->super_KBASICPROP_EQUIP_EXT_SUITE).super_KBASICPROP_EQUIP_SUITE.m_nSuiteID;
      }
    }
    else if (iVar7 == 4) {
      pKVar5 = _BPT_GetRecord<KBASICPROP_EQUIP_PLATINA>
                         ((Rings->tblidx).nRecordIdx,
                          (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.
                          m_nNumOfEntries,
                          (this->m_BPTLib).m_BPTPlatinaEquip.super_KBasicPropertyTable.m_pBuf);
      goto joined_r0x08074200;
    }
    if (Rings->nSuiteID != 0) {
      __k = &Rings->nSuiteID;
      pKVar6 = std::
               map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
               ::operator[]((map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
                             *)&local_2c,__k);
      if ((int)pKVar6->m_aryvItem[Rings->nEquipPlace].
               super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>._M_impl.
               _M_finish -
          (int)pKVar6->m_aryvItem[Rings->nEquipPlace].
               super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>._M_impl.
               _M_start >> 3 == 0) {
        pKVar6 = std::
                 map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
                 ::operator[]((map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
                               *)&local_2c,__k);
        pKVar6->m_nItemCount = pKVar6->m_nItemCount + 1;
      }
      pKVar6 = std::
               map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
               ::operator[]((map<int,KSUITE_EQUIPMENT,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
                             *)&local_2c,__k);
      pvVar3 = pKVar6->m_aryvItem + Rings->nEquipPlace;
      _Var4._M_current =
           (pvVar3->super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>)._M_impl.
           _M_finish;
      if (_Var4._M_current !=
          (pvVar3->super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>)._M_impl.
          _M_end_of_storage) {
        if (_Var4._M_current != (KEquipPropTblIdx *)0x0) {
          iVar7 = (Rings->tblidx).nQuality;
          (_Var4._M_current)->nRecordIdx = (Rings->tblidx).nRecordIdx;
          (_Var4._M_current)->nQuality = iVar7;
        }
        iVar8 = iVar8 + 1;
        Rings = Rings + 1;
        ppKVar2 = &(pvVar3->super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>).
                   _M_impl._M_finish;
        *ppKVar2 = *ppKVar2 + 1;
        if (iVar8 == 2) break;
        goto LAB_08073f9b;
      }
      std::vector<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>::_M_insert_aux
                (pvVar3,_Var4,&Rings->tblidx);
    }
    iVar8 = iVar8 + 1;
    Rings = Rings + 1;
  } while (iVar8 != 2);
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_int,_KSUITE_EQUIPMENT>_> it@[???] */
  local_38 = local_2c._M_impl._M_header._M_left;
  if (p_Var1 != local_2c._M_impl._M_header._M_left) {
    do {
                    /* Unresolved local var: int nCurIncomingSuiteID@[???]
                       Unresolved local var: KSUITE_EQUIPMENT * sCurIncomingSuite@[???]
                       Unresolved local var: KSUITE_EQUIPMENT * pCurSuiteInLib@[???]
                       Unresolved local var: int nNeedActivitCount@[???]
                       Unresolved local var: int nActivitCount@[???]
                       Unresolved local var: int j@[???] */
      local_50 = local_38[1]._M_color;
      pKVar6 = _BPT_GetRecord<KSUITE_EQUIPMENT>
                         (local_50 - _S_black,
                          (this->m_BPTLib).m_BPTGoldEqSuite.super_KBasicPropertyTable.
                          m_nNumOfEntries,
                          (this->m_BPTLib).m_BPTGoldEqSuite.super_KBasicPropertyTable.m_pBuf);
                    /* Unresolved local var: _Rb_tree_const_iterator<std::pair<const_int,_int>_>
                       iter@[???] */
      local_14 = local_50;
      std::
      _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
      ::find(local_34,(_Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
                       *)&(this->m_BPTLib).m_BPTSuiteActivateCount,(int *)&local_14);
      if ((local_34[0]._M_node ==
           &(this->m_BPTLib).m_BPTSuiteActivateCount.m_mapActiviteCount._M_t._M_impl._M_header) ||
         (local_44 = local_34[0]._M_node[1]._M_parent, (int)local_44 < 1)) {
        local_44 = (_Rb_tree_node_base *)pKVar6->m_nItemCount;
LAB_080740d6:
        if (((int)local_44 <= (int)local_38[1]._M_parent) && (0 < nIdxCount)) {
          local_40 = 0;
          iVar8 = 0;
          local_3c = 0;
          local_60 = 0;
          local_6c = &local_38[1]._M_parent;
          do {
                    /* Unresolved local var: int n@[???] */
            if ((int)local_6c[2] - (int)local_6c[1] >> 3 != 0) {
              for (iVar7 = 0;
                  iVar7 < *(int *)((int)&pKVar6->m_aryvItem[0].
                                         super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>
                                         ._M_impl._M_finish + local_60) -
                          *(int *)((int)&pKVar6->m_aryvItem[0].
                                         super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>
                                         ._M_impl._M_start + local_60) >> 3; iVar7 = iVar7 + 1) {
                if (*(int *)(*(int *)((int)&pKVar6->m_aryvItem[0].
                                            super__Vector_base<KEquipPropTblIdx,std::allocator<KEquipPropTblIdx>_>
                                            ._M_impl._M_start + iVar8) + iVar7 * 8) ==
                    **(int **)(iVar8 + 4 + (int)&local_38[1]._M_parent)) {
                  local_40 = local_40 + 1;
                  break;
                }
              }
              if ((int)local_44 <= local_40) goto LAB_08074192;
            }
            local_3c = local_3c + 1;
            iVar8 = iVar8 + 0xc;
            local_60 = local_60 + 0xc;
            local_6c = local_6c + 3;
          } while (local_3c != nIdxCount);
        }
      }
      else if (pKVar6 != (KSUITE_EQUIPMENT *)0x0) goto LAB_080740d6;
                    /* Unresolved local var: void anon_var.dwarf_214569@[???] */
      local_38 = (_Rb_tree_node_base *)std::_Rb_tree_increment(local_38);
    } while (p_Var1 != local_38);
  }
  local_50 = ~_S_red;
LAB_08074192:
                    /* try { // try from 0807419f to 080741a3 has its CatchHandler @ 08074292 */
  std::
  _Rb_tree<int,std::pair<const_int,_KSUITE_EQUIPMENT>,std::_Select1st<std::pair<const_int,_KSUITE_EQUIPMENT>_>,std::less<int>,std::allocator<std::pair<const_int,_KSUITE_EQUIPMENT>_>_>
  ::_M_erase(&local_2c,
             (_Rb_tree_node<std::pair<const_int,_KSUITE_EQUIPMENT>_> *)
             local_2c._M_impl._M_header._M_parent);
  return local_50;
}
