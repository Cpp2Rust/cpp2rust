// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1: DefaultConstructible, const T2: usize>() -> [T1; T2] {
    std::array::from_fn::<_, T2, _>(|_| <T1>::default_constructed())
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

fn t6<T2>() -> T2 {
    unimplemented!()
}

fn f1<T1, const T2: usize>(a0: &[T1; T2]) -> *const T1 {
    a0.as_ptr()
}

fn f2<T1, const T2: usize>(a0: &[T1; T2]) -> usize {
    T2
}

fn f3<T1, const T2: usize>(a0: &mut [T1; T2]) -> *mut T1 {
    a0.as_mut_ptr()
}

unsafe fn f4<T1: MoveConstructible, const T2: usize>(ret: *mut [T1; T2], a0: &mut [T1; T2]) {
    for __i in 0..T2 {
        Constructor::construct(&raw mut (*ret)[__i], ((&raw mut a0[__i]).bind_rvalue(),));
    }
}

unsafe fn f5<'a, T1: MoveAssignable, const T2: usize>(
    a0: &'a mut [T1; T2],
    a1: &mut [T1; T2],
) -> &'a mut [T1; T2] {
    for __i in 0..T2 {
        assign!(a0[__i] = RvalueRef(a1[__i]));
    }
    a0
}

unsafe fn f6<T1: CopyConstructible, const T2: usize>(ret: *mut [T1; T2], a0: *const [T1; T2]) {
    Constructor::construct(ret, ((&raw const *a0).bind_lvalue_const(),))
}

unsafe fn f7<'a, T1: CopyAssignable, const T2: usize>(
    a0: &'a mut [T1; T2],
    a1: &[T1; T2],
) -> &'a mut [T1; T2] {
    for __i in 0..T2 {
        assign!(a0[__i] = a1[__i]);
    }
    a0
}

fn f8<T1, const T2: usize>(a0: [T1; T2]) -> [T1; T2] {
    a0
}

fn f9<const T1: usize, T2, const T3: usize>(a0: &mut [T2; T3]) -> &mut T2 {
    &mut a0[T1]
}

fn f10<const T1: usize, T2, const T3: usize>(a0: &[T2; T3]) -> &T2 {
    &a0[T1]
}

fn f11<const T1: usize, T2, const T3: usize>(a0: &mut [T2; T3]) -> &mut T2 {
    &mut a0[T1]
}

fn f12<const T1: usize, T2, const T3: usize>(a0: &[T2; T3]) -> &T2 {
    &a0[T1]
}

unsafe fn f13<T1: Cpp17EqualityComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

unsafe fn f14<T1: Cpp17EqualityComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

unsafe fn f15<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

unsafe fn f16<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool {
    LessThanComparable::is_less(a1, a0)
}

unsafe fn f17<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool {
    !LessThanComparable::is_less(a1, a0)
}

unsafe fn f18<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool {
    !LessThanComparable::is_less(a0, a1)
}

unsafe fn f20<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lt(array_three_way(a0, a1))
}

unsafe fn f21<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gt(array_three_way(a0, a1))
}

unsafe fn f22<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lteq(array_three_way(a0, a1))
}

unsafe fn f23<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gteq(array_three_way(a0, a1))
}

unsafe fn f24<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<[T1; T2]>>,
    a1: LvalueRef<Const<[T1; T2]>>,
) -> SynthThreeWayResult<T1>
where
    T1::Type: SynthThreeWay<T1>,
{
    array_three_way(a0, a1)
}
