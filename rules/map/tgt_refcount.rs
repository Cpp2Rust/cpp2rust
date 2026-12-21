// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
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

fn f2<T1: ByteRepr, T2>(a0: Map<T1, (Value<T1>, Value<T2>)>) -> usize {
    a0.len()
}

fn f3<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: ParameterObject<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
) {
    ret.write(a1.as_pointer().with(|__it| Map::erase(a0, __it)))
}

fn f5<T1: ByteRepr, T2>() -> Map<T1, (Value<T1>, Value<T2>)> {
    Map::new()
}

fn f6<
    T1: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    T2: CopyConstructible + ZeroInitialization + ByteRepr,
>(
    ret: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    Constructor::construct(ret, (a0.bind_lvalue_const(),))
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
    a0: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
) -> Map<T1, (Value<T1>, Value<T2>)> {
    a0.with_mut(|__m: &mut Map<T1, (Value<T1>, Value<T2>)>| std::mem::take(__m))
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

fn f67<
    T1: LessThanComparable + ZeroInitialization + ByteRepr,
    T2: ZeroInitialization + ByteRepr,
    T3,
    T4: Cpp17Allocator<ValueType = (Value<T1>, Value<T2>)> + ZeroInitialization,
    T5,
>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: T5,
) -> (
    Value<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    Value<bool>,
)
where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker>,
{
    let __entry = map_emplace_constructed::<(Value<T1>, Value<T2>), T4, OrphanRuleMarker, _>(a1);
    let (__it, __inserted) = Map::emplace(a0.as_pointer(), &__entry.0.as_pointer(), || __entry);
    (
        Rc::new(RefCell::new(__it)),
        Rc::new(RefCell::new(__inserted)),
    )
}

fn f68<
    T1: LessThanComparable + ZeroInitialization + ByteRepr,
    T2: ZeroInitialization + ByteRepr,
    T3,
    T4: Cpp17Allocator<ValueType = (Value<T1>, Value<T2>)> + ZeroInitialization,
    T5,
>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: ParameterObject<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a2: T5,
) where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker>,
{
    let _ = a1;
    let __entry = map_emplace_constructed::<(Value<T1>, Value<T2>), T4, OrphanRuleMarker, _>(a2);
    ret.write(Map::emplace(a0.as_pointer(), &__entry.0.as_pointer(), || __entry).0)
}

fn f73<
    T1: LessThanComparable + ZeroInitialization + CopyConstructible + ByteRepr,
    T2: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker> + ZeroInitialization,
    T3,
    T4: ZeroInitialization + ByteRepr,
    T5,
>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: Ptr<T1>,
    a2: T5,
) -> (
    Value<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    Value<bool>,
) {
    let __args = a2;
    let (__it, __inserted) = Map::emplace(a0.as_pointer(), &a1, || {
        (
            Rc::new(RefCell::new(copy_constructed(a1.clone()))),
            Rc::new(RefCell::new(map_emplace_constructed::<
                T2,
                T4,
                OrphanRuleMarker,
                _,
            >(__args))),
        )
    });
    (
        Rc::new(RefCell::new(__it)),
        Rc::new(RefCell::new(__inserted)),
    )
}
