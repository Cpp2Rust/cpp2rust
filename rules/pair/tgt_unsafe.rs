// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: DefaultConstructibleUnsafe, T2: DefaultConstructibleUnsafe>() -> (T1, T2) {
    (<T1>::default_constructed(), <T2>::default_constructed())
}

fn t2<T1>() -> T1 {
    unimplemented!()
}

fn t3<T1, T2>() -> T2 {
    unimplemented!()
}

unsafe fn f2<T1: CopyConstructibleUnsafe, T2: CopyConstructibleUnsafe>(
    a0: *const (T1, T2),
) -> (T1, T2) {
    (
        copy_constructed_unsafe(&raw const (*a0).0),
        copy_constructed_unsafe(&raw const (*a0).1),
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
    (cpp_move_unsafe!(&mut a0.0), cpp_move_unsafe!(&mut a0.1))
}

unsafe fn f13<'a, T1: CopyAssignableUnsafe, T2: CopyAssignableUnsafe>(
    a0: &'a mut (T1, T2),
    a1: *const (T1, T2),
) -> &'a mut (T1, T2) {
    assign_unsafe!(a0.0 = (*a1).0);
    assign_unsafe!(a0.1 = (*a1).1);
    a0
}

unsafe fn f14<'a, T1: MoveAssignableUnsafe, T2: MoveAssignableUnsafe>(
    a0: &'a mut (T1, T2),
    a1: &mut (T1, T2),
) -> &'a mut (T1, T2) {
    assign_unsafe!(a0.0 = RvalueRefUnsafe(a1.0));
    assign_unsafe!(a0.1 = RvalueRefUnsafe(a1.1));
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
    T1: ConstructibleFromUnsafe<(RvalueRefUnsafe<T3>,)>
        + ZeroInitializationUnsafe
        + MoveConstructibleUnsafe,
    T2: ConstructibleFromUnsafe<(RvalueRefUnsafe<T4>,)>
        + ZeroInitializationUnsafe
        + MoveConstructibleUnsafe,
    T3,
    T4,
>(
    a0: &mut (T3, T4),
) -> (T1, T2) {
    object_unsafe!(__first, T1, |__this| ConstructibleFromUnsafe::construct(
        __this,
        (RvalueRefUnsafe::<T3>::bind(&raw mut a0.0),)
    ));
    object_unsafe!(__second, T2, |__this| ConstructibleFromUnsafe::construct(
        __this,
        (RvalueRefUnsafe::<T4>::bind(&raw mut a0.1),)
    ));
    (
        move_constructed_unsafe(&raw mut __first),
        move_constructed_unsafe(&raw mut __second),
    )
}

unsafe fn f24<
    T1: ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<T3>>,)>
        + ZeroInitializationUnsafe
        + MoveConstructibleUnsafe,
    T2: ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<T4>>,)>
        + ZeroInitializationUnsafe
        + MoveConstructibleUnsafe,
    T3,
    T4,
>(
    a0: &(T3, T4),
) -> (T1, T2) {
    object_unsafe!(__first, T1, |__this| ConstructibleFromUnsafe::construct(
        __this,
        (LvalueRefUnsafe::<Const<T3>>::bind(&raw const a0.0),)
    ));
    object_unsafe!(__second, T2, |__this| ConstructibleFromUnsafe::construct(
        __this,
        (LvalueRefUnsafe::<Const<T4>>::bind(&raw const a0.1),)
    ));
    (
        move_constructed_unsafe(&raw mut __first),
        move_constructed_unsafe(&raw mut __second),
    )
}

unsafe fn f25<
    'a,
    T1: ZeroInitializationUnsafe + MoveAssignableUnsafe,
    T2: ZeroInitializationUnsafe + MoveAssignableUnsafe,
    T3,
    T4,
>(
    a0: &'a mut (T1, T2),
    a1: &(T3, T4),
) -> &'a mut (T1, T2)
where
    LvalueRefUnsafe<Const<T3>>: ConvertibleToUnsafe<T1>,
    LvalueRefUnsafe<Const<T4>>: ConvertibleToUnsafe<T2>,
{
    object_unsafe!(__first, T1, |__this| ConvertibleToUnsafe::convert(
        LvalueRefUnsafe::<Const<T3>>::bind(&raw const a1.0),
        __this
    ));
    object_unsafe!(__second, T2, |__this| ConvertibleToUnsafe::convert(
        LvalueRefUnsafe::<Const<T4>>::bind(&raw const a1.1),
        __this
    ));
    MoveAssignableUnsafe::move_assign(&raw mut a0.0, RvalueRefUnsafe::<T1>::bind(&raw mut __first));
    MoveAssignableUnsafe::move_assign(
        &raw mut a0.1,
        RvalueRefUnsafe::<T2>::bind(&raw mut __second),
    );
    a0
}

unsafe fn f26<
    'a,
    T1: ZeroInitializationUnsafe + MoveAssignableUnsafe,
    T2: ZeroInitializationUnsafe + MoveAssignableUnsafe,
    T3,
    T4,
>(
    a0: &'a mut (T1, T2),
    a1: &mut (T3, T4),
) -> &'a mut (T1, T2)
where
    RvalueRefUnsafe<T3>: ConvertibleToUnsafe<T1>,
    RvalueRefUnsafe<T4>: ConvertibleToUnsafe<T2>,
{
    object_unsafe!(__first, T1, |__this| ConvertibleToUnsafe::convert(
        RvalueRefUnsafe::<T3>::bind(&raw mut a1.0),
        __this
    ));
    object_unsafe!(__second, T2, |__this| ConvertibleToUnsafe::convert(
        RvalueRefUnsafe::<T4>::bind(&raw mut a1.1),
        __this
    ));
    MoveAssignableUnsafe::move_assign(&raw mut a0.0, RvalueRefUnsafe::<T1>::bind(&raw mut __first));
    MoveAssignableUnsafe::move_assign(
        &raw mut a0.1,
        RvalueRefUnsafe::<T2>::bind(&raw mut __second),
    );
    a0
}

fn f27<const T1: usize, T2, T3>(a0: &(T2, T3)) -> *const <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
{
    &*a0.get::<T1>()
}

unsafe fn f28<
    T1: WeaklyEqualityComparableWithUnsafe<T1>,
    T2: WeaklyEqualityComparableWithUnsafe<T2>,
>(
    a0: (T1, T2),
    a1: (T1, T2),
) -> bool {
    !(ConvertibleToUnsafe::<bool>::convert_value(<T1 as WeaklyEqualityComparableWithUnsafe>::equal(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0.0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1.0),
    )) && ConvertibleToUnsafe::<bool>::convert_value(
        <T2 as WeaklyEqualityComparableWithUnsafe>::equal(
            LvalueRefUnsafe::<Const<T2>>::bind(&raw const a0.1),
            LvalueRefUnsafe::<Const<T2>>::bind(&raw const a1.1),
        ),
    ))
}

unsafe fn f29<T1: LessThanComparableUnsafe, T2: LessThanComparableUnsafe>(
    a0: (T1, T2),
    a1: (T1, T2),
) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(<(T1, T2) as LessThanComparableUnsafe>::less(
        LvalueRefUnsafe::<Const<(T1, T2)>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<(T1, T2)>>::bind(&raw const a1),
    ))
}

unsafe fn f30<T1: LessThanComparableUnsafe, T2: LessThanComparableUnsafe>(
    a0: (T1, T2),
    a1: (T1, T2),
) -> bool {
    !ConvertibleToUnsafe::<bool>::convert_value(<(T1, T2) as LessThanComparableUnsafe>::less(
        LvalueRefUnsafe::<Const<(T1, T2)>>::bind(&raw const a1),
        LvalueRefUnsafe::<Const<(T1, T2)>>::bind(&raw const a0),
    ))
}

unsafe fn f31<T1: LessThanComparableUnsafe, T2: LessThanComparableUnsafe>(
    a0: (T1, T2),
    a1: (T1, T2),
) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(<(T1, T2) as LessThanComparableUnsafe>::less(
        LvalueRefUnsafe::<Const<(T1, T2)>>::bind(&raw const a1),
        LvalueRefUnsafe::<Const<(T1, T2)>>::bind(&raw const a0),
    ))
}

unsafe fn f32<T1: LessThanComparableUnsafe, T2: LessThanComparableUnsafe>(
    a0: (T1, T2),
    a1: (T1, T2),
) -> bool {
    !ConvertibleToUnsafe::<bool>::convert_value(<(T1, T2) as LessThanComparableUnsafe>::less(
        LvalueRefUnsafe::<Const<(T1, T2)>>::bind(&raw const a0),
        LvalueRefUnsafe::<Const<(T1, T2)>>::bind(&raw const a1),
    ))
}

unsafe fn f33<
    T1: WeaklyEqualityComparableWithUnsafe<T1>,
    T2: WeaklyEqualityComparableWithUnsafe<T2>,
>(
    a0: (T1, T2),
    a1: (T1, T2),
) -> bool {
    ConvertibleToUnsafe::<bool>::convert_value(<T1 as WeaklyEqualityComparableWithUnsafe>::equal(
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a0.0),
        LvalueRefUnsafe::<Const<T1>>::bind(&raw const a1.0),
    )) && ConvertibleToUnsafe::<bool>::convert_value(
        <T2 as WeaklyEqualityComparableWithUnsafe>::equal(
            LvalueRefUnsafe::<Const<T2>>::bind(&raw const a0.1),
            LvalueRefUnsafe::<Const<T2>>::bind(&raw const a1.1),
        ),
    )
}

unsafe fn f34<
    T1: ConstructibleFromUnsafe<(LvalueRefUnsafe<T3>,)>
        + ZeroInitializationUnsafe
        + MoveConstructibleUnsafe,
    T2: ConstructibleFromUnsafe<(LvalueRefUnsafe<T4>,)>
        + ZeroInitializationUnsafe
        + MoveConstructibleUnsafe,
    T3,
    T4,
>(
    a0: &mut (T3, T4),
) -> (T1, T2) {
    object_unsafe!(__first, T1, |__this| ConstructibleFromUnsafe::construct(
        __this,
        (LvalueRefUnsafe::<T3>::bind(&raw mut a0.0),)
    ));
    object_unsafe!(__second, T2, |__this| ConstructibleFromUnsafe::construct(
        __this,
        (LvalueRefUnsafe::<T4>::bind(&raw mut a0.1),)
    ));
    (
        move_constructed_unsafe(&raw mut __first),
        move_constructed_unsafe(&raw mut __second),
    )
}
