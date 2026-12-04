// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1>() -> UnsafeInputIterator<T1> {
    UnsafeInputIterator::uninitialized()
}

fn t2<T1>() -> UnsafeOutputIterator<T1> {
    UnsafeOutputIterator::uninitialized()
}

fn t3<T1>() -> UnsafeForwardIterator<T1> {
    UnsafeForwardIterator::uninitialized()
}

fn t4<T1>() -> UnsafeBidirectionalIterator<T1> {
    UnsafeBidirectionalIterator::default()
}

fn t5<T1>() -> UnsafeRandomAccessIterator<T1> {
    UnsafeRandomAccessIterator::default()
}

fn f1<T1: UnsafeCppIterator<T2>, T2>(a0: T1) -> T1 {
    (a0).clone()
}

fn f2<T1: UnsafeCppIterator<T2>, T2>(a0: T1) -> T1 {
    a0
}

fn f3<T1: UnsafeCppIterator<T2>, T2>(a0: &mut T1, a1: T1) -> &mut T1 {
    *a0 = a1;
    a0
}

fn f4<T1: UnsafeCppIterator<T2>, T2>(a0: &mut T1, a1: T1) -> &mut T1 {
    *a0 = a1;
    a0
}

fn f5<T1: UnsafeCppIterator<T2>, T2>(a0: T1) -> *mut T2 {
    a0.iter_deref()
}

fn f6<T1: UnsafeCppIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_inc();
    a0
}

fn f7<T1: UnsafeCppIterator<T2>, T2>(a0: &mut T1) -> T1 {
    a0.iter_post_inc()
}

fn f8<T1: UnsafeCppInputIterator<T2>, T2>(a0: T1) -> *mut T2 {
    a0.iter_deref()
}

unsafe fn f9<T1: UnsafeCppInputIterator<T2>, T2>(a0: T1, a1: T1) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::equal(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
    ))
}

unsafe fn f10<T1: UnsafeCppInputIterator<T2>, T2>(a0: T1, a1: T1) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::not_equal(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
    ))
}

fn f11<T1: UnsafeCppBidirectionalIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_dec();
    a0
}

fn f12<T1: UnsafeCppBidirectionalIterator<T2>, T2>(a0: &mut T1) -> T1 {
    a0.iter_post_dec()
}

fn f13<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: &mut T1, a1: isize) -> &mut T1 {
    a0.iter_add_assign(a1);
    a0
}

fn f14<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: &mut T1, a1: isize) -> &mut T1 {
    a0.iter_add_assign(-a1);
    a0
}

fn f15<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: T1, a1: isize) -> T1 {
    a0.iter_add(a1)
}

fn f16<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: isize, a1: T1) -> T1 {
    a1.iter_add(a0)
}

fn f17<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: T1, a1: isize) -> T1 {
    a0.iter_add(-a1)
}

fn f18<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: T1, a1: T1) -> isize {
    a0.iter_distance(&a1)
}

fn f19<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: T1, a1: isize) -> *mut T2 {
    a0.iter_at(a1)
}

unsafe fn f20<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: T1, a1: T1) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(PartiallyOrderedWithUnsafe::less(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
    ))
}

unsafe fn f21<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: T1, a1: T1) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(PartiallyOrderedWithUnsafe::greater(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
    ))
}

unsafe fn f22<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: T1, a1: T1) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(PartiallyOrderedWithUnsafe::less_equal(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
    ))
}

unsafe fn f23<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: T1, a1: T1) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(PartiallyOrderedWithUnsafe::greater_equal(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1),
    ))
}

fn f24<T1: From<T2>, T2>(a0: T2) -> T1 {
    <T1>::from(a0)
}

fn f25<T1: UnsafeCppIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_inc();
    a0
}

fn f26<T1: UnsafeCppBidirectionalIterator<T2>, T2>(a0: &mut T1) -> &mut T1 {
    a0.iter_dec();
    a0
}

unsafe fn f27<
    T1: UnsafeCppInputIterator<T3> + WeaklyEqualityComparableWithUnsafe<T2>,
    T2: UnsafeCppInputIterator<T3> + WeaklyEqualityComparableWithUnsafe<T1>,
    T3,
>(
    a0: T1,
    a1: T2,
) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(WeaklyEqualityComparableWithUnsafe::equal(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<T2>>::bind(&raw const a1),
    ))
}
