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

fn f2<T1: CopyConstructible, T2: CopyConstructible>(
    ret: Ptr<(Value<T1>, Value<T2>)>,
    a0: (Value<T1>, Value<T2>),
) {
    Constructor::construct(
        ret.with(|__p| __p.0.as_pointer()),
        (a0.0.as_pointer().bind_lvalue_const(),),
    );
    Constructor::construct(
        ret.with(|__p| __p.1.as_pointer()),
        (a0.1.as_pointer().bind_lvalue_const(),),
    );
}

fn f7<T1: ByteRepr, T2: ByteRepr>(ret: Ptr<(Value<T1>, Value<T2>)>, a0: T1, a1: T2) {
    ret.write((Rc::new(RefCell::new(a0)), Rc::new(RefCell::new(a1))))
}

fn f9<T1: ByteRepr, T2: ByteRepr>(ret: Ptr<(Value<T1>, Value<T2>)>, a0: T1, a1: T2) {
    ret.write((Rc::new(RefCell::new(a0)), Rc::new(RefCell::new(a1))))
}

fn f10<T1: ByteRepr, T2: ByteRepr>(ret: Ptr<(Value<T1>, Value<T2>)>, a0: T1, a1: T2) {
    ret.write((Rc::new(RefCell::new(a0)), Rc::new(RefCell::new(a1))))
}

fn f12<T1: MoveConstructible, T2: MoveConstructible>(
    ret: Ptr<(Value<T1>, Value<T2>)>,
    a0: &mut (Value<T1>, Value<T2>),
) {
    Constructor::construct(
        ret.with(|__p| __p.0.as_pointer()),
        (a0.0.as_pointer().bind_rvalue(),),
    );
    Constructor::construct(
        ret.with(|__p| __p.1.as_pointer()),
        (a0.1.as_pointer().bind_rvalue(),),
    );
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

fn f17<const T1: usize, T2: ByteRepr, T3: ByteRepr>(
    a0: (Value<T2>, Value<T3>),
) -> Ptr<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElementValue<T1, Values = (Value<T2>, Value<T3>)>,
    <(T2, T3) as TupleElement<T1>>::Type: ByteRepr,
{
    a0.get_value::<T1>().as_pointer()
}

fn f19<const T1: usize, T2: ByteRepr, T3: ByteRepr>(
    a0: (Value<T2>, Value<T3>),
) -> Ptr<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElementValue<T1, Values = (Value<T2>, Value<T3>)>,
    <(T2, T3) as TupleElement<T1>>::Type: ByteRepr,
{
    a0.get_value::<T1>().as_pointer()
}

fn f21<const T1: usize, T2: ByteRepr, T3: ByteRepr>(
    a0: (Value<T2>, Value<T3>),
) -> Ptr<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElementValue<T1, Values = (Value<T2>, Value<T3>)>,
    <(T2, T3) as TupleElement<T1>>::Type: ByteRepr,
{
    a0.get_value::<T1>().as_pointer()
}

fn f23<
    T1: Constructor<(RvalueRef<T3>,)> + ByteRepr,
    T2: Constructor<(RvalueRef<T4>,)> + ByteRepr,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    ret: Ptr<(Value<T1>, Value<T2>)>,
    a0: &mut (Value<T3>, Value<T4>),
) {
    T1::construct(
        ret.with(|__p| __p.0.as_pointer()),
        (a0.0.as_pointer().bind_rvalue(),),
    );
    T2::construct(
        ret.with(|__p| __p.1.as_pointer()),
        (a0.1.as_pointer().bind_rvalue(),),
    );
}

fn f24<
    T1: Constructor<(LvalueRef<Const<T3>>,)> + ByteRepr,
    T2: Constructor<(LvalueRef<Const<T4>>,)> + ByteRepr,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    ret: Ptr<(Value<T1>, Value<T2>)>,
    a0: (Value<T3>, Value<T4>),
) {
    T1::construct(
        ret.with(|__p| __p.0.as_pointer()),
        (a0.0.as_pointer().bind_lvalue_const(),),
    );
    T2::construct(
        ret.with(|__p| __p.1.as_pointer()),
        (a0.1.as_pointer().bind_lvalue_const(),),
    );
}

fn f25<
    T1: AssignableFrom<LvalueRef<Const<T3>>>,
    T2: AssignableFrom<LvalueRef<Const<T4>>>,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: &mut (Value<T1>, Value<T2>),
    a1: (Value<T3>, Value<T4>),
) -> &mut (Value<T1>, Value<T2>) {
    T1::assign_from(
        a0.0.as_pointer().bind_lvalue(),
        a1.0.as_pointer().bind_lvalue_const(),
    );
    T2::assign_from(
        a0.1.as_pointer().bind_lvalue(),
        a1.1.as_pointer().bind_lvalue_const(),
    );
    a0
}

fn f26<
    'a,
    T1: AssignableFrom<RvalueRef<T3>>,
    T2: AssignableFrom<RvalueRef<T4>>,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: &'a mut (Value<T1>, Value<T2>),
    a1: &mut (Value<T3>, Value<T4>),
) -> &'a mut (Value<T1>, Value<T2>) {
    T1::assign_from(
        a0.0.as_pointer().bind_lvalue(),
        a1.0.as_pointer().bind_rvalue(),
    );
    T2::assign_from(
        a0.1.as_pointer().bind_lvalue(),
        a1.1.as_pointer().bind_rvalue(),
    );
    a0
}

fn f27<const T1: usize, T2: ByteRepr, T3: ByteRepr>(
    a0: (Value<T2>, Value<T3>),
) -> Ptr<<(T2, T3) as TupleElement<T1>>::Type>
where
    (T2, T3): TupleElementValue<T1, Values = (Value<T2>, Value<T3>)>,
    <(T2, T3) as TupleElement<T1>>::Type: ByteRepr,
{
    a0.get_value::<T1>().as_pointer()
}

fn f28<T1: Cpp17EqualityComparable<T1>, T2: Cpp17EqualityComparable<T2>>(
    a0: (Value<T1>, Value<T2>),
    a1: (Value<T1>, Value<T2>),
) -> bool {
    !(Cpp17EqualityComparable::is_equal(
        a0.0.as_pointer().bind_lvalue_const(),
        a1.0.as_pointer().bind_lvalue_const(),
    ) && Cpp17EqualityComparable::is_equal(
        a0.1.as_pointer().bind_lvalue_const(),
        a1.1.as_pointer().bind_lvalue_const(),
    ))
}

fn f34<
    T1: Constructor<(LvalueRef<T3>,)> + ByteRepr,
    T2: Constructor<(LvalueRef<T4>,)> + ByteRepr,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    ret: Ptr<(Value<T1>, Value<T2>)>,
    a0: &mut (Value<T3>, Value<T4>),
) {
    T1::construct(
        ret.with(|__p| __p.0.as_pointer()),
        (a0.0.as_pointer().bind_lvalue(),),
    );
    T2::construct(
        ret.with(|__p| __p.1.as_pointer()),
        (a0.1.as_pointer().bind_lvalue(),),
    );
}

fn f29<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: LvalueRef<Const<(Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<(Value<T1>, Value<T2>)>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

fn f30<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: LvalueRef<Const<(Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<(Value<T1>, Value<T2>)>>,
) -> bool {
    !LessThanComparable::is_less(a1, a0)
}

fn f31<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: LvalueRef<Const<(Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<(Value<T1>, Value<T2>)>>,
) -> bool {
    LessThanComparable::is_less(a1, a0)
}

fn f32<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: LvalueRef<Const<(Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<(Value<T1>, Value<T2>)>>,
) -> bool {
    !LessThanComparable::is_less(a0, a1)
}

fn f33<T1: Cpp17EqualityComparable<T1>, T2: Cpp17EqualityComparable<T2>>(
    a0: (Value<T1>, Value<T2>),
    a1: (Value<T1>, Value<T2>),
) -> bool {
    Cpp17EqualityComparable::is_equal(
        a0.0.as_pointer().bind_lvalue_const(),
        a1.0.as_pointer().bind_lvalue_const(),
    ) && Cpp17EqualityComparable::is_equal(
        a0.1.as_pointer().bind_lvalue_const(),
        a1.1.as_pointer().bind_lvalue_const(),
    )
}

fn f35<T1: DefaultConstructible + ByteRepr, T2: DefaultConstructible + ByteRepr>(
    ret: Ptr<(Value<T1>, Value<T2>)>,
) {
    Constructor::construct(ret, ())
}
