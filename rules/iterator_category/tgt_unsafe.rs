// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1>() -> InputIterator<T1> {
    InputIterator::uninitialized()
}

fn t2<T1>() -> OutputIterator<T1> {
    OutputIterator::uninitialized()
}

fn t3<T1>() -> ForwardIterator<T1> {
    ForwardIterator::uninitialized()
}

fn t4<T1>() -> BidirectionalIterator<T1> {
    BidirectionalIterator::default()
}

fn t5<T1>() -> RandomAccessIterator<T1> {
    RandomAccessIterator::default()
}

fn f1<T1: CppIterator<T2>, T2>(a0: T1) -> T1 {
    (a0).clone()
}

fn f2<T1: CppIterator<T2>, T2>(a0: T1) -> T1 {
    a0
}

fn f3<T1: CppIterator<T2>, T2>(a0: &mut T1, a1: T1) -> &mut T1 {
    *a0 = a1;
    a0
}

fn f4<T1: CppIterator<T2>, T2>(a0: &mut T1, a1: T1) -> &mut T1 {
    *a0 = a1;
    a0
}

fn f5<T1: CppIterator<T2>, T2>(a0: T1) -> *mut T2 {
    a0.iter_deref()
}

fn f6<T1: CppIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_inc();
    a0
}

fn f7<T1: CppIterator<T2>, T2>(a0: &mut T1) -> T1 {
    a0.iter_post_inc()
}

fn f8<T1: CppInputIterator<T2>, T2>(a0: T1) -> *mut T2 {
    a0.iter_deref()
}

unsafe fn f9<T1: CppInputIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

unsafe fn f10<T1: CppInputIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

fn f11<T1: CppBidirectionalIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_dec();
    a0
}

fn f12<T1: CppBidirectionalIterator<T2>, T2>(a0: &mut T1) -> T1 {
    a0.iter_post_dec()
}

fn f13<T1: CppRandomAccessIterator<T2>, T2>(a0: &mut T1, a1: isize) -> &mut T1 {
    a0.iter_add_assign(a1);
    a0
}

fn f14<T1: CppRandomAccessIterator<T2>, T2>(a0: &mut T1, a1: isize) -> &mut T1 {
    a0.iter_add_assign(-a1);
    a0
}

fn f15<T1: CppRandomAccessIterator<T2>, T2>(a0: T1, a1: isize) -> T1 {
    a0.iter_add(a1)
}

fn f16<T1: CppRandomAccessIterator<T2>, T2>(a0: isize, a1: T1) -> T1 {
    a1.iter_add(a0)
}

fn f17<T1: CppRandomAccessIterator<T2>, T2>(a0: T1, a1: isize) -> T1 {
    a0.iter_add(-a1)
}

fn f18<T1: CppRandomAccessIterator<T2>, T2>(a0: T1, a1: T1) -> isize {
    a0.iter_distance(&a1)
}

fn f19<T1: CppRandomAccessIterator<T2>, T2>(a0: T1, a1: isize) -> *mut T2 {
    a0.iter_at(a1)
}

unsafe fn f20<T1: CppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

unsafe fn f21<T1: CppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    GreaterThanComparable::is_greater(a0, a1)
}

unsafe fn f22<T1: CppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    LessEqualComparable::is_less_equal(a0, a1)
}

unsafe fn f23<T1: CppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    GreaterEqualComparable::is_greater_equal(a0, a1)
}

fn f24<T1: From<T2>, T2>(a0: T2) -> T1 {
    <T1>::from(a0)
}

fn f25<T1: CppIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_inc();
    a0
}

fn f26<T1: CppBidirectionalIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_dec();
    a0
}

unsafe fn f27<
    T1: CppInputIterator<T3> + Cpp17EqualityComparable<T2>,
    T2: CppInputIterator<T3>,
    T3,
>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T2>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}
