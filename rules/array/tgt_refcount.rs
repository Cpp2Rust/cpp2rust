// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: DefaultConstructible + ZeroInitialization, const T2: usize>() -> Box<[T1]> {
    Box::<[T1]>::from(std::array::from_fn::<_, T2, _>(|_| {
        <T1>::default_constructed()
    }))
}

fn t4<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t5<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1: ByteRepr>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f2<T1: ByteRepr, const T2: usize>(a0: &Box<[T1]>) -> usize {
    T2
}

fn f3<T1: ByteRepr>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f4<T1: ZeroInitialization + MoveConstructible + ByteRepr, const T2: usize>(
    ret: Ptr<Box<[T1]>>,
    a0: Ptr<T1>,
) {
    ret.write((0..T2).map(|_| ZeroInitialization::zero_init()).collect());
    let __p: Ptr<T1> = ret.decay();
    for __i in 0..T2 {
        Constructor::construct(__p.offset(__i), (a0.offset(__i).bind_rvalue(),));
    }
}

fn f5<T1: MoveAssignable + ByteRepr, const T2: usize>(
    a0: Ptr<Box<[T1]>>,
    a1: Ptr<T1>,
) -> Ptr<Box<[T1]>> {
    for __i in 0..T2 {
        assign!(*a0.decay().offset(__i) = RvalueRef(*a1.offset(__i)));
    }
    a0
}

fn f6<T1: ZeroInitialization + CopyConstructible + ByteRepr, const T2: usize>(
    ret: Ptr<Box<[T1]>>,
    a0: Ptr<T1>,
) {
    ret.write((0..T2).map(|_| ZeroInitialization::zero_init()).collect());
    let __p: Ptr<T1> = ret.decay();
    for __i in 0..T2 {
        Constructor::construct(__p.offset(__i), (a0.offset(__i).bind_lvalue_const(),));
    }
}

fn f7<T1: CopyAssignable + ByteRepr, const T2: usize>(
    a0: Ptr<Box<[T1]>>,
    a1: Ptr<T1>,
) -> Ptr<Box<[T1]>> {
    for __i in 0..T2 {
        assign!(*a0.decay().offset(__i) = *a1.offset(__i));
    }
    a0
}

fn f8<T1, const T2: usize>(a0: [T1; T2]) -> Box<[T1]> {
    Box::<[T1]>::from(a0)
}

fn f9<const T1: usize, T2>(a0: &mut Box<[T2]>) -> &mut T2 {
    &mut a0[T1]
}

fn f10<const T1: usize, T2>(a0: &Box<[T2]>) -> &T2 {
    &a0[T1]
}

fn f11<const T1: usize, T2>(a0: &mut Box<[T2]>) -> &mut T2 {
    &mut a0[T1]
}

fn f12<const T1: usize, T2>(a0: &Box<[T2]>) -> &T2 {
    &a0[T1]
}

fn f13<T1: Cpp17EqualityComparable, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

fn f14<T1: Cpp17EqualityComparable, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

fn f15<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

fn f16<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool {
    LessThanComparable::is_less(a1, a0)
}

fn f17<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool {
    !LessThanComparable::is_less(a1, a0)
}

fn f18<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool {
    !LessThanComparable::is_less(a0, a1)
}

fn f20<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lt(array_three_way(a0, a1))
}

fn f21<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gt(array_three_way(a0, a1))
}

fn f22<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lteq(array_three_way(a0, a1))
}

fn f23<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gteq(array_three_way(a0, a1))
}

fn f24<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> SynthThreeWayResult<T1>
where
    T1::Type: SynthThreeWay<T1>,
{
    array_three_way(a0, a1)
}
