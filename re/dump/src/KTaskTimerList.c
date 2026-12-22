/*
 * KTaskTimerList
 * Timer nhiem vu (toan bo 16 ham)
 *
 * Binary   : re/dump/jx_linux_y (JX Linux 6.0 Bach Kim, ELF 32-bit x86, full DWARF)
 * SHA-256  : 7317f67f3f6ef664c2844d5504b053ae0c2f2f0712883656f0e7c4b66cc6516c
 * Decomp   : REA / Ghidra 12.2 (batch_decompile, ev_3cc9ab04f6ed37d19b42a14cd2e7d7b10c89dc8756c651a10f191ba932d49999)
 * Functions: 16/16 ok (failed: 0)
 *
 * LUU Y: Day la pseudocode decompile de doi chieu logic goc, khong phai ma nguon C++ goc.
 */

/* === Muc luc ham === */
// 0x08112410  (  14 bytes)  KTaskTimerList::GetTimerCount  [ok]
// 0x08112610  (  39 bytes)  KTaskTimerList::SaveTimer  [ok]
// 0x08112640  (  39 bytes)  KTaskTimerList::LoadTimer  [ok]
// 0x081127a0  ( 172 bytes)  KTaskTimerList::Save  [ok]
// 0x08112b60  (  84 bytes)  KTaskTimerList::GetTimerList  [ok]
// 0x08113120  (  60 bytes)  KTaskTimerList::HasTimer  [ok]
// 0x08113160  (  82 bytes)  KTaskTimerList::IsTimerSuspending  [ok]
// 0x081131c0  (  82 bytes)  KTaskTimerList::ResumeTimer  [ok]
// 0x08113220  (  82 bytes)  KTaskTimerList::SuspendTimer  [ok]
// 0x08113280  (  85 bytes)  KTaskTimerList::GetRestCount  [ok]
// 0x081132e0  (  92 bytes)  KTaskTimerList::GetRestTime  [ok]
// 0x08113340  ( 156 bytes)  KTaskTimerList::CloseTimer  [ok]
// 0x081133e0  ( 219 bytes)  KTaskTimerList::CreateTimer  [ok]
// 0x081134c0  ( 302 bytes)  KTaskTimerList::StartTimer  [ok]
// 0x08113650  ( 469 bytes)  KTaskTimerList::Load  [ok]
// 0x081139d0  ( 215 bytes)  KTaskTimerList::Activate  [ok]

// ============================================================================
// KTaskTimerList::GetTimerCount
// Address : 0x08112410  |  Size: 14 bytes
// Symbol  : _ZN14KTaskTimerList13GetTimerCountEv
// ============================================================================
/* DWARF original prototype: int GetTimerCount(KTaskTimerList * this) */

int __thiscall KTaskTimerList::GetTimerCount(KTaskTimerList *this)

{
  return (this->m_mapUsingTimers)._M_t._M_impl._M_node_count;
}

// ============================================================================
// KTaskTimerList::SaveTimer
// Address : 0x08112610  |  Size: 39 bytes
// Symbol  : _ZN14KTaskTimerList9SaveTimerEPiPK10TTaskTimer
// ============================================================================
void KTaskTimerList::SaveTimer(int *nTaskValues,TTaskTimer *pTimer)

{
                    /* Unresolved local var: int nIndex@[???] */
  *nTaskValues = pTimer->nTimerId;
  nTaskValues[1] = pTimer->nInterval;
  nTaskValues[2] = pTimer->nLastTime;
  nTaskValues[3] = pTimer->nLastQuit;
  *(anon_struct_dwarf_46fc6e *)(nTaskValues + 4) = pTimer->cOption;
  return;
}

// ============================================================================
// KTaskTimerList::LoadTimer
// Address : 0x08112640  |  Size: 39 bytes
// Symbol  : _ZN14KTaskTimerList9LoadTimerEPKiP10TTaskTimer
// ============================================================================
void KTaskTimerList::LoadTimer(int *nTaskValues,TTaskTimer *pTimer)

{
                    /* Unresolved local var: int nIndex@[???] */
  pTimer->nTimerId = *nTaskValues;
  pTimer->nInterval = nTaskValues[1];
  pTimer->nLastTime = nTaskValues[2];
  pTimer->nLastQuit = nTaskValues[3];
  pTimer->cOption = *(anon_struct_dwarf_46fc6e *)(nTaskValues + 4);
  return;
}

// ============================================================================
// KTaskTimerList::Save
// Address : 0x081127a0  |  Size: 172 bytes
// Symbol  : _ZN14KTaskTimerList4SaveEP7KPlayeri
// ============================================================================
/* DWARF original prototype: void Save(KTaskTimerList * this, KPlayer * pOwner, int nCurrent) */

void __thiscall KTaskTimerList::Save(KTaskTimerList *this,KPlayer *pOwner,int nCurrent)

{
  int *piVar1;
  int nTaskID;
  int iVar2;
  int i;
  int local_34;
  int aiStack_28 [6];
  
  i = 0;
  local_34 = 0x64b;
  do {
                    /* Unresolved local var: int[5] nTaskVals@[???]
                       Unresolved local var: KTaskTimer * pTimer@[???]
                       Unresolved local var: int nIndex@[???] */
    if (this->m_cTaskTimers[0].m_cTimer.nTimerId == 0) {
      aiStack_28[1] = 0;
      aiStack_28[2] = 0;
      aiStack_28[3] = 0;
      aiStack_28[4] = 0;
      aiStack_28[5] = 0;
    }
    else {
      KTaskTimer::Save(this->m_cTaskTimers,aiStack_28 + 1,nCurrent);
    }
    iVar2 = 1;
    nTaskID = local_34;
    do {
      piVar1 = aiStack_28 + iVar2;
                    /* Unresolved local var: int j@[???] */
      iVar2 = iVar2 + 1;
      KPlayer::SetTaskValue(pOwner,nTaskID,*piVar1,1);
      nTaskID = nTaskID + 1;
    } while (iVar2 != 6);
    i = i + 1;
    this = (KTaskTimerList *)(this->m_cTaskTimers + 1);
    local_34 = local_34 + 5;
  } while (i != 10);
  return;
}

// ============================================================================
// KTaskTimerList::GetTimerList
// Address : 0x08112b60  |  Size: 84 bytes
// Symbol  : _ZN14KTaskTimerList12GetTimerListERSt4listIiSaIiEE
// ============================================================================
/* DWARF original prototype: void GetTimerList(KTaskTimerList * this, list<int,std::allocator<int>_>
   * listTimers) */

void __thiscall
KTaskTimerList::GetTimerList(KTaskTimerList *this,list<int,std::allocator<int>_> *listTimers)

{
  _List_node_base *p_Var1;
  _Rb_tree_node_base *p_Var2;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                        */
  for (p_Var2 = (this->m_mapUsingTimers)._M_t._M_impl._M_header._M_left;
      p_Var2 != &(this->m_mapUsingTimers)._M_t._M_impl._M_header;
      p_Var2 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var2)) {
                    /* Unresolved local var: _List_node<int> * __tmp@[???]
                       Unresolved local var: _List_node<int> * __p@[???] */
    p_Var1 = operator_new(0xc);
    p_Var1[1]._M_next = (_List_node_base *)p_Var2[1]._M_parent;
    std::_List_node_base::hook(p_Var1);
                    /* Unresolved local var: void anon_var.dwarf_7b87da@[???] */
  }
  return;
}

// ============================================================================
// KTaskTimerList::HasTimer
// Address : 0x08113120  |  Size: 60 bytes
// Symbol  : _ZN14KTaskTimerList8HasTimerEi
// ============================================================================
/* DWARF original prototype: BOOL HasTimer(KTaskTimerList * this, int nTimerId) */

BOOL __thiscall KTaskTimerList::HasTimer(KTaskTimerList *this,int nTimerId)

{
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_c;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                        */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::find(&local_c,&(this->m_mapUsingTimers)._M_t,&nTimerId);
  return (uint)(&(this->m_mapUsingTimers)._M_t._M_impl._M_header != local_c._M_node);
}

// ============================================================================
// KTaskTimerList::IsTimerSuspending
// Address : 0x08113160  |  Size: 82 bytes
// Symbol  : _ZN14KTaskTimerList17IsTimerSuspendingEi
// ============================================================================
/* DWARF original prototype: BOOL IsTimerSuspending(KTaskTimerList * this, int nTimerId) */

BOOL __thiscall KTaskTimerList::IsTimerSuspending(KTaskTimerList *this,int nTimerId)

{
  BOOL BVar1;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_c;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                       Unresolved local var: int nIndex@[???] */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::find(&local_c,&(this->m_mapUsingTimers)._M_t,&nTimerId);
  BVar1 = 0;
  if (&(this->m_mapUsingTimers)._M_t._M_impl._M_header != local_c._M_node) {
    BVar1 = KTaskTimer::IsSuspending(this->m_cTaskTimers + (int)local_c._M_node[1]._M_parent);
  }
  return BVar1;
}

// ============================================================================
// KTaskTimerList::ResumeTimer
// Address : 0x081131c0  |  Size: 82 bytes
// Symbol  : _ZN14KTaskTimerList11ResumeTimerEi
// ============================================================================
/* DWARF original prototype: BOOL ResumeTimer(KTaskTimerList * this, int nTimerId) */

BOOL __thiscall KTaskTimerList::ResumeTimer(KTaskTimerList *this,int nTimerId)

{
  BOOL BVar1;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_c;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                       Unresolved local var: int nIndex@[???] */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::find(&local_c,&(this->m_mapUsingTimers)._M_t,&nTimerId);
  BVar1 = 0;
  if (&(this->m_mapUsingTimers)._M_t._M_impl._M_header != local_c._M_node) {
    BVar1 = KTaskTimer::Resume(this->m_cTaskTimers + (int)local_c._M_node[1]._M_parent);
  }
  return BVar1;
}

// ============================================================================
// KTaskTimerList::SuspendTimer
// Address : 0x08113220  |  Size: 82 bytes
// Symbol  : _ZN14KTaskTimerList12SuspendTimerEi
// ============================================================================
/* DWARF original prototype: BOOL SuspendTimer(KTaskTimerList * this, int nTimerId) */

BOOL __thiscall KTaskTimerList::SuspendTimer(KTaskTimerList *this,int nTimerId)

{
  BOOL BVar1;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_c;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                       Unresolved local var: int nIndex@[???] */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::find(&local_c,&(this->m_mapUsingTimers)._M_t,&nTimerId);
  BVar1 = 0;
  if (&(this->m_mapUsingTimers)._M_t._M_impl._M_header != local_c._M_node) {
    BVar1 = KTaskTimer::Suspend(this->m_cTaskTimers + (int)local_c._M_node[1]._M_parent);
  }
  return BVar1;
}

// ============================================================================
// KTaskTimerList::GetRestCount
// Address : 0x08113280  |  Size: 85 bytes
// Symbol  : _ZN14KTaskTimerList12GetRestCountEi
// ============================================================================
/* DWARF original prototype: int GetRestCount(KTaskTimerList * this, int nTimerId) */

int __thiscall KTaskTimerList::GetRestCount(KTaskTimerList *this,int nTimerId)

{
  int iVar1;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_c;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                       Unresolved local var: int nIndex@[???] */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::find(&local_c,&(this->m_mapUsingTimers)._M_t,&nTimerId);
  iVar1 = -1;
  if (&(this->m_mapUsingTimers)._M_t._M_impl._M_header != local_c._M_node) {
    iVar1 = KTaskTimer::GetRestCount(this->m_cTaskTimers + (int)local_c._M_node[1]._M_parent);
  }
  return iVar1;
}

// ============================================================================
// KTaskTimerList::GetRestTime
// Address : 0x081132e0  |  Size: 92 bytes
// Symbol  : _ZN14KTaskTimerList11GetRestTimeEii
// ============================================================================
/* DWARF original prototype: int GetRestTime(KTaskTimerList * this, int nTimerId, int nCurrent) */

int __thiscall KTaskTimerList::GetRestTime(KTaskTimerList *this,int nTimerId,int nCurrent)

{
  int iVar1;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_c;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                       Unresolved local var: int nIndex@[???] */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::find(&local_c,&(this->m_mapUsingTimers)._M_t,&nTimerId);
  iVar1 = -1;
  if (&(this->m_mapUsingTimers)._M_t._M_impl._M_header != local_c._M_node) {
    iVar1 = KTaskTimer::GetRestTime
                      (this->m_cTaskTimers + (int)local_c._M_node[1]._M_parent,nCurrent);
  }
  return iVar1;
}

// ============================================================================
// KTaskTimerList::CloseTimer
// Address : 0x08113340  |  Size: 156 bytes
// Symbol  : _ZN14KTaskTimerList10CloseTimerEi
// ============================================================================
/* DWARF original prototype: void CloseTimer(KTaskTimerList * this, int nTimerId) */

void __thiscall KTaskTimerList::CloseTimer(KTaskTimerList *this,int nTimerId)

{
  size_t *psVar1;
  _Rb_tree_node_base *p_Var2;
  void *pvVar3;
  pair<std::_Rb_tree_iterator<int>,bool> local_34;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_28 [4];
  int nIndex;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                        */
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::find(local_28,&(this->m_mapUsingTimers)._M_t,&nTimerId);
  p_Var2 = &(this->m_mapUsingTimers)._M_t._M_impl._M_header;
  if (p_Var2 != local_28[0]._M_node) {
                    /* Unresolved local var: KTaskTimer * pTimer@[???]
                       Unresolved local var: _Rb_tree_node<std::pair<const_int,_int>_> * __y@[???]
                        */
    nIndex = (int)local_28[0]._M_node[1]._M_parent;
    KTaskTimer::Close(this->m_cTaskTimers + nIndex);
    std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::insert_unique
              (&local_34,&(this->m_setFreeTimers)._M_t,&nIndex);
    pvVar3 = (void *)std::_Rb_tree_rebalance_for_erase(local_28[0]._M_node,p_Var2);
    operator_delete(pvVar3);
    psVar1 = &(this->m_mapUsingTimers)._M_t._M_impl._M_node_count;
    *psVar1 = *psVar1 - 1;
  }
  return;
}

// ============================================================================
// KTaskTimerList::CreateTimer
// Address : 0x081133e0  |  Size: 219 bytes
// Symbol  : _ZN14KTaskTimerList11CreateTimerEPK10TTaskTimer
// ============================================================================
/* DWARF original prototype: void CreateTimer(KTaskTimerList * this, TTaskTimer * pTimer) */

void __thiscall KTaskTimerList::CreateTimer(KTaskTimerList *this,TTaskTimer *pTimer)

{
  size_t *psVar1;
  _Rb_tree_node_base *p_Var2;
  _Rb_tree_node_base *p_Var3;
  void *pvVar4;
  int nIndex;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_28;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_24 [2];
  pair<const_int,int> local_1c;
  uint local_14;
  
                    /* Unresolved local var: _Rb_tree_const_iterator<int> it@[???] */
  p_Var2 = (this->m_setFreeTimers)._M_t._M_impl._M_header._M_left;
  p_Var3 = (_Rb_tree_node_base *)p_Var2[1]._M_color;
  KTaskTimer::Start(this->m_cTaskTimers + (int)p_Var3,pTimer);
                    /* Unresolved local var: _Rb_tree_node<int> * __y@[???] */
  pvVar4 = (void *)std::_Rb_tree_rebalance_for_erase
                             (p_Var2,&(this->m_setFreeTimers)._M_t._M_impl._M_header);
  operator_delete(pvVar4);
  psVar1 = &(this->m_setFreeTimers)._M_t._M_impl._M_node_count;
  *psVar1 = *psVar1 - 1;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
  local_14 = pTimer->nTimerId;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::lower_bound(local_24,&(this->m_mapUsingTimers)._M_t,(int *)&local_14);
  if ((&(this->m_mapUsingTimers)._M_t._M_impl._M_header == local_24[0]._M_node) ||
     ((int)local_14 < (int)local_24[0]._M_node[1]._M_color)) {
    local_1c.second = 0;
    local_1c.first = local_14;
    std::
    _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
    ::insert_unique(&local_28,&(this->m_mapUsingTimers)._M_t,local_24[0],&local_1c);
    local_28._M_node[1]._M_parent = p_Var3;
    return;
  }
  local_24[0]._M_node[1]._M_parent = p_Var3;
  return;
}

// ============================================================================
// KTaskTimerList::StartTimer
// Address : 0x081134c0  |  Size: 302 bytes
// Symbol  : _ZN14KTaskTimerList10StartTimerEiiii
// ============================================================================
/* DWARF original prototype: BOOL StartTimer(KTaskTimerList * this, int nTimerId, int nInterval, int
   nTime, int nMode) */

BOOL __thiscall
KTaskTimerList::StartTimer(KTaskTimerList *this,int nTimerId,int nInterval,int nTime,int nMode)

{
  int iVar1;
  BOOL BVar2;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_34 [4];
  TTaskTimer local_24;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                       Unresolved local var: TTaskTimer timer@[???] */
  iVar1 = nTime;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::find(local_34,&(this->m_mapUsingTimers)._M_t,&nTimerId);
  local_24.cOption.nTime = (int3)iVar1;
  if (&(this->m_mapUsingTimers)._M_t._M_impl._M_header == local_34[0]._M_node) {
    BVar2 = 0;
    if ((this->m_setFreeTimers)._M_t._M_impl._M_node_count != 0) {
      local_24.nLastTime = 0;
      local_24.nLastQuit = 0;
      local_24.nInterval = nInterval;
      local_24.cOption =
           (anon_struct_dwarf_46fc6e)
           (CONCAT13((undefined1)nMode,local_24.cOption.nTime) & 0xfffffff);
      local_24.nTimerId = nTimerId;
      CreateTimer(this,&local_24);
      BVar2 = 1;
    }
  }
  else {
    local_24.nLastTime = 0;
    local_24.nLastQuit = 0;
    local_24.nInterval = nInterval;
                    /* Unresolved local var: int nIndex@[???] */
    local_24.cOption =
         (anon_struct_dwarf_46fc6e)(CONCAT13((undefined1)nMode,local_24.cOption.nTime) & 0xfffffff);
    local_24.nTimerId = nTimerId;
    KTaskTimer::Start(this->m_cTaskTimers + (int)local_34[0]._M_node[1]._M_parent,&local_24);
    BVar2 = 1;
  }
  return BVar2;
}

// ============================================================================
// KTaskTimerList::Load
// Address : 0x08113650  |  Size: 469 bytes
// Symbol  : _ZN14KTaskTimerList4LoadEP7KPlayeri
// ============================================================================
/* DWARF original prototype: void Load(KTaskTimerList * this, KPlayer * pOwner, int nCurrent) */

void __thiscall KTaskTimerList::Load(KTaskTimerList *this,KPlayer *pOwner,int nCurrent)

{
  KTaskTimer *this_00;
  map<int,int,std::less<int>,std::allocator<std::pair<const_int,_int>_>_> *this_01;
  _Rb_tree_node_base *p_Var1;
  DWORD DVar2;
  BOOL BVar3;
  int nNo;
  int iVar4;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_5c;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_58;
  pair<std::_Rb_tree_iterator<int>,bool> local_54;
  _Rb_tree_iterator<std::pair<const_int,_int>_> local_48 [3];
  DWORD local_3c [5];
  pair<const_int,int> local_28;
  _Rb_tree_node_base *local_20;
  uint local_1c;
  uint local_18 [2];
  
  this_01 = &this->m_mapUsingTimers;
  std::
  _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
  ::_M_erase(&this_01->_M_t,
             (_Rb_tree_node<std::pair<const_int,_int>_> *)
             (this->m_mapUsingTimers)._M_t._M_impl._M_header._M_parent);
  p_Var1 = &(this->m_mapUsingTimers)._M_t._M_impl._M_header;
  (this->m_mapUsingTimers)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_mapUsingTimers)._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_mapUsingTimers)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
  (this->m_mapUsingTimers)._M_t._M_impl._M_node_count = 0;
  std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::_M_erase
            (&(this->m_setFreeTimers)._M_t,
             (_Rb_tree_node<int> *)(this->m_setFreeTimers)._M_t._M_impl._M_header._M_parent);
  p_Var1 = &(this->m_setFreeTimers)._M_t._M_impl._M_header;
  (this->m_setFreeTimers)._M_t._M_impl._M_header._M_left = p_Var1;
  (this->m_setFreeTimers)._M_t._M_impl._M_header._M_right = p_Var1;
  (this->m_setFreeTimers)._M_t._M_impl._M_node_count = 0;
  (this->m_setFreeTimers)._M_t._M_impl._M_header._M_parent = (_Rb_tree_node_base *)0x0;
                    /* Unresolved local var: int i@[???] */
  local_20 = (_Rb_tree_node_base *)0x0;
  p_Var1 = &(this->m_mapUsingTimers)._M_t._M_impl._M_header;
  do {
    iVar4 = 0;
    nNo = (int)local_20 * 5 + 0x64b;
    do {
                    /* Unresolved local var: int nIndex@[???]
                       Unresolved local var: int[5] nTaskVals@[???]
                       Unresolved local var: KTaskTimer * pTimer@[???]
                       Unresolved local var: int j@[???] */
      DVar2 = KPlayerTask::GetSaveVal(&pOwner->m_cTask,nNo);
      local_3c[iVar4] = DVar2;
      iVar4 = iVar4 + 1;
      nNo = nNo + 1;
    } while (iVar4 != 5);
    this_00 = this->m_cTaskTimers + (int)local_20;
    BVar3 = KTaskTimer::Load(this_00,(int *)local_3c,nCurrent);
    if (BVar3 == 0) {
LAB_0811376a:
      KTaskTimer::Close(this_00);
      std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::insert_unique
                (&local_54,&(this->m_setFreeTimers)._M_t,(int *)&local_20);
    }
    else {
      local_1c = (this_00->m_cTimer).nTimerId;
      std::
      _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
      ::find(local_48,&this_01->_M_t,(int *)&local_1c);
      if (p_Var1 != local_48[0]._M_node) goto LAB_0811376a;
      local_18[0] = (this_00->m_cTimer).nTimerId;
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> __i@[???]
                        */
      std::
      _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
      ::lower_bound(&local_5c,&this_01->_M_t,(int *)local_18);
      if ((p_Var1 == local_5c._M_node) || ((int)local_18[0] < (int)local_5c._M_node[1]._M_color)) {
        local_28.second = 0;
        local_28.first = local_18[0];
        std::
        _Rb_tree<int,std::pair<const_int,_int>,std::_Select1st<std::pair<const_int,_int>_>,std::less<int>,std::allocator<std::pair<const_int,_int>_>_>
        ::insert_unique(&local_58,&this_01->_M_t,local_5c,&local_28);
        local_58._M_node[1]._M_parent = local_20;
      }
      else {
        local_5c._M_node[1]._M_parent = local_20;
      }
    }
    local_20 = (_Rb_tree_node_base *)((int)&local_20->_M_color + 1);
    if (9 < (int)local_20) {
      return;
    }
  } while( true );
}

// ============================================================================
// KTaskTimerList::Activate
// Address : 0x081139d0  |  Size: 215 bytes
// Symbol  : _ZN14KTaskTimerList8ActivateEP7KPlayeri
// ============================================================================
/* DWARF original prototype: void Activate(KTaskTimerList * this, KPlayer * pOwner, int nCurrent) */

void __thiscall KTaskTimerList::Activate(KTaskTimerList *this,KPlayer *pOwner,int nCurrent)

{
  size_t *psVar1;
  _Rb_tree_node_base *p_Var2;
  KTaskTimer *this_00;
  BOOL BVar3;
  _Rb_tree_node_base *p_Var4;
  void *pvVar5;
  _Rb_tree_node_base *p_Var6;
  pair<std::_Rb_tree_iterator<int>,bool> local_2c [2];
  int nIndex;
  
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_> it@[???]
                        */
  if ((this->m_mapUsingTimers)._M_t._M_impl._M_node_count != 0) {
    p_Var6 = (this->m_mapUsingTimers)._M_t._M_impl._M_header._M_left;
    p_Var2 = &(this->m_mapUsingTimers)._M_t._M_impl._M_header;
LAB_08113a00:
    if (p_Var2 != p_Var6) {
      while( true ) {
                    /* Unresolved local var: KTaskTimer * pTimer@[???]
                       Unresolved local var: int nTimerId@[???] */
        nIndex = (int)p_Var6[1]._M_parent;
        this_00 = this->m_cTaskTimers + nIndex;
        if ((this_00->m_cTimer).nTimerId == 0) break;
        BVar3 = KTaskTimer::Activate(this_00,pOwner,nCurrent);
        if (BVar3 != 0) {
                    /* Unresolved local var: void anon_var.dwarf_7b9b4c@[???] */
          p_Var6 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var6);
          break;
        }
                    /* Unresolved local var: _Rb_tree_iterator<std::pair<const_int,_int>_>
                       itErase@[???]
                       Unresolved local var: _Rb_tree_node<std::pair<const_int,_int>_> * __y@[???]
                        */
        KTaskTimer::Close(this_00);
                    /* Unresolved local var: void anon_var.dwarf_7b9a85@[???] */
        p_Var4 = (_Rb_tree_node_base *)std::_Rb_tree_increment(p_Var6);
        pvVar5 = (void *)std::_Rb_tree_rebalance_for_erase(p_Var6,p_Var2);
        operator_delete(pvVar5);
        psVar1 = &(this->m_mapUsingTimers)._M_t._M_impl._M_node_count;
        *psVar1 = *psVar1 - 1;
        std::_Rb_tree<int,int,std::_Identity<int>,std::less<int>,std::allocator<int>_>::
        insert_unique(local_2c,&(this->m_setFreeTimers)._M_t,&nIndex);
        p_Var6 = p_Var4;
        if (p_Var2 == p_Var4) {
          return;
        }
      }
      goto LAB_08113a00;
    }
  }
  return;
}
