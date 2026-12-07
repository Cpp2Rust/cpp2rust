// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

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

fn f1<T1: CppIterator<T2>, T2: ByteRepr>(a0: T1) -> T1 {
    (a0).clone()
}

fn f2<T1: CppIterator<T2>, T2: ByteRepr>(a0: T1) -> T1 {
    a0
}

fn f3<T1: CppIterator<T2>, T2: ByteRepr>(a0: &mut T1, a1: T1) -> &mut T1 {
    *a0 = a1;
    a0
}

fn f4<T1: CppIterator<T2>, T2: ByteRepr>(a0: &mut T1, a1: T1) -> &mut T1 {
    *a0 = a1;
    a0
}

fn f5<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<Const<T1>>) -> Ptr<T2> {
    Indirection::indirection(a0).as_pointer()
}

fn f6<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>) -> Ptr<T1> {
    PrefixIncrement::prefix_increment(a0).as_pointer()
}

fn f7<T1: CppIterator<T2> + ZeroInitialization + MoveConstructible, T2: ByteRepr>(
    a0: LvalueRef<T1>,
) -> T1 {
    object!(__r, T1, |__this| PostfixIncrement::postfix_increment(
        __this, a0
    ));
    move_constructed(&__r.as_pointer())
}

fn f8<T1: CppInputIterator<T2>, T2: ByteRepr>(a0: LvalueRef<Const<T1>>) -> Ptr<T2> {
    Indirection::indirection(a0).as_pointer()
}

fn f9<T1: CppInputIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

fn f10<T1: CppInputIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

fn f11<T1: CppBidirectionalIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>) -> Ptr<T1> {
    PrefixDecrement::prefix_decrement(a0).as_pointer()
}

fn f12<T1: CppBidirectionalIterator<T2> + ZeroInitialization + MoveConstructible, T2: ByteRepr>(
    a0: LvalueRef<T1>,
) -> T1 {
    object!(__r, T1, |__this| PostfixDecrement::postfix_decrement(
        __this, a0
    ));
    move_constructed(&__r.as_pointer())
}

fn f13<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>, a1: isize) -> Ptr<T1> {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    AdditionAssignment::addition_assignment(a0, __n.as_pointer().bind_lvalue_const()).as_pointer()
}

fn f14<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>, a1: isize) -> Ptr<T1> {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    SubtractionAssignment::subtraction_assignment(a0, __n.as_pointer().bind_lvalue_const())
        .as_pointer()
}

fn f15<T1: CppRandomAccessIterator<T2> + ZeroInitialization + MoveConstructible, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) -> T1 {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    object!(__r, T1, |__this| Addition::addition(
        __this,
        a0,
        __n.as_pointer().bind_lvalue_const()
    ));
    move_constructed(&__r.as_pointer())
}

fn f16<T1: CppRandomAccessIterator<T2> + ZeroInitialization + MoveConstructible, T2: ByteRepr>(
    a0: isize,
    a1: LvalueRef<Const<T1>>,
) -> T1 {
    let __n: Value<isize> = Rc::new(RefCell::new(a0));
    object!(__r, T1, |__this| Addition::addition(
        __this,
        a1,
        __n.as_pointer().bind_lvalue_const()
    ));
    move_constructed(&__r.as_pointer())
}

fn f17<T1: CppRandomAccessIterator<T2> + ZeroInitialization + MoveConstructible, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) -> T1 {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    object!(__r, T1, |__this| Subtraction::subtraction(
        __this,
        a0,
        __n.as_pointer().bind_lvalue_const()
    ));
    move_constructed(&__r.as_pointer())
}

fn f18<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> isize {
    object!(__r, isize, |__this| Subtraction::subtraction(
        __this, a0, a1
    ));
    move_constructed(&__r.as_pointer())
}

fn f19<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) -> Ptr<T2> {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    Subscripting::subscripting(a0, __n.as_pointer().bind_lvalue_const()).as_pointer()
}

fn f20<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

fn f21<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    GreaterThanComparable::is_greater(a0, a1)
}

fn f22<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    LessEqualComparable::is_less_equal(a0, a1)
}

fn f23<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> bool {
    GreaterEqualComparable::is_greater_equal(a0, a1)
}

fn f24<T1: From<T2>, T2>(a0: T2) -> T1 {
    <T1>::from(a0)
}

fn f25<T1: CppIterator<T2>, T2: ByteRepr>(a0: RvalueRef<T1>) -> Ptr<T1> {
    PrefixIncrement::prefix_increment(LvalueRef::<T1>::bind(a0.as_pointer())).as_pointer()
}

fn f26<T1: CppBidirectionalIterator<T2>, T2: ByteRepr>(a0: RvalueRef<T1>) -> Ptr<T1> {
    PrefixDecrement::prefix_decrement(LvalueRef::<T1>::bind(a0.as_pointer())).as_pointer()
}

fn f27<
    T1: CppInputIterator<T3> + Cpp17EqualityComparable<T2>,
    T2: CppInputIterator<T3>,
    T3: ByteRepr,
>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T2>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}
