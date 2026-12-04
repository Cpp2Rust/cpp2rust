// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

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

fn f5<T1: CppIterator<T2>, T2>(a0: T1) -> Ptr<T2> {
    a0.iter_deref()
}

fn f6<T1: CppIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_inc();
    a0
}

fn f7<T1: CppIterator<T2>, T2>(a0: &mut T1) -> T1 {
    a0.iter_post_inc()
}

fn f8<T1: CppInputIterator<T2>, T2>(a0: T1) -> Ptr<T2> {
    a0.iter_deref()
}

fn f9<T1: CppInputIterator<T2>, T2>(a0: Ptr<T1>, a1: Ptr<T1>) -> bool {
    ConvertibleTo::<bool>::convert_value(WeaklyEqualityComparableWith::equal(
        LvalueRef::<Const<T1>>::bind(a0),
        LvalueRef::<Const<T1>>::bind(a1),
    ))
}

fn f10<T1: CppInputIterator<T2>, T2>(a0: Ptr<T1>, a1: Ptr<T1>) -> bool {
    ConvertibleTo::<bool>::convert_value(WeaklyEqualityComparableWith::not_equal(
        LvalueRef::<Const<T1>>::bind(a0),
        LvalueRef::<Const<T1>>::bind(a1),
    ))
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

fn f19<T1: CppRandomAccessIterator<T2>, T2>(a0: T1, a1: isize) -> Ptr<T2> {
    a0.iter_at(a1)
}

fn f20<T1: CppRandomAccessIterator<T2>, T2>(a0: Ptr<T1>, a1: Ptr<T1>) -> bool {
    ConvertibleTo::<bool>::convert_value(PartiallyOrderedWith::less(
        LvalueRef::<Const<T1>>::bind(a0),
        LvalueRef::<Const<T1>>::bind(a1),
    ))
}

fn f21<T1: CppRandomAccessIterator<T2>, T2>(a0: Ptr<T1>, a1: Ptr<T1>) -> bool {
    ConvertibleTo::<bool>::convert_value(PartiallyOrderedWith::greater(
        LvalueRef::<Const<T1>>::bind(a0),
        LvalueRef::<Const<T1>>::bind(a1),
    ))
}

fn f22<T1: CppRandomAccessIterator<T2>, T2>(a0: Ptr<T1>, a1: Ptr<T1>) -> bool {
    ConvertibleTo::<bool>::convert_value(PartiallyOrderedWith::less_equal(
        LvalueRef::<Const<T1>>::bind(a0),
        LvalueRef::<Const<T1>>::bind(a1),
    ))
}

fn f23<T1: CppRandomAccessIterator<T2>, T2>(a0: Ptr<T1>, a1: Ptr<T1>) -> bool {
    ConvertibleTo::<bool>::convert_value(PartiallyOrderedWith::greater_equal(
        LvalueRef::<Const<T1>>::bind(a0),
        LvalueRef::<Const<T1>>::bind(a1),
    ))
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

fn f27<
    T1: CppInputIterator<T3> + WeaklyEqualityComparableWith<T2>,
    T2: CppInputIterator<T3> + WeaklyEqualityComparableWith<T1>,
    T3,
>(
    a0: Ptr<T1>,
    a1: Ptr<T2>,
) -> bool {
    ConvertibleTo::<bool>::convert_value(WeaklyEqualityComparableWith::equal(
        LvalueRef::<Const<T1>>::bind(a0),
        LvalueRef::<Const<T2>>::bind(a1),
    ))
}
