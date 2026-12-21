// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t1<T1>() -> Option<Value<T1>> {
    None
}

fn t2<T1>() -> Option<Value<Box<[T1]>>> {
    None
}

fn t3<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t4<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1: CppArray<T2>, T2: DefaultConstructible + ZeroInitialization>(
    a0: usize,
) -> Option<Value<Box<[T2]>>> {
    Some(Rc::new(RefCell::new(
        (0..a0)
            .map(|_| <T2>::default_constructed())
            .collect::<Box<[_]>>(),
    )))
}

fn f2<T1: ByteRepr>(a0: Option<Value<T1>>) -> Ptr<T1> {
    a0.as_pointer()
}

fn f3<T1: ByteRepr>(a0: Ptr<T1>) -> Option<Value<T1>> {
    a0.to_owned_opt()
}

fn f4<T1: ByteRepr>(a0: Ptr<T1>) -> Option<Value<Box<[T1]>>> {
    a0.to_owned_opt()
}

fn f5<T1: ByteRepr>(a0: Ptr<Option<Value<T1>>>, a1: Ptr<T1>) {
    a0.write(a1.to_owned_opt())
}

fn f6<T1: ByteRepr>(a0: Ptr<Option<Value<Box<[T1]>>>>, a1: Ptr<T1>) {
    a0.write(a1.to_owned_opt())
}

fn f7<T1: ByteRepr>(a0: Option<Value<Box<[T1]>>>) -> Ptr<T1> {
    a0.decay()
}

fn f8<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization, T2>(
    a0: T2,
) -> Option<Value<T1>> {
    let __value: Value<T1> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    <T1 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(__value.as_pointer(), a0);
    Some(__value)
}

fn f9<T1: ByteRepr>(a0: Ptr<Option<Value<Box<[T1]>>>>) {
    a0.write(None)
}

fn f16<T1: ByteRepr>(a0: Ptr<Option<Value<T1>>>) {
    a0.write(None)
}

fn f10<T1>() -> Option<Value<T1>> {
    None
}

fn f11<T1>() -> Option<Value<Box<[T1]>>> {
    None
}

fn f12<T1>(a0: &mut Option<Value<T1>>) -> Option<Value<T1>> {
    a0.take()
}

fn f13<T1>(a0: &mut Option<Value<Box<[T1]>>>) -> Option<Value<Box<[T1]>>> {
    a0.take()
}

fn f14<'a, T1>(
    a0: &'a mut Option<Value<T1>>,
    a1: &mut Option<Value<T1>>,
) -> &'a mut Option<Value<T1>> {
    *a0 = a1.take();
    a0
}

fn f15<'a, T1>(
    a0: &'a mut Option<Value<Box<[T1]>>>,
    a1: &mut Option<Value<Box<[T1]>>>,
) -> &'a mut Option<Value<Box<[T1]>>> {
    *a0 = a1.take();
    a0
}

fn f17<T1: ByteRepr>(a0: Option<Value<T1>>) -> Ptr<T1> {
    a0.as_pointer()
}

fn f18<T1: ByteRepr>(a0: Option<Value<T1>>) -> Ptr<T1> {
    a0.as_pointer()
}

fn f19<T1: ByteRepr>(a0: Option<Value<Box<[T1]>>>, a1: usize) -> Ptr<T1> {
    a0.decay().offset(a1)
}

fn f20<T1>(a0: Option<Value<T1>>) -> bool {
    a0.is_none()
}

fn f21<T1>(a0: Option<Value<T1>>) -> bool {
    a0.is_some()
}
