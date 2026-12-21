// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1: DefaultConstructible, T2: DefaultConstructible>() -> (T1, T2) {
    (<T1>::default_constructed(), <T2>::default_constructed())
}

fn t2<T1>() -> T1 {
    unimplemented!()
}

fn t3<T1, T2>() -> T2 {
    unimplemented!()
}

unsafe fn f2<T1: CopyConstructible, T2: CopyConstructible>(
    ret: *mut (T1, T2),
    a0: LvalueRef<Const<(T1, T2)>>,
) {
    Constructor::construct(
        &raw mut (*ret).0,
        ((&raw const (*a0.as_const_ptr()).0).bind_lvalue_const(),),
    );
    Constructor::construct(
        &raw mut (*ret).1,
        ((&raw const (*a0.as_const_ptr()).1).bind_lvalue_const(),),
    );
}
fn f7<T1, T2>(a0: T1, a1: T2) -> (T1, T2) {
    (a0, a1)
}
fn f9<T1, T2>(a0: T1, a1: T2) -> (T1, T2) {
    (a0, a1)
}
fn f10<T1, T2>(a0: T1, a1: T2) -> (T1, T2) {
    (a0, a1)
}

unsafe fn f12<T1: MoveConstructible, T2: MoveConstructible>(ret: *mut (T1, T2), a0: &mut (T1, T2)) {
    Constructor::construct(&raw mut (*ret).0, ((&raw mut a0.0).bind_rvalue(),));
    Constructor::construct(&raw mut (*ret).1, ((&raw mut a0.1).bind_rvalue(),));
}

unsafe fn f13<T1: CopyAssignable, T2: CopyAssignable>(
    a0: &mut (T1, T2),
    a1: *const (T1, T2),
) -> LvalueRef<(T1, T2)> {
    assign!(a0.0 = (*a1).0);
    assign!(a0.1 = (*a1).1);
    (&raw mut *a0).bind_lvalue()
}

unsafe fn f14<T1: MoveAssignable, T2: MoveAssignable>(
    a0: &mut (T1, T2),
    a1: &mut (T1, T2),
) -> LvalueRef<(T1, T2)> {
    assign!(a0.0 = RvalueRef(a1.0));
    assign!(a0.1 = RvalueRef(a1.1));
    (&raw mut *a0).bind_lvalue()
}

unsafe fn f15<T1, T2>(a0: *const (T1, T2)) -> LvalueRef<Const<T2>> {
    (&raw const (*a0).1).bind_lvalue_const()
}

unsafe fn f16<T1, T2>(a0: *const (T1, T2)) -> LvalueRef<Const<T1>> {
    (&raw const (*a0).0).bind_lvalue_const()
}

fn f17<const T1: usize, T2, T3>(
    a0: &mut (T2, T3),
) -> LvalueRef<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElement<T1>,
{
    a0.get_mut::<T1>().bind_lvalue()
}

fn f19<const T1: usize, T2, T3>(
    a0: &(T2, T3),
) -> LvalueRef<Const<<(T2, T3) as TupleElement<T1>>::Type>>
where
    (T2, T3): TupleElement<T1>,
{
    a0.get::<T1>().bind_lvalue_const()
}

fn f21<const T1: usize, T2, T3>(
    a0: &mut (T2, T3),
) -> RvalueRef<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElement<T1>,
{
    a0.get_mut::<T1>().bind_rvalue()
}

unsafe fn f23<
    T1: Constructor<(RvalueRef<T3>,)>,
    T2: Constructor<(RvalueRef<T4>,)>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    ret: *mut (T1, T2),
    a0: &mut (T3, T4),
) {
    T1::construct(&raw mut (*ret).0, ((&raw mut a0.0).bind_rvalue(),));
    T2::construct(&raw mut (*ret).1, ((&raw mut a0.1).bind_rvalue(),));
}

unsafe fn f24<
    T1: Constructor<(LvalueRef<Const<T3>>,)>,
    T2: Constructor<(LvalueRef<Const<T4>>,)>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    ret: *mut (T1, T2),
    a0: &(T3, T4),
) {
    T1::construct(&raw mut (*ret).0, ((&raw const a0.0).bind_lvalue_const(),));
    T2::construct(&raw mut (*ret).1, ((&raw const a0.1).bind_lvalue_const(),));
}

unsafe fn f25<
    T1: AssignableFrom<LvalueRef<Const<T3>>>,
    T2: AssignableFrom<LvalueRef<Const<T4>>>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    a0: &mut (T1, T2),
    a1: &(T3, T4),
) -> LvalueRef<(T1, T2)> {
    T1::assign_from(
        (&raw mut a0.0).bind_lvalue(),
        (&raw const a1.0).bind_lvalue_const(),
    );
    T2::assign_from(
        (&raw mut a0.1).bind_lvalue(),
        (&raw const a1.1).bind_lvalue_const(),
    );
    (&raw mut *a0).bind_lvalue()
}

unsafe fn f26<
    T1: AssignableFrom<RvalueRef<T3>>,
    T2: AssignableFrom<RvalueRef<T4>>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    a0: &mut (T1, T2),
    a1: &mut (T3, T4),
) -> LvalueRef<(T1, T2)> {
    T1::assign_from((&raw mut a0.0).bind_lvalue(), (&raw mut a1.0).bind_rvalue());
    T2::assign_from((&raw mut a0.1).bind_lvalue(), (&raw mut a1.1).bind_rvalue());
    (&raw mut *a0).bind_lvalue()
}

fn f27<const T1: usize, T2, T3>(
    a0: &(T2, T3),
) -> RvalueRef<Const<<(T2, T3) as TupleElement<T1>>::Type>>
where
    (T2, T3): TupleElement<T1>,
{
    a0.get::<T1>().bind_rvalue_const()
}

unsafe fn f28<T1: Cpp17EqualityComparable<T1>, T2: Cpp17EqualityComparable<T2>>(
    a0: (T1, T2),
    a1: (T1, T2),
) -> bool {
    !(Cpp17EqualityComparable::is_equal((&a0.0).bind_lvalue_const(), (&a1.0).bind_lvalue_const())
        && Cpp17EqualityComparable::is_equal(
            (&a0.1).bind_lvalue_const(),
            (&a1.1).bind_lvalue_const(),
        ))
}

unsafe fn f29<T1: LessThanComparable, T2: LessThanComparable>(
    a0: LvalueRef<Const<(T1, T2)>>,
    a1: LvalueRef<Const<(T1, T2)>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

unsafe fn f30<T1: LessThanComparable, T2: LessThanComparable>(
    a0: LvalueRef<Const<(T1, T2)>>,
    a1: LvalueRef<Const<(T1, T2)>>,
) -> bool {
    !LessThanComparable::is_less(a1, a0)
}

unsafe fn f31<T1: LessThanComparable, T2: LessThanComparable>(
    a0: LvalueRef<Const<(T1, T2)>>,
    a1: LvalueRef<Const<(T1, T2)>>,
) -> bool {
    LessThanComparable::is_less(a1, a0)
}

unsafe fn f32<T1: LessThanComparable, T2: LessThanComparable>(
    a0: LvalueRef<Const<(T1, T2)>>,
    a1: LvalueRef<Const<(T1, T2)>>,
) -> bool {
    !LessThanComparable::is_less(a0, a1)
}

unsafe fn f33<T1: Cpp17EqualityComparable<T1>, T2: Cpp17EqualityComparable<T2>>(
    a0: (T1, T2),
    a1: (T1, T2),
) -> bool {
    Cpp17EqualityComparable::is_equal((&a0.0).bind_lvalue_const(), (&a1.0).bind_lvalue_const())
        && Cpp17EqualityComparable::is_equal(
            (&a0.1).bind_lvalue_const(),
            (&a1.1).bind_lvalue_const(),
        )
}

unsafe fn f34<
    T1: Constructor<(LvalueRef<T3>,)>,
    T2: Constructor<(LvalueRef<T4>,)>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    ret: *mut (T1, T2),
    a0: &mut (T3, T4),
) {
    T1::construct(&raw mut (*ret).0, ((&raw mut a0.0).bind_lvalue(),));
    T2::construct(&raw mut (*ret).1, ((&raw mut a0.1).bind_lvalue(),));
}
