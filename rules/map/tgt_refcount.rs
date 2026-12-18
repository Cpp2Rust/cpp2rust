// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t1<T1: ByteRepr, T2>() -> Map<T1, (Value<T1>, Value<T2>)> {
    Map::new()
}

fn f1<
    T1: LessThanComparable + ZeroInitialization + CopyConstructible + ByteRepr,
    T2: DefaultConstructible + ZeroInitialization + ByteRepr,
>(
    a0: &mut Map<T1, (Value<T1>, Value<T2>)>,
    a1: Ptr<T1>,
) -> Ptr<T2> {
    a0.subscript(a1, || <T2>::default_constructed())
}

fn f2<T1: ByteRepr, T2>(ret: Ptr<usize>, a0: Map<T1, (Value<T1>, Value<T2>)>) {
    ret.write(a0.len())
}

fn f3<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: ParameterObject<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
) {
    ret.write(a1.as_pointer().with(|__it| Map::erase(a0, __it)))
}

fn f5<T1: ByteRepr, T2: ByteRepr>(ret: Ptr<Map<T1, (Value<T1>, Value<T2>)>>) {
    ret.write(Map::new())
}

fn f6<
    T1: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    T2: CopyConstructible + ZeroInitialization + ByteRepr,
>(
    ret: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    CopyConstructible::copy_constructor(ret, a0.bind_lvalue_const())
}

fn f7<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: &mut Map<T1, (Value<T1>, Value<T2>)>,
    a1: Ptr<T1>,
) -> Ptr<T2> {
    a0.get(&a1).expect("out of range!").borrow().1.as_pointer()
}

fn f8<
    T1: LessThanComparable + MoveConstructible + ZeroInitialization + ByteRepr,
    T2: DefaultConstructible + ZeroInitialization + ByteRepr,
>(
    a0: &mut Map<T1, (Value<T1>, Value<T2>)>,
    a1: Ptr<T1>,
) -> Ptr<T2> {
    a0.subscript_move(a1, || <T2>::default_constructed())
}

fn f9<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    ret.write(a0.with(|__m: &Map<T1, (Value<T1>, Value<T2>)>| __m.end()))
}

fn f10<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: Ptr<T1>,
) {
    ret.write(a0.with(|__m: &Map<T1, (Value<T1>, Value<T2>)>| __m.find(&a1)))
}

fn f12<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    ret.write(a0.with(|__m: &Map<T1, (Value<T1>, Value<T2>)>| __m.begin()))
}

fn f14<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    ret.write(a0.with(|__m: &Map<T1, (Value<T1>, Value<T2>)>| __m.end()))
}

fn f15<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: &mut Map<T1, (Value<T1>, Value<T2>)>,
    a1: Ptr<T1>,
) -> Ptr<T2> {
    a0.get(&a1).expect("out of range!").borrow().1.as_pointer()
}

fn f17<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: Ptr<T1>,
) {
    ret.write(a0.with(|__m: &Map<T1, (Value<T1>, Value<T2>)>| __m.find(&a1)))
}

fn f24<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    ret.write(a0.with_mut(|__m: &mut Map<T1, (Value<T1>, Value<T2>)>| std::mem::take(__m)))
}

fn f25<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: RvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
) -> Ptr<Map<T1, (Value<T1>, Value<T2>)>>
where
    Map<T1, (Value<T1>, Value<T2>)>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1).as_pointer()
}

fn f26<
    T1: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    T2: CopyConstructible + ZeroInitialization + ByteRepr,
>(
    a0: &mut Map<T1, (Value<T1>, Value<T2>)>,
    a1: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) -> &mut Map<T1, (Value<T1>, Value<T2>)> {
    *a0 = copy_constructed(a1);
    a0
}

fn f27<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: ParameterObject<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
) {
    ret.write(a1.as_pointer().with(|__it| Map::erase(a0, __it)))
}

fn f28<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: Ptr<T1>,
) -> usize {
    Map::erase_key(a0, &a1)
}

fn f29<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    ret.write(a0.with(|__m: &Map<T1, (Value<T1>, Value<T2>)>| __m.begin()))
}

fn f67<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<(
        Value<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
        Value<bool>,
    )>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    init: cpp_type!(
        "typename std::map<T1, T2, T3, T4>::value_type",
        (Value<T1>, Value<T2>)
    ),
) {
    let (__it, __inserted) = Map::emplace(a0.as_pointer(), &init.0.as_pointer(), || init);
    ret.write((
        Rc::new(RefCell::new(__it)),
        Rc::new(RefCell::new(__inserted)),
    ))
}

fn f68<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: ParameterObject<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    init: cpp_type!(
        "typename std::map<T1, T2, T3, T4>::value_type",
        (Value<T1>, Value<T2>)
    ),
) {
    let _ = a1;
    ret.write(Map::emplace(a0.as_pointer(), &init.0.as_pointer(), || init).0)
}

fn f73<T1: LessThanComparable + ZeroInitialization + CopyConstructible + ByteRepr, T2: ByteRepr>(
    ret: Ptr<(
        Value<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
        Value<bool>,
    )>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: Ptr<T1>,
    init: T2,
) {
    let (__it, __inserted) = Map::emplace(a0.as_pointer(), &a1, || {
        (
            Rc::new(RefCell::new(copy_constructed(a1.clone()))),
            Rc::new(RefCell::new(init)),
        )
    });
    ret.write((
        Rc::new(RefCell::new(__it)),
        Rc::new(RefCell::new(__inserted)),
    ))
}
