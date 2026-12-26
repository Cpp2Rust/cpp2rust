// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t4<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t5<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1>(a0: &mut Vec<T1>) -> &mut T1 {
    let __n = a0.len() - 1;
    &mut a0[__n]
}

fn f2<T1>(a0: &mut Vec<T1>) -> &mut T1 {
    &mut a0[0]
}

fn f8<T1: ByteRepr>(ret: Ptr<Vec<T1>>, a0: Ptr<Vec<T1>>)
where
    Vec<T1>: CopyConstructible,
{
    Constructor::construct(ret, (a0.bind_lvalue_const(),))
}

fn f10<T1: ByteRepr>(a0: &mut Vec<T1>, a1: Ptr<Vec<T1>>) -> &mut Vec<T1>
where
    Vec<T1>: CopyConstructible + ZeroInitialization,
{
    *a0 = copy_constructed(a1);
    a0
}

fn f11<T1: ByteRepr>(a0: LvalueRef<Vec<T1>>, a1: RvalueRef<Vec<T1>>) -> Ptr<Vec<T1>>
where
    Vec<T1>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1).as_pointer()
}

fn f12<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker> + ZeroInitialization,
    T2: ZeroInitialization + ByteRepr,
    T3,
>(
    a0: LvalueRef<Vec<T1>>,
    a1: T3,
) -> Ptr<T1> {
    deque_emplace_back::<T1, T2, _, _>(a0, a1)
}

fn f15<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker> + ZeroInitialization,
    T2: ZeroInitialization + ByteRepr,
    T3,
>(
    a0: LvalueRef<Vec<T1>>,
    a1: T3,
) {
    deque_emplace_back::<T1, T2, _, _>(a0, a1);
}

fn f4<T1: MoveConstructible + ZeroInitialization>(a0: &mut Vec<T1>, a1: Ptr<T1>) {
    a0.push(move_constructed(&a1))
}

fn f9<T1: ByteRepr>(ret: Ptr<Vec<T1>>, a0: Ptr<Vec<T1>>)
where
    Vec<T1>: MoveConstructible,
{
    Constructor::construct(ret, (a0.bind_rvalue(),))
}

fn f14<T1: ByteRepr>(ret: Ptr<Vec<T1>>) {
    ret.write(Vec::new())
}
