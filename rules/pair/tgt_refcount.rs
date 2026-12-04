// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t1<
    T1: DefaultConstructible + ZeroInitialization,
    T2: DefaultConstructible + ZeroInitialization,
>() -> (Value<T1>, Value<T2>) {
    (
        Rc::new(RefCell::new(<T1>::default_constructed())),
        Rc::new(RefCell::new(<T2>::default_constructed())),
    )
}

fn f2<T1: CopyConstructible + ZeroInitialization, T2: CopyConstructible + ZeroInitialization>(
    a0: (Value<T1>, Value<T2>),
) -> (Value<T1>, Value<T2>) {
    (
        Rc::new(RefCell::new(copy_constructed(a0.0.as_pointer()))),
        Rc::new(RefCell::new(copy_constructed(a0.1.as_pointer()))),
    )
}

fn f7<T1, T2>(a0: T1, a1: T2) -> (Value<T1>, Value<T2>) {
    (Rc::new(RefCell::new(a0)), Rc::new(RefCell::new(a1)))
}

fn f9<T1, T2>(a0: T1, a1: T2) -> (Value<T1>, Value<T2>) {
    (Rc::new(RefCell::new(a0)), Rc::new(RefCell::new(a1)))
}

fn f10<T1, T2>(a0: T1, a1: T2) -> (Value<T1>, Value<T2>) {
    (Rc::new(RefCell::new(a0)), Rc::new(RefCell::new(a1)))
}

fn f12<T1, T2>(a0: &mut (Value<T1>, Value<T2>)) -> (Value<T1>, Value<T2>) {
    (
        Rc::new(RefCell::new(cpp_move!(a0.0.as_pointer()))),
        Rc::new(RefCell::new(cpp_move!(a0.1.as_pointer()))),
    )
}

fn f13<T1: CopyAssignable, T2: CopyAssignable>(
    a0: &mut (Value<T1>, Value<T2>),
    a1: (Value<T1>, Value<T2>),
) -> &mut (Value<T1>, Value<T2>) {
    assign!(a0.0 = a1.0);
    assign!(a0.1 = a1.1);
    a0
}

fn f14<'a, T1: MoveAssignable + ByteRepr, T2: MoveAssignable + ByteRepr>(
    a0: &'a mut (Value<T1>, Value<T2>),
    a1: &mut (Value<T1>, Value<T2>),
) -> &'a mut (Value<T1>, Value<T2>) {
    assign!(a0.0 = RvalueRef(a1.0));
    assign!(a0.1 = RvalueRef(a1.1));
    a0
}

fn f15<T1, T2>(a0: (Value<T1>, Value<T2>)) -> Value<T2> {
    a0.1
}

fn f16<T1, T2>(a0: (Value<T1>, Value<T2>)) -> Value<T1> {
    a0.0
}

fn f17<const T1: usize, T2, T3>(
    a0: (Value<T2>, Value<T3>),
) -> Ptr<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElementValue<T1, Values = (Value<T2>, Value<T3>)>,
{
    a0.get_value::<T1>().as_pointer()
}

fn f19<const T1: usize, T2, T3>(
    a0: (Value<T2>, Value<T3>),
) -> Ptr<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElementValue<T1, Values = (Value<T2>, Value<T3>)>,
{
    a0.get_value::<T1>().as_pointer()
}

fn f21<const T1: usize, T2, T3>(
    a0: (Value<T2>, Value<T3>),
) -> Ptr<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElementValue<T1, Values = (Value<T2>, Value<T3>)>,
{
    a0.get_value::<T1>().as_pointer()
}

fn f23<
    T1: ConstructibleFrom<(RvalueRef<T3>,)> + ZeroInitialization + MoveConstructible,
    T2: ConstructibleFrom<(RvalueRef<T4>,)> + ZeroInitialization + MoveConstructible,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: &mut (Value<T3>, Value<T4>),
) -> (Value<T1>, Value<T2>) {
    object!(__first, T1, |__this| ConstructibleFrom::construct(
        __this,
        (RvalueRef::<T3>::bind(a0.0.as_pointer()),)
    ));
    object!(__second, T2, |__this| ConstructibleFrom::construct(
        __this,
        (RvalueRef::<T4>::bind(a0.1.as_pointer()),)
    ));
    (
        Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
        Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
    )
}

fn f24<
    T1: ConstructibleFrom<(LvalueRef<Const<T3>>,)> + ZeroInitialization + MoveConstructible,
    T2: ConstructibleFrom<(LvalueRef<Const<T4>>,)> + ZeroInitialization + MoveConstructible,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: (Value<T3>, Value<T4>),
) -> (Value<T1>, Value<T2>) {
    object!(__first, T1, |__this| ConstructibleFrom::construct(
        __this,
        (LvalueRef::<Const<T3>>::bind(a0.0.as_pointer()),)
    ));
    object!(__second, T2, |__this| ConstructibleFrom::construct(
        __this,
        (LvalueRef::<Const<T4>>::bind(a0.1.as_pointer()),)
    ));
    (
        Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
        Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
    )
}

fn f25<
    T1: ZeroInitialization + MoveAssignable,
    T2: ZeroInitialization + MoveAssignable,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: &mut (Value<T1>, Value<T2>),
    a1: (Value<T3>, Value<T4>),
) -> &mut (Value<T1>, Value<T2>)
where
    LvalueRef<Const<T3>>: ConvertibleTo<T1>,
    LvalueRef<Const<T4>>: ConvertibleTo<T2>,
{
    object!(__first, T1, |__this| ConvertibleTo::convert(
        LvalueRef::<Const<T3>>::bind(a1.0.as_pointer()),
        __this
    ));
    object!(__second, T2, |__this| ConvertibleTo::convert(
        LvalueRef::<Const<T4>>::bind(a1.1.as_pointer()),
        __this
    ));
    MoveAssignable::move_assign(
        a0.0.as_pointer(),
        RvalueRef::<T1>::bind(__first.as_pointer()),
    );
    MoveAssignable::move_assign(
        a0.1.as_pointer(),
        RvalueRef::<T2>::bind(__second.as_pointer()),
    );
    a0
}

fn f26<
    'a,
    T1: ZeroInitialization + MoveAssignable,
    T2: ZeroInitialization + MoveAssignable,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: &'a mut (Value<T1>, Value<T2>),
    a1: &mut (Value<T3>, Value<T4>),
) -> &'a mut (Value<T1>, Value<T2>)
where
    RvalueRef<T3>: ConvertibleTo<T1>,
    RvalueRef<T4>: ConvertibleTo<T2>,
{
    object!(__first, T1, |__this| ConvertibleTo::convert(
        RvalueRef::<T3>::bind(a1.0.as_pointer()),
        __this
    ));
    object!(__second, T2, |__this| ConvertibleTo::convert(
        RvalueRef::<T4>::bind(a1.1.as_pointer()),
        __this
    ));
    MoveAssignable::move_assign(
        a0.0.as_pointer(),
        RvalueRef::<T1>::bind(__first.as_pointer()),
    );
    MoveAssignable::move_assign(
        a0.1.as_pointer(),
        RvalueRef::<T2>::bind(__second.as_pointer()),
    );
    a0
}

fn f27<const T1: usize, T2, T3>(
    a0: (Value<T2>, Value<T3>),
) -> Ptr<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElementValue<T1, Values = (Value<T2>, Value<T3>)>,
{
    a0.get_value::<T1>().as_pointer()
}

fn f28<T1: WeaklyEqualityComparableWith<T1>, T2: WeaklyEqualityComparableWith<T2>>(
    a0: (Value<T1>, Value<T2>),
    a1: (Value<T1>, Value<T2>),
) -> bool {
    !(ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::equal(
        LvalueRef::<Const<T1>>::bind(a0.0.as_pointer()),
        LvalueRef::<Const<T1>>::bind(a1.0.as_pointer()),
    )) && ConvertibleTo::<bool>::convert_value(<T2 as WeaklyEqualityComparableWith>::equal(
        LvalueRef::<Const<T2>>::bind(a0.1.as_pointer()),
        LvalueRef::<Const<T2>>::bind(a1.1.as_pointer()),
    )))
}

fn f34<
    T1: ConstructibleFrom<(LvalueRef<T3>,)> + ZeroInitialization + MoveConstructible,
    T2: ConstructibleFrom<(LvalueRef<T4>,)> + ZeroInitialization + MoveConstructible,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: &mut (Value<T3>, Value<T4>),
) -> (Value<T1>, Value<T2>) {
    object!(__first, T1, |__this| ConstructibleFrom::construct(
        __this,
        (LvalueRef::<T3>::bind(a0.0.as_pointer()),)
    ));
    object!(__second, T2, |__this| ConstructibleFrom::construct(
        __this,
        (LvalueRef::<T4>::bind(a0.1.as_pointer()),)
    ));
    (
        Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
        Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
    )
}

fn f29<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: Ptr<(Value<T1>, Value<T2>)>,
    a1: Ptr<(Value<T1>, Value<T2>)>,
) -> bool {
    ConvertibleTo::<bool>::convert_value(<(Value<T1>, Value<T2>) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<T1>, Value<T2>)>>::bind(a0),
        LvalueRef::<Const<(Value<T1>, Value<T2>)>>::bind(a1),
    ))
}

fn f30<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: Ptr<(Value<T1>, Value<T2>)>,
    a1: Ptr<(Value<T1>, Value<T2>)>,
) -> bool {
    !ConvertibleTo::<bool>::convert_value(<(Value<T1>, Value<T2>) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<T1>, Value<T2>)>>::bind(a1),
        LvalueRef::<Const<(Value<T1>, Value<T2>)>>::bind(a0),
    ))
}

fn f31<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: Ptr<(Value<T1>, Value<T2>)>,
    a1: Ptr<(Value<T1>, Value<T2>)>,
) -> bool {
    ConvertibleTo::<bool>::convert_value(<(Value<T1>, Value<T2>) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<T1>, Value<T2>)>>::bind(a1),
        LvalueRef::<Const<(Value<T1>, Value<T2>)>>::bind(a0),
    ))
}

fn f32<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: Ptr<(Value<T1>, Value<T2>)>,
    a1: Ptr<(Value<T1>, Value<T2>)>,
) -> bool {
    !ConvertibleTo::<bool>::convert_value(<(Value<T1>, Value<T2>) as LessThanComparable>::less(
        LvalueRef::<Const<(Value<T1>, Value<T2>)>>::bind(a0),
        LvalueRef::<Const<(Value<T1>, Value<T2>)>>::bind(a1),
    ))
}

fn f33<T1: WeaklyEqualityComparableWith<T1>, T2: WeaklyEqualityComparableWith<T2>>(
    a0: (Value<T1>, Value<T2>),
    a1: (Value<T1>, Value<T2>),
) -> bool {
    ConvertibleTo::<bool>::convert_value(<T1 as WeaklyEqualityComparableWith>::equal(
        LvalueRef::<Const<T1>>::bind(a0.0.as_pointer()),
        LvalueRef::<Const<T1>>::bind(a1.0.as_pointer()),
    )) && ConvertibleTo::<bool>::convert_value(<T2 as WeaklyEqualityComparableWith>::equal(
        LvalueRef::<Const<T2>>::bind(a0.1.as_pointer()),
        LvalueRef::<Const<T2>>::bind(a1.1.as_pointer()),
    ))
}
