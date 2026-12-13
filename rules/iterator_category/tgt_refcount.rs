// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t4<T1>() -> BidirectionalIterator<T1> {
    BidirectionalIterator::default()
}

fn t5<T1>() -> RandomAccessIterator<T1> {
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
    CopyConstructible::copy_constructor(ret, a0)
}

fn f2<T1: CppIterator<T2>, T2: ByteRepr>(ret: Ptr<T1>, a0: RvalueRef<T1>) {
    MoveConstructible::move_constructor(ret, a0)
}

fn f3<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>, a1: LvalueRef<Const<T1>>) -> Ptr<T1> {
    CopyAssignable::copy_assign(a0.as_pointer(), a1)
}

fn f4<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>, a1: RvalueRef<T1>) -> Ptr<T1> {
    MoveAssignable::move_assign(a0.as_pointer(), a1)
}

fn f5<T1: CppIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
) -> <T1 as Indirection>::IndirectionResult {
    let __r: Value<<T1 as Indirection>::IndirectionResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    Indirection::indirection(__r.as_pointer(), a0);
    RefCell::replace(&__r, ZeroInitialization::zero_init())
}

fn f6<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>) -> Ptr<T1> {
    let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    PrefixIncrement::prefix_increment(__r.as_pointer(), a0);
    RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
}

fn f7<T1: CppIterator<T2>, T2: ByteRepr>(ret: Ptr<T1>, a0: LvalueRef<T1>) {
    PostfixIncrement::postfix_increment(ret, a0)
}

fn f8<T1: CppInputIterator<T2> + Indirection<IndirectionResult = LvalueRef<T2>>, T2: ByteRepr>(
    a0: LvalueRef<Const<T1>>,
) -> Ptr<T2> {
    let __r: Value<<T1 as Indirection>::IndirectionResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    Indirection::indirection(__r.as_pointer(), a0);
    RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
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
    let __r: Value<<T1 as PrefixDecrement>::PrefixDecrementResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    PrefixDecrement::prefix_decrement(__r.as_pointer(), a0);
    RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
}

fn f12<T1: CppBidirectionalIterator<T2>, T2: ByteRepr>(ret: Ptr<T1>, a0: LvalueRef<T1>) {
    PostfixDecrement::postfix_decrement(ret, a0)
}

fn f13<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>, a1: isize) -> Ptr<T1> {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    let __r: Value<<T1 as AdditionAssignment<isize>>::AdditionAssignmentResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    AdditionAssignment::addition_assignment(
        __r.as_pointer(),
        a0,
        __n.as_pointer().bind_lvalue_const(),
    );
    RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
}

fn f14<T1: CppRandomAccessIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>, a1: isize) -> Ptr<T1> {
    let __n: Value<isize> = Rc::new(RefCell::new(a1));
    let __r: Value<<T1 as SubtractionAssignment<isize>>::SubtractionAssignmentResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    SubtractionAssignment::subtraction_assignment(
        __r.as_pointer(),
        a0,
        __n.as_pointer().bind_lvalue_const(),
    );
    RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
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
    let __r: Value<<T1 as Subscripting<isize>>::SubscriptingResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    Subscripting::subscripting(__r.as_pointer(), a0, __n.as_pointer().bind_lvalue_const());
    RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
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
    CopyConstructible::copy_constructor(ret, a0)
}

fn f25<T1: CppIterator<T2>, T2: ByteRepr>(a0: RvalueRef<T1>) -> Ptr<T1> {
    let __r: Value<<T1 as PrefixIncrement>::PrefixIncrementResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    PrefixIncrement::prefix_increment(__r.as_pointer(), LvalueRef::<T1>::bind(a0.as_pointer()));
    RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
}

fn f26<T1: CppBidirectionalIterator<T2>, T2: ByteRepr>(a0: RvalueRef<T1>) -> Ptr<T1> {
    let __r: Value<<T1 as PrefixDecrement>::PrefixDecrementResult> =
        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    PrefixDecrement::prefix_decrement(__r.as_pointer(), LvalueRef::<T1>::bind(a0.as_pointer()));
    RefCell::replace(&__r, ZeroInitialization::zero_init()).as_pointer()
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
