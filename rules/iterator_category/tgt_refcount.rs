// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t4<T1>() -> BidirectionalIterator<T1> {
    BidirectionalIterator::default()
}

fn t5<T1: ByteRepr>() -> RandomAccessIterator<T1> {
    RandomAccessIterator::default()
}

fn t6() -> InputIteratorTag {
    InputIteratorTag
}

fn t7() -> OutputIteratorTag {
    OutputIteratorTag
}

fn t8() -> ForwardIteratorTag {
    ForwardIteratorTag
}

fn t9() -> BidirectionalIteratorTag {
    BidirectionalIteratorTag
}

fn t10() -> RandomAccessIteratorTag {
    RandomAccessIteratorTag
}

fn f1<T1: CppIterator<T2>, T2: ByteRepr>(ret: Ptr<T1>, a0: LvalueRef<Const<T1>>) {
    Constructor::construct(ret, (a0,))
}

fn f2<T1: CppIterator<T2>, T2: ByteRepr>(ret: Ptr<T1>, a0: RvalueRef<T1>) {
    Constructor::construct(ret, (a0,))
}

fn f3<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>, a1: LvalueRef<Const<T1>>) -> Ptr<T1> {
    CopyAssignable::copy_assign(a0, a1).as_pointer()
}

fn f4<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>, a1: RvalueRef<T1>) -> Ptr<T1> {
    MoveAssignable::move_assign(a0, a1).as_pointer()
}

fn f5<T1: CppIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
) -> <T1 as Indirection>::IndirectionResult {
    Indirection::indirection(a0)
}

fn f6<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>) -> Ptr<T1> {
    PrefixIncrement::prefix_increment(a0).as_pointer()
}

fn f7<T1: CppIterator<T2>, T2: ByteRepr>(ret: Ptr<T1>, a0: LvalueRef<T1>) {
    PostfixIncrement::postfix_increment(ret, a0)
}

fn f8<T1: CppInputIterator<T2> + Indirection<IndirectionResult = LvalueRef<T2>>, T2: ByteRepr>(
    ret: Ptr<Ptr<T2>>,
    a0: LvalueRef<Const<T1>>,
) {
    ret.write(Indirection::indirection(a0).as_pointer())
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

fn f12<T1: CppBidirectionalIterator<T2>, T2: ByteRepr>(ret: Ptr<T1>, a0: LvalueRef<T1>) {
    PostfixDecrement::postfix_decrement(ret, a0)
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

fn f15<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    ret: Ptr<T1>,
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    Addition::addition(ret, a0, __n.as_pointer().bind_lvalue_const())
}

fn f16<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    ret: Ptr<T1>,
    a0: isize,
    a1: LvalueRef<Const<T1>>,
) {
    let __n: Value<isize> = Rc::new(RefCell::new(a0));
    Addition::addition(ret, a1, __n.as_pointer().bind_lvalue_const())
}

fn f17<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    ret: Ptr<T1>,
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    Subtraction::subtraction(ret, a0, __n.as_pointer().bind_lvalue_const())
}

fn f18<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> isize {
    let __r: Value<isize> = Rc::new(RefCell::new(0));
    Subtraction::subtraction(__r.as_pointer(), a0, a1);
    __r.as_pointer().read()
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

fn f24<T1, T2: CopyConstructible + ByteRepr>(ret: Ptr<T2>, a0: LvalueRef<Const<T2>>) {
    Constructor::construct(ret, (a0,))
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
    ret: Ptr<bool>,
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T2>>,
) {
    ret.write(Cpp17EqualityComparable::is_equal(a0, a1))
}

fn f28<T1: CppIterator<T2> + Indirection<IndirectionResult = LvalueRef<T2>>, T2: ByteRepr>(
    ret: Ptr<Ptr<T2>>,
    a0: LvalueRef<Const<T1>>,
) {
    ret.write(Indirection::indirection(a0).as_pointer())
}

fn f29<
    T1: CppIterator<T2> + Indirection<IndirectionResult = LvalueRef<T2>>,
    T2: CopyConstructible + ByteRepr,
>(
    ret: Ptr<T2>,
    a0: LvalueRef<Const<T1>>,
) {
    Constructor::construct(
        ret,
        (Indirection::indirection(a0)
            .as_pointer()
            .bind_lvalue_const(),),
    )
}
