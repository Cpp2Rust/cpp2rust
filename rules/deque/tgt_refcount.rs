// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t4<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t5<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1: ByteRepr>(a0: Ptr<Vec<T1>>) -> LvalueRef<T1> {
    let __n = a0.with(|__v| __v.len()) - 1;
    a0.decay().offset(__n).bind_lvalue()
}

fn f2<T1: ByteRepr>(a0: Ptr<Vec<T1>>) -> LvalueRef<T1> {
    a0.decay().bind_lvalue()
}

fn f8<T1: ByteRepr>(ret: Ptr<Vec<T1>>, a0: Ptr<Vec<T1>>)
where
    Vec<T1>: CopyConstructible,
{
    CopyConstructible::copy_constructor(ret, a0.bind_lvalue_const())
}

fn f10<T1: ByteRepr>(a0: Ptr<Vec<T1>>, a1: Ptr<Vec<T1>>) -> LvalueRef<Vec<T1>>
where
    Vec<T1>: CopyConstructible + ZeroInitialization,
{
    a0.write(copy_constructed(a1));
    a0.bind_lvalue()
}

fn f11<T1: ByteRepr>(a0: LvalueRef<Vec<T1>>, a1: RvalueRef<Vec<T1>>) -> LvalueRef<Vec<T1>>
where
    Vec<T1>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1)
}

fn f12<T1: ByteRepr>(a0: Ptr<Vec<T1>>, init: T1) -> LvalueRef<T1> {
    let __init: T1 = init;
    a0.with_mut(|__v| __v.push(__init));
    let __n = a0.with(|__v| __v.len()) - 1;
    a0.decay().offset(__n).bind_lvalue()
}

fn f4<T1: MoveConstructible + ZeroInitialization>(a0: &mut Vec<T1>, a1: Ptr<T1>) {
    a0.push(move_constructed(&a1))
}

fn f9<T1: ByteRepr>(ret: Ptr<Vec<T1>>, a0: Ptr<Vec<T1>>)
where
    Vec<T1>: MoveConstructible,
{
    MoveConstructible::move_constructor(ret, a0.bind_rvalue())
}
