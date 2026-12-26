// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

// TODO: it should be VecDeque, but we don't have the neccessary infrastructure in Ptr<> to
// make this work.
fn t1<T1>() -> Vec<T1> {
    Default::default()
}

fn t2() -> usize {
    0_usize
}

fn t3<T1>() -> T1 {
    unimplemented!()
}

fn t4<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t5<T1>() -> *const T1 {
    ::std::ptr::null()
}

fn f1<T1>(a0: &mut Vec<T1>) -> LvalueRef<T1> {
    let __n = a0.len() - 1;
    (&mut a0[__n]).bind_lvalue()
}

fn f2<T1>(a0: &mut Vec<T1>) -> LvalueRef<T1> {
    (&mut a0[0]).bind_lvalue()
}

fn f3<T1>(a0: Vec<T1>) -> bool {
    a0.is_empty()
}

unsafe fn f4<T1: MoveConstructible>(a0: &mut Vec<T1>, a1: &mut T1) {
    a0.push(move_constructed(&mut *a1))
}

fn f5<T1>(a0: &mut Vec<T1>) -> T1 {
    a0.remove(0)
}

fn f7<T1>(a0: &mut Vec<T1>, a1: T1) {
    a0.push(a1)
}

unsafe fn f8<T1: CopyConstructible>(ret: *mut Vec<T1>, a0: *const Vec<T1>) {
    Constructor::construct(ret, ((&raw const *a0).bind_lvalue_const(),))
}

unsafe fn f9<T1>(ret: *mut Vec<T1>, a0: &mut Vec<T1>) {
    Constructor::construct(ret, ((&raw mut *a0).bind_rvalue(),))
}

unsafe fn f10<T1: CopyConstructible>(
    a0: &mut Vec<T1>,
    a1: LvalueRef<Const<Vec<T1>>>,
) -> LvalueRef<Vec<T1>> {
    CopyAssignable::copy_assign(LvalueRef::bind(&raw mut *a0), a1)
}

unsafe fn f11<T1>(a0: LvalueRef<Vec<T1>>, a1: RvalueRef<Vec<T1>>) -> LvalueRef<Vec<T1>>
where
    Vec<T1>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1)
}

unsafe fn f12<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker> + ZeroInitialization,
    T2: ZeroInitialization,
    T3,
>(
    a0: &mut Vec<T1>,
    a1: T3,
) -> LvalueRef<T1> {
    deque_emplace_back::<T1, T2, _, _>(a0.as_mut(), a1).bind_lvalue()
}

unsafe fn f15<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker> + ZeroInitialization,
    T2: ZeroInitialization,
    T3,
>(
    a0: &mut Vec<T1>,
    a1: T3,
) {
    deque_emplace_back::<T1, T2, _, _>(a0.as_mut(), a1);
}

fn f14<T1>() -> Vec<T1> {
    Vec::new()
}
