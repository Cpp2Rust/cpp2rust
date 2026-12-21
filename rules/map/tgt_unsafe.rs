// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::Instantiations;
use libcc2rs::unsafe_model::*;

fn t1<T1, T2>() -> Map<T1, (T1, T2)> {
    Map::new()
}

fn t4() -> usize {
    0_usize
}

fn t5<T1>() -> T1 {
    unimplemented!()
}

fn t6<T1, T2>() -> T2 {
    unimplemented!()
}

unsafe fn f1<T1: LessThanComparable + CopyConstructible, T2: DefaultConstructible>(
    a0: &mut Map<T1, (T1, T2)>,
    a1: T1,
) -> &mut T2 {
    &mut (*a0.subscript(&a1, || <T2>::default_constructed()))
}

fn f2<T1, T2>(a0: Map<T1, (T1, T2)>) -> usize {
    a0.len()
}

unsafe fn f3<T1: LessThanComparable, T2>(
    ret: *mut BidirectionalIterator<(T1, T2)>,
    a0: &mut Map<T1, (T1, T2)>,
    a1: ParameterObject<BidirectionalIterator<(T1, T2)>>,
) {
    ret.write(a0.erase(&*a1.as_ptr()))
}

fn f5<T1, T2>() -> Map<T1, (T1, T2)> {
    Map::new()
}

unsafe fn f6<T1: LessThanComparable + CopyConstructible, T2: CopyConstructible>(
    ret: *mut Map<T1, (T1, T2)>,
    a0: *const Map<T1, (T1, T2)>,
) {
    Constructor::construct(ret, ((&raw const *a0).bind_lvalue_const(),))
}

unsafe fn f7<T1: LessThanComparable, T2>(a0: &mut Map<T1, (T1, T2)>, a1: T1) -> *const T2 {
    &raw const (*a0.get(&a1).expect("out of range!")).1
}

unsafe fn f8<T1: LessThanComparable + MoveConstructible, T2: DefaultConstructible>(
    a0: &mut Map<T1, (T1, T2)>,
    a1: *mut T1,
) -> &mut T2 {
    &mut (*a0.subscript_move(a1, || <T2>::default_constructed()))
}

unsafe fn f9<T1, T2>(ret: *mut BidirectionalIterator<(T1, T2)>, a0: Map<T1, (T1, T2)>) {
    ret.write(a0.end())
}

unsafe fn f10<T1: LessThanComparable, T2>(
    ret: *mut BidirectionalIterator<(T1, T2)>,
    a0: &mut Map<T1, (T1, T2)>,
    a1: T1,
) {
    ret.write(a0.find(&a1))
}

unsafe fn f12<T1, T2>(ret: *mut BidirectionalIterator<(T1, T2)>, a0: &mut Map<T1, (T1, T2)>) {
    ret.write(a0.begin())
}

unsafe fn f14<T1, T2>(ret: *mut BidirectionalIterator<(T1, T2)>, a0: &mut Map<T1, (T1, T2)>) {
    ret.write(a0.end())
}

unsafe fn f15<T1: LessThanComparable, T2>(a0: &mut Map<T1, (T1, T2)>, a1: T1) -> *const T2 {
    &raw const (*a0.get(&a1).expect("out of range!")).1
}

unsafe fn f17<T1: LessThanComparable, T2>(
    ret: *mut BidirectionalIterator<(T1, T2)>,
    a0: Map<T1, (T1, T2)>,
    a1: T1,
) {
    ret.write(a0.find(&a1))
}

unsafe fn f24<T1, T2>(ret: *mut Map<T1, (T1, T2)>, a0: &mut Map<T1, (T1, T2)>) {
    Constructor::construct(ret, ((&raw mut *a0).bind_rvalue(),))
}

unsafe fn f25<'a, T1, T2>(
    a0: LvalueRef<Map<T1, (T1, T2)>>,
    a1: RvalueRef<Map<T1, (T1, T2)>>,
) -> &'a mut Map<T1, (T1, T2)>
where
    Map<T1, (T1, T2)>: MoveAssignable,
{
    &mut *MoveAssignable::move_assign(a0, a1).as_ptr()
}

unsafe fn f26<'a, T1: LessThanComparable + CopyConstructible, T2: CopyConstructible>(
    a0: &'a mut Map<T1, (T1, T2)>,
    a1: LvalueRef<Const<Map<T1, (T1, T2)>>>,
) -> &'a mut Map<T1, (T1, T2)> {
    CopyAssignable::copy_assign(LvalueRef::bind(&raw mut *a0), a1);
    a0
}

unsafe fn f27<T1: LessThanComparable, T2>(
    ret: *mut BidirectionalIterator<(T1, T2)>,
    a0: &mut Map<T1, (T1, T2)>,
    a1: ParameterObject<BidirectionalIterator<(T1, T2)>>,
) {
    ret.write(a0.erase(&*a1.as_ptr()))
}

fn f28<T1: LessThanComparable, T2>(a0: &mut Map<T1, (T1, T2)>, a1: T1) -> usize {
    a0.erase_key(&a1)
}

unsafe fn f29<T1, T2>(ret: *mut BidirectionalIterator<(T1, T2)>, a0: Map<T1, (T1, T2)>) {
    ret.write(a0.begin())
}

unsafe fn f67<
    T1: LessThanComparable + ZeroInitialization,
    T2: ZeroInitialization,
    T3,
    T4: Cpp17Allocator<ValueType = (T1, T2)> + ZeroInitialization,
    T5,
>(
    a0: &mut Map<T1, (T1, T2)>,
    a1: T5,
) -> (BidirectionalIterator<(T1, T2)>, bool)
where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, Instantiations>,
{
    a0.emplace(map_emplace_constructed::<(T1, T2), T4, Instantiations, _>(
        a1,
    ))
}

unsafe fn f68<
    T1: LessThanComparable + ZeroInitialization,
    T2: ZeroInitialization,
    T3,
    T4: Cpp17Allocator<ValueType = (T1, T2)> + ZeroInitialization,
    T5,
>(
    ret: *mut BidirectionalIterator<(T1, T2)>,
    a0: &mut Map<T1, (T1, T2)>,
    a1: ParameterObject<BidirectionalIterator<(T1, T2)>>,
    a2: T5,
) where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, Instantiations>,
{
    let _ = a1;
    ret.write(
        a0.emplace(map_emplace_constructed::<(T1, T2), T4, Instantiations, _>(
            a2,
        ))
        .0,
    )
}

unsafe fn f73<
    T1: LessThanComparable,
    T2: Cpp17EmplaceConstructible<T4, T5, Instantiations> + ZeroInitialization,
    T3,
    T4: ZeroInitialization,
    T5,
>(
    a0: &mut Map<T1, (T1, T2)>,
    a1: T1,
    a2: T5,
) -> (BidirectionalIterator<(T1, T2)>, bool) {
    let __args = a2;
    a0.try_emplace(a1, || {
        map_emplace_constructed::<T2, T4, Instantiations, _>(__args)
    })
}
