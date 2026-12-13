// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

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

unsafe fn f1<T1: CppIterator<T2>, T2>(ret: *mut T1, a0: LvalueRef<Const<T1>>) {
    CopyConstructible::copy_constructor(ret, a0)
}

unsafe fn f2<T1: CppIterator<T2>, T2>(ret: *mut T1, a0: RvalueRef<T1>) {
    MoveConstructible::move_constructor(ret, a0)
}

unsafe fn f3<'a, T1: CppIterator<T2>, T2>(
    a0: LvalueRef<T1>,
    a1: LvalueRef<Const<T1>>,
) -> &'a mut T1 {
    &mut *CopyAssignable::copy_assign(a0.as_ptr(), a1)
}

unsafe fn f4<'a, T1: CppIterator<T2>, T2>(a0: LvalueRef<T1>, a1: RvalueRef<T1>) -> &'a mut T1 {
    &mut *MoveAssignable::move_assign(a0.as_ptr(), a1)
}

unsafe fn f5<T1: CppIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
) -> <T1 as Indirection>::IndirectionResult {
    let mut __r: <T1 as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
    Indirection::indirection(&raw mut __r, a0);
    __r
}

unsafe fn f6<T1: CppIterator<T2>, T2>(a0: LvalueRef<T1>) -> *mut T1 {
    let mut __r: <T1 as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
    PrefixIncrement::prefix_increment(&raw mut __r, a0);
    __r.as_ptr()
}

unsafe fn f7<T1: CppIterator<T2>, T2>(ret: *mut T1, a0: LvalueRef<T1>) {
    PostfixIncrement::postfix_increment(ret, a0)
}

unsafe fn f8<T1: CppInputIterator<T2> + Indirection<IndirectionResult = LvalueRef<T2>>, T2>(
    a0: LvalueRef<Const<T1>>,
) -> *mut T2 {
    let mut __r: <T1 as Indirection>::IndirectionResult = ZeroInitialization::zero_init();
    Indirection::indirection(&raw mut __r, a0);
    __r.as_ptr()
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

unsafe fn f11<T1: CppBidirectionalIterator<T2>, T2>(a0: LvalueRef<T1>) -> *mut T1 {
    let mut __r: <T1 as PrefixDecrement>::PrefixDecrementResult = ZeroInitialization::zero_init();
    PrefixDecrement::prefix_decrement(&raw mut __r, a0);
    __r.as_ptr()
}

unsafe fn f12<T1: CppBidirectionalIterator<T2>, T2>(ret: *mut T1, a0: LvalueRef<T1>) {
    PostfixDecrement::postfix_decrement(ret, a0)
}

unsafe fn f13<T1: CppRandomAccessIterator<T2>, T2>(a0: LvalueRef<T1>, a1: isize) -> *mut T1 {
    let mut __r: <T1 as AdditionAssignment<isize>>::AdditionAssignmentResult =
        ZeroInitialization::zero_init();
    AdditionAssignment::addition_assignment(&raw mut __r, a0, (&a1).bind_lvalue_const());
    __r.as_ptr()
}

unsafe fn f14<T1: CppRandomAccessIterator<T2>, T2>(a0: LvalueRef<T1>, a1: isize) -> *mut T1 {
    let mut __r: <T1 as SubtractionAssignment<isize>>::SubtractionAssignmentResult =
        ZeroInitialization::zero_init();
    SubtractionAssignment::subtraction_assignment(&raw mut __r, a0, (&a1).bind_lvalue_const());
    __r.as_ptr()
}

unsafe fn f15<T1: CppRandomAccessIterator<T2>, T2>(
    ret: *mut T1,
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) {
    Addition::addition(ret, a0, (&a1).bind_lvalue_const())
}

unsafe fn f16<T1: CppRandomAccessIterator<T2>, T2>(
    ret: *mut T1,
    a0: isize,
    a1: LvalueRef<Const<T1>>,
) {
    Addition::addition(ret, a1, (&a0).bind_lvalue_const())
}

unsafe fn f17<T1: CppRandomAccessIterator<T2>, T2>(
    ret: *mut T1,
    a0: LvalueRef<Const<T1>>,
    a1: isize,
) {
    Subtraction::subtraction(ret, a0, (&a1).bind_lvalue_const())
}

unsafe fn f18<T1: CppRandomAccessIterator<T2>, T2>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> isize {
    let mut __r: isize = 0;
    Subtraction::subtraction(&raw mut __r, a0, a1);
    __r
}

unsafe fn f19<T1: CppRandomAccessIterator<T2>, T2>(a0: LvalueRef<Const<T1>>, a1: isize) -> *mut T2 {
    let mut __r: <T1 as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init();
    Subscripting::subscripting(&raw mut __r, a0, (&a1).bind_lvalue_const());
    __r.as_ptr()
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

unsafe fn f24<T1, T2: CopyConstructible>(ret: *mut T2, a0: LvalueRef<Const<T2>>) {
    CopyConstructible::copy_constructor(ret, a0)
}

unsafe fn f25<T1: CppIterator<T2>, T2>(a0: RvalueRef<T1>) -> *mut T1 {
    let mut __r: <T1 as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
    PrefixIncrement::prefix_increment(&raw mut __r, LvalueRef::<T1>::bind(a0.as_ptr()));
    __r.as_ptr()
}

unsafe fn f26<T1: CppBidirectionalIterator<T2>, T2>(a0: RvalueRef<T1>) -> *mut T1 {
    let mut __r: <T1 as PrefixDecrement>::PrefixDecrementResult = ZeroInitialization::zero_init();
    PrefixDecrement::prefix_decrement(&raw mut __r, LvalueRef::<T1>::bind(a0.as_ptr()));
    __r.as_ptr()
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
