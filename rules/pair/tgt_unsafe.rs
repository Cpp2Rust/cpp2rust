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

unsafe fn f2<T1: CopyConstructible, T2: CopyConstructible>(a0: *const (T1, T2)) -> (T1, T2) {
    (
        copy_constructed(&raw const (*a0).0),
        copy_constructed(&raw const (*a0).1),
    )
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

unsafe fn f12<T1, T2>(a0: &mut (T1, T2)) -> (T1, T2) {
    (cpp_move!(&mut a0.0), cpp_move!(&mut a0.1))
}

unsafe fn f13<'a, T1: CopyAssignable, T2: CopyAssignable>(
    a0: &'a mut (T1, T2),
    a1: *const (T1, T2),
) -> &'a mut (T1, T2) {
    assign!(a0.0 = (*a1).0);
    assign!(a0.1 = (*a1).1);
    a0
}

unsafe fn f14<'a, T1: MoveAssignable, T2: MoveAssignable>(
    a0: &'a mut (T1, T2),
    a1: &mut (T1, T2),
) -> &'a mut (T1, T2) {
    assign!(a0.0 = RvalueRef(a1.0));
    assign!(a0.1 = RvalueRef(a1.1));
    a0
}

fn f15<T1, T2>(a0: (T1, T2)) -> T2 {
    a0.1
}

fn f16<T1, T2>(a0: (T1, T2)) -> T1 {
    a0.0
}

fn f17<const T1: usize, T2, T3>(a0: &mut (T2, T3)) -> *mut <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &mut *a0.get_mut::<T1>()
}

fn f19<const T1: usize, T2, T3>(a0: &(T2, T3)) -> *const <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &*a0.get::<T1>()
}

fn f21<const T1: usize, T2, T3>(a0: &mut (T2, T3)) -> *mut <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &mut *a0.get_mut::<T1>()
}

unsafe fn f23<
    T1: ConstructibleFrom<(RvalueRef<T3>,)> + ZeroInitialization + MoveConstructible,
    T2: ConstructibleFrom<(RvalueRef<T4>,)> + ZeroInitialization + MoveConstructible,
    T3,
    T4,
>(
    a0: &mut (T3, T4),
) -> (T1, T2) {
    object!(__first, T1, |__this| ConstructibleFrom::construct(
        __this,
        (RvalueRef::<T3>::bind(&raw mut a0.0),)
    ));
    object!(__second, T2, |__this| ConstructibleFrom::construct(
        __this,
        (RvalueRef::<T4>::bind(&raw mut a0.1),)
    ));
    (
        move_constructed(&raw mut __first),
        move_constructed(&raw mut __second),
    )
}

unsafe fn f24<
    T1: ConstructibleFrom<(LvalueRef<Const<T3>>,)> + ZeroInitialization + MoveConstructible,
    T2: ConstructibleFrom<(LvalueRef<Const<T4>>,)> + ZeroInitialization + MoveConstructible,
    T3,
    T4,
>(
    a0: &(T3, T4),
) -> (T1, T2) {
    object!(__first, T1, |__this| ConstructibleFrom::construct(
        __this,
        (LvalueRef::<Const<T3>>::bind(&raw const a0.0),)
    ));
    object!(__second, T2, |__this| ConstructibleFrom::construct(
        __this,
        (LvalueRef::<Const<T4>>::bind(&raw const a0.1),)
    ));
    (
        move_constructed(&raw mut __first),
        move_constructed(&raw mut __second),
    )
}

unsafe fn f25<
    'a,
    T1: ZeroInitialization + MoveAssignable,
    T2: ZeroInitialization + MoveAssignable,
    T3,
    T4,
>(
    a0: &'a mut (T1, T2),
    a1: &(T3, T4),
) -> &'a mut (T1, T2)
where
    LvalueRef<Const<T3>>: ConvertibleTo<T1>,
    LvalueRef<Const<T4>>: ConvertibleTo<T2>,
{
    object!(__first, T1, |__this| ConvertibleTo::convert(
        LvalueRef::<Const<T3>>::bind(&raw const a1.0),
        __this
    ));
    object!(__second, T2, |__this| ConvertibleTo::convert(
        LvalueRef::<Const<T4>>::bind(&raw const a1.1),
        __this
    ));
    MoveAssignable::move_assign(&raw mut a0.0, (&raw mut __first).bind_rvalue());
    MoveAssignable::move_assign(&raw mut a0.1, (&raw mut __second).bind_rvalue());
    a0
}

unsafe fn f26<
    'a,
    T1: ZeroInitialization + MoveAssignable,
    T2: ZeroInitialization + MoveAssignable,
    T3,
    T4,
>(
    a0: &'a mut (T1, T2),
    a1: &mut (T3, T4),
) -> &'a mut (T1, T2)
where
    RvalueRef<T3>: ConvertibleTo<T1>,
    RvalueRef<T4>: ConvertibleTo<T2>,
{
    object!(__first, T1, |__this| ConvertibleTo::convert(
        RvalueRef::<T3>::bind(&raw mut a1.0),
        __this
    ));
    object!(__second, T2, |__this| ConvertibleTo::convert(
        RvalueRef::<T4>::bind(&raw mut a1.1),
        __this
    ));
    MoveAssignable::move_assign(&raw mut a0.0, (&raw mut __first).bind_rvalue());
    MoveAssignable::move_assign(&raw mut a0.1, (&raw mut __second).bind_rvalue());
    a0
}

fn f27<const T1: usize, T2, T3>(a0: &(T2, T3)) -> *const <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &*a0.get::<T1>()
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
    T1: ConstructibleFrom<(LvalueRef<T3>,)> + ZeroInitialization + MoveConstructible,
    T2: ConstructibleFrom<(LvalueRef<T4>,)> + ZeroInitialization + MoveConstructible,
    T3,
    T4,
>(
    a0: &mut (T3, T4),
) -> (T1, T2) {
    object!(__first, T1, |__this| ConstructibleFrom::construct(
        __this,
        (LvalueRef::<T3>::bind(&raw mut a0.0),)
    ));
    object!(__second, T2, |__this| ConstructibleFrom::construct(
        __this,
        (LvalueRef::<T4>::bind(&raw mut a0.1),)
    ));
    (
        move_constructed(&raw mut __first),
        move_constructed(&raw mut __second),
    )
}
