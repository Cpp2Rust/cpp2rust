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

fn f2<T1: ByteRepr, const T2: usize>(a0: Ptr<T1>) -> usize {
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
        Constructor::constructor(__p.offset(__i), (a0.offset(__i).bind_rvalue(),));
    }
}

fn f5<T1: MoveAssignable + ByteRepr, const T2: usize>(
    a0: Ptr<Box<[T1]>>,
    a1: Ptr<T1>,
) -> LvalueRef<Box<[T1]>> {
    for __i in 0..T2 {
        assign!(*a0.decay().offset(__i) = RvalueRef(*a1.offset(__i)));
    }
    a0.bind_lvalue()
}

fn f6<T1: ZeroInitialization + CopyConstructible + ByteRepr, const T2: usize>(
    ret: Ptr<Box<[T1]>>,
    a0: Ptr<T1>,
) {
    ret.write((0..T2).map(|_| ZeroInitialization::zero_init()).collect());
    let __p: Ptr<T1> = ret.decay();
    for __i in 0..T2 {
        CopyConstructible::copy_constructor(__p.offset(__i), a0.offset(__i).bind_lvalue_const());
    }
}

fn f7<T1: CopyAssignable + ByteRepr, const T2: usize>(
    a0: Ptr<Box<[T1]>>,
    a1: Ptr<T1>,
) -> LvalueRef<Box<[T1]>> {
    for __i in 0..T2 {
        assign!(*a0.decay().offset(__i) = *a1.offset(__i));
    }
    a0.bind_lvalue()
}

fn f8<T1, const T2: usize>(a0: [T1; T2]) -> Box<[T1]> {
    Box::<[T1]>::from(a0)
}

fn f9<const T1: usize, T2: ByteRepr>(a0: Ptr<Box<[T2]>>) -> LvalueRef<T2> {
    a0.decay().offset(T1).bind_lvalue()
}

fn f10<const T1: usize, T2: ByteRepr>(a0: Ptr<Box<[T2]>>) -> LvalueRef<Const<T2>> {
    a0.decay().offset(T1).bind_lvalue_const()
}

fn f11<const T1: usize, T2: ByteRepr>(a0: Ptr<Box<[T2]>>) -> RvalueRef<T2> {
    a0.decay().offset(T1).bind_rvalue()
}

fn f12<const T1: usize, T2: ByteRepr>(a0: Ptr<Box<[T2]>>) -> RvalueRef<Const<T2>> {
    a0.decay().offset(T1).bind_rvalue_const()
}
