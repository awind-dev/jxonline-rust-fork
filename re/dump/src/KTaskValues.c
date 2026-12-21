/*
 * KTaskValues
 * Luu/doc bien nhiem vu Task (toan bo 18 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_8eb782d55ac0c3770d10dfd5506ee60c73cfd51c34756f224a1239899f8d65a1)
 * Functions: 18/18 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x082083b0  (  29 bytes)  KTaskValues::GetBit  [ok]
// 0x082083d0  (  38 bytes)  KTaskValues::SetBit  [ok]
// 0x08208400  (  71 bytes)  KTaskValues::GetDoubleWordCount  [ok]
// 0x08208450  ( 109 bytes)  KTaskValues::SetTaskValue  [ok]
// 0x082084c0  ( 197 bytes)  KTaskValues::GetTaskStatus  [ok]
// 0x08208590  ( 231 bytes)  KTaskValues::PutTaskStatus  [ok]
// 0x08208680  ( 165 bytes)  KTaskValues::~KTaskValues  [ok]
// 0x08208730  ( 520 bytes)  KTaskValues::Save  [ok]
// 0x08208940  ( 156 bytes)  KTaskValues::CloseTask  [ok]
// 0x082089e0  ( 197 bytes)  KTaskValues::StartTask  [ok]
// 0x08208ab0  ( 165 bytes)  KTaskValues::~KTaskValues  [ok]
// 0x08208b60  (  84 bytes)  KTaskValues::GetCurrentTaskList  [ok]
// 0x08208bc0  ( 177 bytes)  KTaskValues::GetTmpList  [ok]
// 0x08208c80  ( 466 bytes)  KTaskValues::Load  [ok]
// 0x08208e60  ( 112 bytes)  KTaskValues::KTaskValues  [ok]
// 0x08208ed0  ( 112 bytes)  KTaskValues::KTaskValues  [ok]
// 0x08208f40  ( 274 bytes)  KTaskValues::PutTmpValue  [ok]
// 0x08209060  (  95 bytes)  KTaskValues::GetTmpValue  [ok]

// ============================================================================
// KTaskValues::GetBit
// Address : 0x082083b0  |  Size: 29 bytes
// Symbol  : _ZN11KTaskValues6GetBitEii
// ============================================================================
/* DWARF original prototype: BOOL GetBit(KTaskValues * this, int nValue, int nOffset) */

BOOL __thiscall KTaskValues::GetBit(KTaskValues *this,int nValue,int nOffset)

{
  return (uint)((nValue & 1 << (0x1fU - (char)nOffset & 0x1f)) != 0);
}

// ============================================================================
// KTaskValues::SetBit
// Address : 0x082083d0  |  Size: 38 bytes
// Symbol  : _ZN11KTaskValues6SetBitERiii
// ============================================================================
/* DWARF original prototype: void SetBit(KTaskValues * this, int * nValue, int nOffset, BOOL
   bEnable) */

void __thiscall KTaskValues::SetBit(KTaskValues *this,int *nValue,int nOffset,BOOL bEnable)

{
  uint uVar1;
  
                    /* Unresolved local var: int nMask@[???] */
  uVar1 = 1 << (0x1fU - (char)nOffset & 0x1f);
  if (bEnable == 0) {
    *nValue = *nValue & ~uVar1;
    return;
  }
  *nValue = *nValue | uVar1;
  return;
}

// ============================================================================
// KTaskValues::GetDoubleWordCount
// Address : 0x08208400  |  Size: 71 bytes
// Symbol  : _ZN11KTaskValues18GetDoubleWordCountEv
// ============================================================================
/* DWARF original prototype: int GetDoubleWordCount(KTaskValues * this) */

int __thiscall KTaskValues::GetDoubleWordCount(KTaskValues *this)

{
  _Rb_tree_node_base *p_Var1;
  int iVar2;
  
                    /* Unresolved local var: int nCount@[???]
                       Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>
                       it@[???] */
  iVar2 = 1;
  for (p_Var1 = (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left;
      p_Var1 != &(this->m_mapTmpValues)._M_t._M_impl._M_header;
      p_Var1 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var1)) {
                    /* Unresolved local var: TmpList * pTask@[???] */
    iVar2 = iVar2 + 2;
    if (p_Var1[1]._M_parent != (_Rb_tree_node_base *)0x0) {
      iVar2 = iVar2 + (int)p_Var1[1]._M_parent[1]._M_parent * 2;
    }
                    /* Unresolved local var: void anon_var.dwarf_13388fa@[???] */
  }
  return iVar2;
}

// ============================================================================
// KTaskValues::SetTaskValue
// Address : 0x08208450  |  Size: 109 bytes
// Symbol  : _ZN11KTaskValues12SetTaskValueEP7KPlayerii
// ============================================================================
/* DWARF original prototype: void SetTaskValue(KTaskValues * this, KPlayer * pOwner, int nKey, int
   nVal) */

void __thiscall KTaskValues::SetTaskValue(KTaskValues *this,KPlayer *pOwner,int nKey,int nVal)

{
  DWORD DVar1;
  
  DVar1 = KPlayerTask::GetSaveVal(&pOwner->m_cTask,nKey);
  if (DVar1 == nVal) {
    return;
  }
  KPlayer::SetTaskValue(pOwner,nKey,nVal,1);
  KPlayer::SyncTaskValueToClient(pOwner,nKey);
  return;
}

// ============================================================================
// KTaskValues::GetTaskStatus
// Address : 0x082084c0  |  Size: 197 bytes
// Symbol  : _ZN11KTaskValues13GetTaskStatusEmPt
// ============================================================================
/* DWARF original prototype: BOOL GetTaskStatus(KTaskValues * this, DWORD dwTaskNo, WORD * pnStatus)
    */

BOOL __thiscall KTaskValues::GetTaskStatus(KTaskValues *this,DWORD dwTaskNo,WORD *pnStatus)

{
  int nOffset;
  LPCSTR pszTaskName;
  int iVar1;
  DWORD nValue;
  BOOL BVar2;
  BOOL BVar3;
  ushort uVar4;
  
                    /* Unresolved local var: LPCSTR pszTaskName@[???]
                       Unresolved local var: int nTaskIndex@[???]
                       Unresolved local var: int nIntOffset@[???]
                       Unresolved local var: int nBitOffset@[???]
                       Unresolved local var: int nTaskValue@[???]
                       Unresolved local var: WORD wResult@[???] */
  pszTaskName = KTaskKeyMap::GetTaskName(this->m_pKeyMap,dwTaskNo);
  BVar3 = 0;
  if (pszTaskName != (LPCSTR)0x0) {
    iVar1 = KTaskKeyMap::GetTaskIndex(this->m_pKeyMap,pszTaskName);
    nOffset = (iVar1 % 0x10) * 2;
    nValue = KPlayerTask::GetSaveVal
                       (&this->m_pOwner->m_cTask,
                        ((int)(iVar1 + ((uint)(iVar1 >> 0x1f) >> 0x1c)) >> 4) + 2000);
    BVar3 = GetBit(this,nValue,nOffset);
    BVar2 = GetBit(this,nValue,nOffset + 1);
    uVar4 = ~-(ushort)(BVar3 == 0) & 2;
    if (BVar2 != 0) {
      uVar4 = uVar4 | 1;
    }
    BVar3 = 1;
    *pnStatus = uVar4;
  }
  return BVar3;
}

// ============================================================================
// KTaskValues::PutTaskStatus
// Address : 0x08208590  |  Size: 231 bytes
// Symbol  : _ZN11KTaskValues13PutTaskStatusEmt
// ============================================================================
/* DWARF original prototype: BOOL PutTaskStatus(KTaskValues * this, DWORD dwTaskNo, WORD nStatus) */

BOOL __thiscall KTaskValues::PutTaskStatus(KTaskValues *this,DWORD dwTaskNo,WORD nStatus)

{
  LPCSTR pszTaskName;
  int iVar1;
  int nNo;
  int nTaskValue;
  
                    /* Unresolved local var: LPCSTR pszTaskName@[???]
                       Unresolved local var: int nTaskIndex@[???]
                       Unresolved local var: int nIntOffset@[???]
                       Unresolved local var: int nBitOffset@[???] */
  pszTaskName = KTaskKeyMap::GetTaskName(this->m_pKeyMap,dwTaskNo);
  if (pszTaskName != (LPCSTR)0x0) {
    iVar1 = KTaskKeyMap::GetTaskIndex(this->m_pKeyMap,pszTaskName);
    nNo = ((int)(iVar1 + ((uint)(iVar1 >> 0x1f) >> 0x1c)) >> 4) + 2000;
    iVar1 = (iVar1 % 0x10) * 2;
    nTaskValue = KPlayerTask::GetSaveVal(&this->m_pOwner->m_cTask,nNo);
    SetBit(this,&nTaskValue,iVar1,nStatus >> 1 & 1);
    SetBit(this,&nTaskValue,iVar1 + 1,nStatus & 1);
    SetTaskValue(this,this->m_pOwner,nNo,nTaskValue);
  }
  return (uint)(pszTaskName != (LPCSTR)0x0);
}

// ============================================================================
// KTaskValues::~KTaskValues
// Address : 0x08208680  |  Size: 165 bytes
// Symbol  : _ZN11KTaskValuesD1Ev
// ============================================================================
/* DWARF original prototype: void ~KTaskValues(KTaskValues * this, int __in_chrg) */

void __thiscall KTaskValues::~KTaskValues(KTaskValues *this,int __in_chrg)

{
  _Rb_tree_node_base *this_00;
  _Rb_tree_node_base *p_Var1;
  _Rb_tree_node_base *p_Var2;
  
  p_Var2 = &(this->m_mapTmpValues)._M_t._M_impl._M_header;
                    /* Unresolved local var: void anon_var_0@[???] */
  for (p_Var1 = (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left; p_Var1 != p_Var2;
      p_Var1 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var1)) {
                    /* Unresolved local var: void anon_var_0@[???] */
    this_00 = p_Var1[1]._M_parent;
    if (this_00 != (_Rb_tree_node_base *)0x0) {
                    /* try { // try from 082086a9 to 082086ad has its CatchHandler @ 08208705 */
      std::
      _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
      ::_M_erase((_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
                  *)this_00,
                 (_Rb_tree_node<std::pair<const_long_unsigned_int,_long_unsigned_int>_> *)
                 this_00->_M_left);
      operator_delete(this_00);
    }
                    /* Unresolved local var: void anon_var.dwarf_1338cda@[???] */
                    /* try { // try from 082086b9 to 082086d5 has its CatchHandler @ 08208705 */
  }
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
  ::_M_erase((_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
              *)this,(_Rb_tree_node<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> *)
                     (this->m_mapTmpValues)._M_t._M_impl._M_header._M_parent);
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left = p_Var2;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_right = p_Var2;
  (this->m_mapTmpValues)._M_t._M_impl._M_node_count = 0;
                    /* try { // try from 082086f8 to 082086fc has its CatchHandler @ 08208721 */
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
  ::_M_erase((_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
              *)this,(_Rb_tree_node<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> *)0x0
            );
  return;
}

// ============================================================================
// KTaskValues::Save
// Address : 0x08208730  |  Size: 520 bytes
// Symbol  : _ZN11KTaskValues4SaveEP7KPlayer
// ============================================================================
/* DWARF original prototype: void Save(KTaskValues * this, KPlayer * pOwner) */

void __thiscall KTaskValues::Save(KTaskValues *this,KPlayer *pOwner)

{
  _Rb_tree_node_base *nVal;
  _Rb_tree_node_base *p_Var1;
  _Rb_tree_node_base *p_Var2;
  int iVar3;
  int local_24;
  int local_20;
  _Rb_tree_node_base *local_14;
  
                    /* Unresolved local var: DWORD dwTaskCount@[???]
                       Unresolved local var: int nIndex@[???]
                       Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>
                       it@[???] */
  local_14 = (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left;
  p_Var2 = &(this->m_mapTmpValues)._M_t._M_impl._M_header;
  if (local_14 == p_Var2) {
    SetTaskValue(this,pOwner,0x898,0);
    local_20 = 0x899;
  }
  else {
    local_24 = 0;
    local_20 = 0x899;
    do {
                    /* Unresolved local var: TmpList * pTmpList@[???]
                       Unresolved local var: DWORD dwTmpCount@[???] */
      if (local_14[1]._M_parent == (_Rb_tree_node_base *)0x0) {
        iVar3 = local_20 + 1;
        SetTaskValue(this,pOwner,local_20,local_14[1]._M_color);
        local_20 = local_20 + 2;
        SetTaskValue(this,pOwner,iVar3,0);
      }
      else {
        p_Var1 = local_14[1]._M_parent[1]._M_parent;
        iVar3 = local_20 + 1;
        SetTaskValue(this,pOwner,local_20,local_14[1]._M_color);
        local_20 = local_20 + 2;
        SetTaskValue(this,pOwner,iVar3,(int)p_Var1);
                    /* Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>
                       iter@[???] */
        if ((p_Var1 != (_Rb_tree_node_base *)0x0) &&
           (p_Var1 = (local_14[1]._M_parent)->_M_right,
           p_Var1 != (_Rb_tree_node_base *)&(local_14[1]._M_parent)->_M_parent)) {
          do {
                    /* Unresolved local var: DWORD dwKey@[???]
                       Unresolved local var: DWORD dwVal@[???] */
            nVal = p_Var1[1]._M_parent;
            iVar3 = local_20 + 1;
            SetTaskValue(this,pOwner,local_20,p_Var1[1]._M_color);
            local_20 = local_20 + 2;
            SetTaskValue(this,pOwner,iVar3,(int)nVal);
                    /* Unresolved local var: void anon_var.dwarf_1339383@[???] */
            p_Var1 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var1);
          } while ((_Rb_tree_node_base *)&(local_14[1]._M_parent)->_M_parent != p_Var1);
        }
      }
                    /* Unresolved local var: void anon_var.dwarf_1339399@[???] */
      local_24 = local_24 + 1;
      local_14 = (_Rb_tree_node_base *)std::_Rb_tree_increment(local_14);
    } while (p_Var2 != local_14);
    SetTaskValue(this,pOwner,0x898,local_24);
    if (0x8fb < local_20) {
      return;
    }
  }
  while( true ) {
    SetTaskValue(this,pOwner,local_20,0);
    if (0x8fb < local_20 + 1) break;
    local_20 = local_20 + 1;
  }
  return;
}

// ============================================================================
// KTaskValues::CloseTask
// Address : 0x08208940  |  Size: 156 bytes
// Symbol  : _ZN11KTaskValues9CloseTaskEm
// ============================================================================
/* DWARF original prototype: BOOL CloseTask(KTaskValues * this, DWORD dwTaskNo) */

BOOL __thiscall KTaskValues::CloseTask(KTaskValues *this,DWORD dwTaskNo)

{
  size_t *psVar1;
  _Rb_tree_node_base *this_00;
  KPlayer *pOwner;
  BOOL BVar2;
  void *pvVar3;
  _Rb_tree_node_base *p_Var4;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> local_14;
  
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>
                       it@[???]
                       Unresolved local var: TmpList * pTmpList@[???] */
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
  ::find(&local_14,
         (_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
          *)this,&dwTaskNo);
  BVar2 = 0;
  p_Var4 = &(this->m_mapTmpValues)._M_t._M_impl._M_header;
  if (local_14._M_node != p_Var4) {
    this_00 = local_14._M_node[1]._M_parent;
    if (this_00 != (_Rb_tree_node_base *)0x0) {
                    /* try { // try from 0820898b to 0820898f has its CatchHandler @ 082089d4 */
      std::
      _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
      ::_M_erase((_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
                  *)this_00,
                 (_Rb_tree_node<std::pair<const_long_unsigned_int,_long_unsigned_int>_> *)
                 this_00->_M_left);
      operator_delete(this_00);
    }
                    /* Unresolved local var:
                       _Rb_tree_node<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> *
                       __y@[???] */
    pvVar3 = (void *)std::_Rb_tree_rebalance_for_erase(local_14._M_node,p_Var4);
    operator_delete(pvVar3);
    pOwner = this->m_pOwner;
    psVar1 = &(this->m_mapTmpValues)._M_t._M_impl._M_node_count;
    *psVar1 = *psVar1 - 1;
    Save(this,pOwner);
    BVar2 = 1;
  }
  return BVar2;
}

// ============================================================================
// KTaskValues::StartTask
// Address : 0x082089e0  |  Size: 197 bytes
// Symbol  : _ZN11KTaskValues9StartTaskEm
// ============================================================================
/* DWARF original prototype: BOOL StartTask(KTaskValues * this, DWORD dwTaskNo) */

BOOL __thiscall KTaskValues::StartTask(KTaskValues *this,DWORD dwTaskNo)

{
  _Rb_tree_node_base *p_Var1;
  BOOL BVar2;
  int iVar3;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> local_2c;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> local_28;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> local_24 [3];
  pair<const_long_unsigned_int,KTaskValues::TmpList> local_18;
  
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>
                       it@[???]
                       Unresolved local var: TmpList * pTmpList@[???] */
  p_Var1 = &(this->m_mapTmpValues)._M_t._M_impl._M_header;
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
  ::find(local_24,(_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
                   *)this,&dwTaskNo);
  if ((p_Var1 == local_24[0]._M_node) && (iVar3 = GetDoubleWordCount(this), iVar3 < 99)) {
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>
                       __i@[???] */
    std::
    _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
    ::lower_bound(&local_28,
                  (_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
                   *)this,&dwTaskNo);
    if ((p_Var1 == local_28._M_node) || (dwTaskNo < local_28._M_node[1]._M_color)) {
      local_18.second.pValues =
           (map<long_unsigned_int,long_unsigned_int,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
            *)0x0;
      local_18.first = dwTaskNo;
      std::
      _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
      ::insert_unique(&local_2c,
                      (_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
                       *)this,local_28,&local_18);
      local_28._M_node = local_2c._M_node;
    }
    local_28._M_node[1]._M_parent = (_Rb_tree_node_base *)0x0;
    Save(this,this->m_pOwner);
    BVar2 = 1;
  }
  else {
    BVar2 = 0;
  }
  return BVar2;
}

// ============================================================================
// KTaskValues::~KTaskValues
// Address : 0x08208ab0  |  Size: 165 bytes
// Symbol  : _ZN11KTaskValuesD2Ev
// ============================================================================
/* DWARF original prototype: void ~KTaskValues(KTaskValues * this, int __in_chrg) */

void __thiscall KTaskValues::~KTaskValues(KTaskValues *this,int __in_chrg)

{
  _Rb_tree_node_base *this_00;
  _Rb_tree_node_base *p_Var1;
  _Rb_tree_node_base *p_Var2;
  
  p_Var2 = &(this->m_mapTmpValues)._M_t._M_impl._M_header;
                    /* Unresolved local var: void anon_var_0@[???] */
  for (p_Var1 = (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left; p_Var1 != p_Var2;
      p_Var1 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var1)) {
                    /* Unresolved local var: void anon_var_0@[???] */
    this_00 = p_Var1[1]._M_parent;
    if (this_00 != (_Rb_tree_node_base *)0x0) {
                    /* try { // try from 08208ad9 to 08208add has its CatchHandler @ 08208b35 */
      std::
      _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
      ::_M_erase((_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
                  *)this_00,
                 (_Rb_tree_node<std::pair<const_long_unsigned_int,_long_unsigned_int>_> *)
                 this_00->_M_left);
      operator_delete(this_00);
    }
                    /* Unresolved local var: void anon_var.dwarf_1339836@[???] */
                    /* try { // try from 08208ae9 to 08208b05 has its CatchHandler @ 08208b35 */
  }
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
  ::_M_erase((_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
              *)this,(_Rb_tree_node<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> *)
                     (this->m_mapTmpValues)._M_t._M_impl._M_header._M_parent);
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left = p_Var2;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_right = p_Var2;
  (this->m_mapTmpValues)._M_t._M_impl._M_node_count = 0;
                    /* try { // try from 08208b28 to 08208b2c has its CatchHandler @ 08208b51 */
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
  ::_M_erase((_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
              *)this,(_Rb_tree_node<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> *)0x0
            );
  return;
}

// ============================================================================
// KTaskValues::GetCurrentTaskList
// Address : 0x08208b60  |  Size: 84 bytes
// Symbol  : _ZN11KTaskValues18GetCurrentTaskListERSt4listImSaImEE
// ============================================================================
/* DWARF original prototype: void GetCurrentTaskList(KTaskValues * this,
   list<long_unsigned_int,std::allocator<long_unsigned_int>_> * listTaskNo) */

void __thiscall
KTaskValues::GetCurrentTaskList
          (KTaskValues *this,list<long_unsigned_int,std::allocator<long_unsigned_int>_> *listTaskNo)

{
  _List_node_base *p_Var1;
  _Rb_tree_node_base *p_Var2;
  
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>
                       it@[???] */
  for (p_Var2 = (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left;
      p_Var2 != &(this->m_mapTmpValues)._M_t._M_impl._M_header;
      p_Var2 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var2)) {
                    /* Unresolved local var: _List_node<long_unsigned_int> * __tmp@[???]
                       Unresolved local var: _List_node<long_unsigned_int> * __p@[???] */
    p_Var1 = operator_new(0xc);
    p_Var1[1]._M_next = (_List_node_base *)p_Var2[1]._M_color;
    std::_List_node_base::hook(p_Var1);
                    /* Unresolved local var: void anon_var.dwarf_1339b57@[???] */
  }
  return;
}

// ============================================================================
// KTaskValues::GetTmpList
// Address : 0x08208bc0  |  Size: 177 bytes
// Symbol  : _ZN11KTaskValues10GetTmpListEm
// ============================================================================
/* DWARF original prototype: TmpList * GetTmpList(KTaskValues * this, DWORD dwTaskNo) */

TmpList * __thiscall KTaskValues::GetTmpList(KTaskValues *this,DWORD dwTaskNo)

{
  _Rb_tree_node_base *p_Var1;
  _Rb_tree_node_base **pp_Var2;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> local_2c;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> local_28;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_> local_24 [3];
  pair<const_long_unsigned_int,KTaskValues::TmpList> local_18;
  
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>
                       it@[???]
                       Unresolved local var: TmpList * pTmpList@[???] */
  p_Var1 = &(this->m_mapTmpValues)._M_t._M_impl._M_header;
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
  ::find(local_24,(_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
                   *)this,&dwTaskNo);
  if (p_Var1 == local_24[0]._M_node) {
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>
                       __i@[???] */
    std::
    _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
    ::lower_bound(&local_28,
                  (_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
                   *)this,&dwTaskNo);
    if ((local_28._M_node == p_Var1) || (dwTaskNo < local_28._M_node[1]._M_color)) {
      local_18.first = dwTaskNo;
      local_18.second.pValues =
           (map<long_unsigned_int,long_unsigned_int,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
            *)0x0;
      std::
      _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
      ::insert_unique(&local_2c,
                      (_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_KTaskValues::TmpList>,std::_Select1st<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_KTaskValues::TmpList>_>_>
                       *)this,local_28,&local_18);
      pp_Var2 = &local_2c._M_node[1]._M_parent;
      local_2c._M_node[1]._M_parent = (_Rb_tree_node_base *)0x0;
    }
    else {
      pp_Var2 = &local_28._M_node[1]._M_parent;
      local_28._M_node[1]._M_parent = (_Rb_tree_node_base *)0x0;
    }
  }
  else {
    pp_Var2 = &local_24[0]._M_node[1]._M_parent;
  }
  return (TmpList *)pp_Var2;
}

// ============================================================================
// KTaskValues::Load
// Address : 0x08208c80  |  Size: 466 bytes
// Symbol  : _ZN11KTaskValues4LoadEP7KPlayer
// ============================================================================
/* DWARF original prototype: BOOL Load(KTaskValues * this, KPlayer * pOwner) */

BOOL __thiscall KTaskValues::Load(KTaskValues *this,KPlayer *pOwner)

{
  int iVar1;
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
  *this_00;
  KPlayerTask *this_01;
  DWORD DVar2;
  DWORD dwTaskNo;
  DWORD DVar3;
  TmpList *pTVar4;
  _Rb_tree_node_base *p_Var5;
  map<long_unsigned_int,long_unsigned_int,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
  *pmVar6;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_> _Var7;
  int nNo;
  int local_44;
  int nTaskCount;
  int i;
  TmpList *pTmpList;
  int j;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_> local_28;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_> local_24 [2];
  pair<const_long_unsigned_int,long_unsigned_int> local_1c;
  DWORD dwKey;
  
                    /* Unresolved local var: int nIndex@[???] */
  this_01 = &pOwner->m_cTask;
  DVar2 = KPlayerTask::GetSaveVal(this_01,0x898);
  if ((int)DVar2 < 1) {
    return 1;
  }
  local_44 = 0x899;
  i = 0;
  while( true ) {
                    /* Unresolved local var: DWORD dwTaskNo@[???]
                       Unresolved local var: DWORD dwTmpCount@[???] */
    dwTaskNo = KPlayerTask::GetSaveVal(this_01,local_44);
    iVar1 = local_44 + 2;
    DVar3 = KPlayerTask::GetSaveVal(this_01,local_44 + 1);
    if (0x8fb < local_44 + 4 + DVar3 * 2) {
      return 0;
    }
    pTVar4 = GetTmpList(this,dwTaskNo);
    local_44 = iVar1;
    if (DVar3 != 0) {
      if (pTVar4->pValues ==
          (map<long_unsigned_int,long_unsigned_int,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
           *)0x0) {
        pmVar6 = operator_new(0x18);
        p_Var5 = &(pmVar6->_M_t)._M_impl._M_header;
        (pmVar6->_M_t)._M_impl._M_header._M_left = p_Var5;
        (pmVar6->_M_t)._M_impl._M_header._M_right = p_Var5;
        (pmVar6->_M_t)._M_impl._M_node_count = 0;
        (pmVar6->_M_t)._M_impl._M_header._M_color = _S_red;
        (pmVar6->_M_t)._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
        pTVar4->pValues = pmVar6;
      }
      if (0 < (int)DVar3) {
        j = 0;
        nNo = iVar1;
        do {
          dwKey = KPlayerTask::GetSaveVal(this_01,nNo);
          p_Var5 = (_Rb_tree_node_base *)KPlayerTask::GetSaveVal(this_01,nNo + 1);
          this_00 = &pTVar4->pValues->_M_t;
          std::
          _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
          ::lower_bound(local_24,this_00,&dwKey);
                    /* Unresolved local var: DWORD dwVal@[???]
                       Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>
                       __i@[???] */
          if ((local_24[0]._M_node == &(this_00->_M_impl)._M_header) ||
             (_Var7._M_node = local_24[0]._M_node, dwKey < local_24[0]._M_node[1]._M_color)) {
            local_1c.second = 0;
            local_1c.first = dwKey;
            std::
            _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
            ::insert_unique(&local_28,this_00,local_24[0],&local_1c);
            _Var7._M_node = local_28._M_node;
          }
          j = j + 1;
          _Var7._M_node[1]._M_parent = p_Var5;
          nNo = nNo + 2;
        } while (DVar3 != j);
        local_44 = iVar1 + DVar3 * 2;
      }
    }
    i = i + 1;
    if (DVar2 == i) break;
    if (0x8f9 < local_44) {
      return 0;
    }
  }
  return 1;
}

// ============================================================================
// KTaskValues::KTaskValues
// Address : 0x08208e60  |  Size: 112 bytes
// Symbol  : _ZN11KTaskValuesC1EP7KPlayerPK11KTaskKeyMap
// ============================================================================
/* DWARF original prototype: void KTaskValues(KTaskValues * this, KPlayer * pOwner, KTaskKeyMap *
   pKeyMap) */

void __thiscall KTaskValues::KTaskValues(KTaskValues *this,KPlayer *pOwner,KTaskKeyMap *pKeyMap)

{
  _Rb_tree_node_base *p_Var1;
  
  p_Var1 = &(this->m_mapTmpValues)._M_t._M_impl._M_header;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_mapTmpValues)._M_t._M_impl._M_node_count = 0;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  this->m_pOwner = pOwner;
  this->m_pKeyMap = pKeyMap;
                    /* try { // try from 08208ea0 to 08208ea4 has its CatchHandler @ 08208eaf */
  Load(this,pOwner);
  return;
}

// ============================================================================
// KTaskValues::KTaskValues
// Address : 0x08208ed0  |  Size: 112 bytes
// Symbol  : _ZN11KTaskValuesC2EP7KPlayerPK11KTaskKeyMap
// ============================================================================
/* DWARF original prototype: void KTaskValues(KTaskValues * this, KPlayer * pOwner, KTaskKeyMap *
   pKeyMap) */

void __thiscall KTaskValues::KTaskValues(KTaskValues *this,KPlayer *pOwner,KTaskKeyMap *pKeyMap)

{
  _Rb_tree_node_base *p_Var1;
  
  p_Var1 = &(this->m_mapTmpValues)._M_t._M_impl._M_header;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_mapTmpValues)._M_t._M_impl._M_node_count = 0;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_color = _S_red;
  (this->m_mapTmpValues)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  this->m_pOwner = pOwner;
  this->m_pKeyMap = pKeyMap;
                    /* try { // try from 08208f10 to 08208f14 has its CatchHandler @ 08208f1f */
  Load(this,pOwner);
  return;
}

// ============================================================================
// KTaskValues::PutTmpValue
// Address : 0x08208f40  |  Size: 274 bytes
// Symbol  : _ZN11KTaskValues11PutTmpValueEmmm
// ============================================================================
/* DWARF original prototype: BOOL PutTmpValue(KTaskValues * this, DWORD dwTaskNo, DWORD dwID, DWORD
   dwValue) */

BOOL __thiscall KTaskValues::PutTmpValue(KTaskValues *this,DWORD dwTaskNo,DWORD dwID,DWORD dwValue)

{
  _Rb_tree_node_base *p_Var1;
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
  *p_Var2;
  TmpList *pTVar3;
  int iVar4;
  map<long_unsigned_int,long_unsigned_int,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
  *pmVar5;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_> local_2c;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_> local_28;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_> local_24 [3];
  pair<const_long_unsigned_int,long_unsigned_int> local_18;
  
                    /* Unresolved local var: TmpList * pTmpList@[???]
                       Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>
                       it@[???] */
  pTVar3 = GetTmpList(this,dwTaskNo);
  p_Var2 = &pTVar3->pValues->_M_t;
  if ((p_Var2 == (_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
                  *)0x0) ||
     (std::
      _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
      ::find(local_24,p_Var2,&dwID), &(p_Var2->_M_impl)._M_header == local_24[0]._M_node)) {
    iVar4 = GetDoubleWordCount(this);
    if (0x62 < iVar4) {
      return 0;
    }
    if (pTVar3->pValues ==
        (map<long_unsigned_int,long_unsigned_int,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
         *)0x0) {
      pmVar5 = operator_new(0x18);
      p_Var1 = &(pmVar5->_M_t)._M_impl._M_header;
      (pmVar5->_M_t)._M_impl._M_node_count = 0;
      (pmVar5->_M_t)._M_impl._M_header._M_color = _S_red;
      (pmVar5->_M_t)._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
      (pmVar5->_M_t)._M_impl._M_header._M_left = p_Var1;
      (pmVar5->_M_t)._M_impl._M_header._M_right = p_Var1;
      pTVar3->pValues = pmVar5;
    }
  }
  p_Var2 = &pTVar3->pValues->_M_t;
                    /* Unresolved local var:
                       _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>
                       __i@[???] */
  std::
  _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
  ::lower_bound(&local_28,p_Var2,&dwID);
  if ((&(p_Var2->_M_impl)._M_header == local_28._M_node) || (dwID < local_28._M_node[1]._M_color)) {
    local_18.first = dwID;
    local_18.second = 0;
    std::
    _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
    ::insert_unique(&local_2c,p_Var2,local_28,&local_18);
    local_28._M_node = local_2c._M_node;
  }
  local_28._M_node[1]._M_parent = (_Rb_tree_node_base *)dwValue;
  Save(this,this->m_pOwner);
  return 1;
}

// ============================================================================
// KTaskValues::GetTmpValue
// Address : 0x08209060  |  Size: 95 bytes
// Symbol  : _ZN11KTaskValues11GetTmpValueEmmPm
// ============================================================================
/* DWARF original prototype: BOOL GetTmpValue(KTaskValues * this, DWORD dwTaskNo, DWORD dwID, DWORD
   * pdwValue) */

BOOL __thiscall
KTaskValues::GetTmpValue(KTaskValues *this,DWORD dwTaskNo,DWORD dwID,DWORD *pdwValue)

{
  TmpList *pTVar1;
  _Rb_tree_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_> local_c;
  
                    /* Unresolved local var: TmpList * pTmpList@[???] */
  pTVar1 = GetTmpList(this,dwTaskNo);
  if (&pTVar1->pValues->_M_t !=
      (_Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
       *)0x0) {
                    /* Unresolved local var:
                       _Rb_tree_const_iterator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>
                       it@[???] */
    std::
    _Rb_tree<long_unsigned_int,std::pair<const_long_unsigned_int,_long_unsigned_int>,std::_Select1st<std::pair<const_long_unsigned_int,_long_unsigned_int>_>,std::less<long_unsigned_int>,std::allocator<std::pair<const_long_unsigned_int,_long_unsigned_int>_>_>
    ::find(&local_c,&pTVar1->pValues->_M_t,&dwID);
    if (local_c._M_node != &(pTVar1->pValues->_M_t)._M_impl._M_header) {
      *pdwValue = (DWORD)local_c._M_node[1]._M_parent;
      return 1;
    }
  }
  return 0;
}
