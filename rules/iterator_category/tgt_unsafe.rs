// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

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

unsafe fn f5<T1: UnsafeCppIterator<T2>, T2>(a0: LvalueRef<Const<T1>>) -> *mut T2 {
    Indirection::indirection(a0).as_ptr()
}

unsafe fn f6<T1: UnsafeCppIterator<T2>, T2>(a0: LvalueRef<T1>) -> *mut T1 {
    PrefixIncrement::prefix_increment(a0).as_ptr()
}

unsafe fn f7<T1: UnsafeCppIterator<T2> + ZeroInitialization + MoveConstructible, T2>(
    a0: LvalueRef<T1>,
) -> T1 {
    object!(__r, T1, |__this| PostfixIncrement::postfix_increment(
        __this, a0
    ));
    move_constructed(&raw mut __r)
}

unsafe fn f8<T1: UnsafeCppInputIterator<T2>, T2>(a0: LvalueRef<Const<T1>>) -> *mut T2 {
    Indirection::indirection(a0).as_ptr()
}

unsafe fn f9<T1: UnsafeCppInputIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

unsafe fn f10<T1: UnsafeCppInputIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

unsafe fn f11<T1: UnsafeCppBidirectionalIterator<T2>, T2>(a0: LvalueRef<T1>) -> *mut T1 {
    PrefixDecrement::prefix_decrement(a0).as_ptr()
}

unsafe fn f12<
    T1: UnsafeCppBidirectionalIterator<T2> + ZeroInitialization + MoveConstructible,
    T2,
>(
    a0: LvalueRef<T1>,
) -> T1 {
    object!(__r, T1, |__this| PostfixDecrement::postfix_decrement(
        __this, a0
    ));
    move_constructed(&raw mut __r)
}

unsafe fn f13<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: LvalueRef<T1>, a1: isize) -> *mut T1 {
    AdditionAssignment::addition_assignment(a0, (&a1).bind_lvalue_const()).as_ptr()
}

unsafe fn f14<T1: UnsafeCppRandomAccessIterator<T2>, T2>(a0: LvalueRef<T1>, a1: isize) -> *mut T1 {
    SubtractionAssignment::subtraction_assignment(a0, (&a1).bind_lvalue_const()).as_ptr()
}

unsafe fn f15<
    T1: UnsafeCppRandomAccessIterator<T2> + ZeroInitialization + MoveConstructible,
    T2,
>(
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) -> T1 {
    object!(__r, T1, |__this| Addition::addition(
        __this,
        a0,
        (&a1).bind_lvalue_const()
    ));
    move_constructed(&raw mut __r)
}

unsafe fn f16<
    T1: UnsafeCppRandomAccessIterator<T2> + ZeroInitialization + MoveConstructible,
    T2,
>(
    a0: isize,
    a1: LvalueRef<Const<T1>>,
) -> T1 {
    object!(__r, T1, |__this| Addition::addition(
        __this,
        a1,
        (&a0).bind_lvalue_const()
    ));
    move_constructed(&raw mut __r)
}

unsafe fn f17<
    T1: UnsafeCppRandomAccessIterator<T2> + ZeroInitialization + MoveConstructible,
    T2,
>(
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) -> T1 {
    object!(__r, T1, |__this| Subtraction::subtraction(
        __this,
        a0,
        (&a1).bind_lvalue_const()
    ));
    move_constructed(&raw mut __r)
}

unsafe fn f18<T1: UnsafeCppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> isize {
    object!(__r, isize, |__this| Subtraction::subtraction(
        __this, a0, a1
    ));
    move_constructed(&raw mut __r)
}

unsafe fn f19<T1: UnsafeCppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) -> *mut T2 {
    Subscripting::subscripting(a0, (&a1).bind_lvalue_const()).as_ptr()
}

unsafe fn f20<T1: UnsafeCppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

unsafe fn f21<T1: UnsafeCppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    GreaterThanComparable::is_greater(a0, a1)
}

unsafe fn f22<T1: UnsafeCppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    LessEqualComparable::is_less_equal(a0, a1)
}

unsafe fn f23<T1: UnsafeCppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    GreaterEqualComparable::is_greater_equal(a0, a1)
}

fn f24<T1: From<T2>, T2>(a0: T2) -> T1 {
    <T1>::from(a0)
}

unsafe fn f25<T1: UnsafeCppIterator<T2>, T2>(a0: RvalueRef<T1>) -> *mut T1 {
    PrefixIncrement::prefix_increment(LvalueRef::<T1>::bind(a0.as_ptr())).as_ptr()
}

unsafe fn f26<T1: UnsafeCppBidirectionalIterator<T2>, T2>(a0: RvalueRef<T1>) -> *mut T1 {
    PrefixDecrement::prefix_decrement(LvalueRef::<T1>::bind(a0.as_ptr())).as_ptr()
}

unsafe fn f27<
    T1: UnsafeCppInputIterator<T3> + Cpp17EqualityComparable<T2>,
    T2: UnsafeCppInputIterator<T3>,
    T3,
>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T2>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}
