extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(i32, construct, value)]
#[byte_size(4)]
pub struct Celsius {
    #[offset(0)]
    pub degrees: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(4)]
pub struct Meters {
    #[offset(0)]
    pub value: i32,
}
impl ConversionFunction<i32, LvalueRef<Const<Meters>>> for Meters {
    fn conversion_function(this: LvalueRef<Const<Meters>>, to: Ptr<i32>) {
        let this = &this.as_pointer();
        to.write((*this).with(|__s| __s.value));
        return;
    }
}
impl ImplicitConversionFunction<i32, LvalueRef<Const<Meters>>> for Meters {}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(Celsius, construct, ptr)]
#[byte_size(4)]
pub struct Label {
    #[offset(0)]
    pub id: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(Celsius, construct_1, ptr)]
#[constructible_from_move(Celsius, construct_2, ptr)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    pub taken: i32,
    #[offset(4)]
    pub copied: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(Celsius, construct, value)]
#[byte_size(4)]
pub struct Holder {
    #[offset(0)]
    pub value: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    TriviallyCopyable,
)]
#[constructible_from(i32, construct, value)]
#[byte_size(4)]
pub struct Fallback {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<()> for Fallback {
    fn constructor(this: &Ptr<Self>, _: ()) {
        {
            FallbackImpl::construct(this, -1_i32);
        }
    }
}
impl Default for Fallback {
    fn default() -> Self {
        {
            {
                let __v: Value<Fallback> = Rc::new(RefCell::new(<Fallback>::zero_init()));
                FallbackImpl::construct(&__v.as_pointer(), -1_i32);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub hits: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(Counter, construct, mut_ptr)]
#[byte_size(4)]
pub struct Observer {
    #[offset(0)]
    pub seen: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(Celsius, construct, ptr)]
#[byte_size(4)]
pub struct Tag {
    #[offset(0)]
    pub code: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(Ptr< i8 > , construct, value)]
#[byte_size(4)]
pub struct Name {
    #[offset(0)]
    pub len: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let widened: Value<(Value<i64>, Value<u32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((-1_i32 as i64))),
        Rc::new(RefCell::new(2_u32)),
    )));
    assert!(({ ((*(*widened.borrow()).0.borrow()) == -1_i64) }));
    assert!(({ ((*(*widened.borrow()).1.borrow()) == 2_u32) }));
    let from_ints: Value<(Value<Celsius>, Value<Celsius>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
            CelsiusImpl::construct(&__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
            CelsiusImpl::construct(&__v.as_pointer(), 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    assert!(({ (*(*from_ints.borrow()).0.borrow()).degrees } == 1));
    assert!(({ (*(*from_ints.borrow()).1.borrow()).degrees } == 2));
    let m: Value<Meters> = Rc::new(RefCell::new(Meters { value: 7 }));
    let from_operators: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
            Meters::conversion_function(
                LvalueRef::bind(m.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new(
            ({
                let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
                Meters::conversion_function(
                    LvalueRef::bind(m.as_pointer()),
                    Ptr::clone(&__v.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } as i64),
        )),
    )));
    assert!(({ ((*(*from_operators.borrow()).0.borrow()) == 7) }));
    assert!(({ ((*(*from_operators.borrow()).1.borrow()) == 7_i64) }));
    let from_moved_pair: Value<(Value<i64>, Value<f64>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new(3)),
            Rc::new(RefCell::new(4)),
        )))
        .as_pointer(),)
        {
            (__tmp_0,) => {
                let __first: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
                ConstructibleFrom::constructor(
                    &__first.as_pointer(),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).0.as_pointer(),
                    ),),
                );
                let __second: Value<f64> = Rc::new(RefCell::new(<f64>::zero_init()));
                ConstructibleFrom::constructor(
                    &__second.as_pointer(),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).1.as_pointer(),
                    ),),
                );
                (__first, __second)
            }
        },
    ));
    assert!(({ ((*(*from_moved_pair.borrow()).0.borrow()) == 3_i64) }));
    assert!(({ ((*(*from_moved_pair.borrow()).1.borrow()) == 4_f64) }));
    let ints: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(5)),
        Rc::new(RefCell::new(6)),
    )));
    let from_copied_pair: Value<(Value<Celsius>, Value<i64>)> = Rc::new(RefCell::new({
        let __first: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*ints.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*ints.borrow()).1.as_pointer(),
            ),),
        );
        (__first, __second)
    }));
    assert!(({ (*(*from_copied_pair.borrow()).0.borrow()).degrees } == 5));
    assert!(({ ((*(*from_copied_pair.borrow()).1.borrow()) == 6_i64) }));
    let meters: Value<(Value<Meters>, Value<Meters>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((Meters { value: 8 }))),
        Rc::new(RefCell::new((Meters { value: 9 }))),
    )));
    let from_operator_pair: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new({
        let __first: Value<i32> = Rc::new(RefCell::new(<i32>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<Meters>>::bind(
                (*meters.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<i32> = Rc::new(RefCell::new(<i32>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<Meters>>::bind(
                (*meters.borrow()).1.as_pointer(),
            ),),
        );
        (__first, __second)
    }));
    assert!(({ ((*(*from_operator_pair.borrow()).0.borrow()) == 8) }));
    assert!(({ ((*(*from_operator_pair.borrow()).1.borrow()) == 9) }));
    let celsius: Value<(Value<Celsius>, Value<Celsius>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
            CelsiusImpl::construct(&__v.as_pointer(), 10);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
            CelsiusImpl::construct(&__v.as_pointer(), 11);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    let from_record_pair: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new({
        let __first: Value<Label> = Rc::new(RefCell::new(<Label>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).1.as_pointer(),
            ),),
        );
        (__first, __second)
    }));
    assert!(({ (*(*from_record_pair.borrow()).0.borrow()).id } == 10));
    assert!(({ (*(*from_record_pair.borrow()).1.borrow()).copied } == 11));
    assert!(({ (*(*from_record_pair.borrow()).1.borrow()).taken } == 0));
    let from_moved_record_pair: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
                CelsiusImpl::construct(&__v.as_pointer(), 12);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
                CelsiusImpl::construct(&__v.as_pointer(), 13);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
        )))
        .as_pointer(),)
        {
            (__tmp_1,) => {
                let __first: Value<Label> = Rc::new(RefCell::new(<Label>::zero_init()));
                ConstructibleFrom::constructor(
                    &__first.as_pointer(),
                    (RvalueRef::<Celsius>::bind(
                        (*__tmp_1.upgrade().deref()).0.as_pointer(),
                    ),),
                );
                let __second: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
                ConstructibleFrom::constructor(
                    &__second.as_pointer(),
                    (RvalueRef::<Celsius>::bind(
                        (*__tmp_1.upgrade().deref()).1.as_pointer(),
                    ),),
                );
                (__first, __second)
            }
        },
    ));
    assert!(({ (*(*from_moved_record_pair.borrow()).0.borrow()).id } == 12));
    assert!(({ (*(*from_moved_record_pair.borrow()).1.borrow()).taken } == 13));
    assert!(({ (*(*from_moved_record_pair.borrow()).1.borrow()).copied } == 0));
    let from_by_value_pair: Value<(Value<Holder>, Value<Holder>)> = Rc::new(RefCell::new({
        let __first: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).1.as_pointer(),
            ),),
        );
        (__first, __second)
    }));
    assert!(({ (*(*from_by_value_pair.borrow()).0.borrow()).value } == 10));
    assert!(({ (*(*from_by_value_pair.borrow()).1.borrow()).value } == 11));
    let from_moved_by_value_pair: Value<(Value<Holder>, Value<Holder>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
                CelsiusImpl::construct(&__v.as_pointer(), 14);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
                CelsiusImpl::construct(&__v.as_pointer(), 15);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
        )))
        .as_pointer(),)
        {
            (__tmp_2,) => {
                let __first: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
                ConstructibleFrom::constructor(
                    &__first.as_pointer(),
                    (RvalueRef::<Celsius>::bind(
                        (*__tmp_2.upgrade().deref()).0.as_pointer(),
                    ),),
                );
                let __second: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
                ConstructibleFrom::constructor(
                    &__second.as_pointer(),
                    (RvalueRef::<Celsius>::bind(
                        (*__tmp_2.upgrade().deref()).1.as_pointer(),
                    ),),
                );
                (__first, __second)
            }
        },
    ));
    assert!(({ (*(*from_moved_by_value_pair.borrow()).0.borrow()).value } == 14));
    assert!(({ (*(*from_moved_by_value_pair.borrow()).1.borrow()).value } == 15));
    object!(defaulted, Fallback(-1_i32));
    assert!(({ (*defaulted.borrow()).value } == -1_i32));
    let from_defaulted_ctor: Value<(Value<Fallback>, Value<i64>)> = Rc::new(RefCell::new({
        let __first: Value<Fallback> = Rc::new(RefCell::new(<Fallback>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*ints.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*ints.borrow()).1.as_pointer(),
            ),),
        );
        (__first, __second)
    }));
    assert!(({ (*(*from_defaulted_ctor.borrow()).0.borrow()).value } == 5));
    assert!(({ ((*(*from_defaulted_ctor.borrow()).1.borrow()) == 6_i64) }));
    let counter: Value<Counter> = Rc::new(RefCell::new(Counter { hits: 3 }));
    let forwarded_mutable_ref: Value<(Value<Observer>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Observer> = Rc::new(RefCell::new(<Observer>::zero_init()));
            ObserverImpl::construct(&__v.as_pointer(), counter.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new(0)),
    )));
    assert!(({ (*(*forwarded_mutable_ref.borrow()).0.borrow()).seen } == 3));
    assert!(({ (*counter.borrow()).hits } == 4));
    let from_template_ctor: Value<(Value<Tag>, Value<Tag>)> = Rc::new(RefCell::new({
        let __first: Value<Tag> = Rc::new(RefCell::new(<Tag>::zero_init()));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<Tag> = Rc::new(RefCell::new(<Tag>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<Celsius>>::bind(
                (*celsius.borrow()).1.as_pointer(),
            ),),
        );
        (__first, __second)
    }));
    assert!(({ (*(*from_template_ctor.borrow()).0.borrow()).code } == 110));
    assert!(({ (*(*from_template_ctor.borrow()).1.borrow()).code } == 111));
    object!(lvalue_source, Celsius(16));
    object!(moved_source, Celsius(17));
    let forwarded_records: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Label> = Rc::new(RefCell::new(<Label>::zero_init()));
            LabelImpl::construct(&__v.as_pointer(), lvalue_source.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
            OwnerImpl::construct_2(&__v.as_pointer(), moved_source.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    assert!(({ (*(*forwarded_records.borrow()).0.borrow()).id } == 16));
    assert!(({ (*(*forwarded_records.borrow()).1.borrow()).taken } == 17));
    assert!(({ (*(*forwarded_records.borrow()).1.borrow()).copied } == 0));
    let from_string_literals: Value<(Value<Name>, Value<Name>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Name> = Rc::new(RefCell::new(<Name>::zero_init()));
            NameImpl::construct(&__v.as_pointer(), Ptr::<i8>::from_string_literal(b"ab"));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Name> = Rc::new(RefCell::new(<Name>::zero_init()));
            NameImpl::construct(&__v.as_pointer(), Ptr::<i8>::from_string_literal(b"cde"));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    assert!(({ (*(*from_string_literals.borrow()).0.borrow()).len } == 2));
    assert!(({ (*(*from_string_literals.borrow()).1.borrow()).len } == 3));
    return 0;
}
pub trait CelsiusImpl {
    fn construct(&self, d: i32);
}
impl CelsiusImpl for Ptr<Celsius> {
    fn construct(&self, mut d: i32) {
        field!((*self), degrees).write(d);
    }
}
pub trait FallbackImpl {
    fn construct(&self, v: i32);
}
impl FallbackImpl for Ptr<Fallback> {
    fn construct(&self, mut v: i32) {
        field!((*self), value).write(v);
    }
}
pub trait HolderImpl {
    fn construct(&self, c: Celsius);
}
impl HolderImpl for Ptr<Holder> {
    fn construct(&self, mut c: Celsius) {
        field!((*self), value).write(c.degrees);
    }
}
pub trait LabelImpl {
    fn construct(&self, c: Ptr<Celsius>);
}
impl LabelImpl for Ptr<Label> {
    fn construct(&self, c: Ptr<Celsius>) {
        field!((*self), id).write(c.with(|__s| __s.degrees));
    }
}
pub trait NameImpl {
    fn construct(&self, s: Ptr<i8>);
}
impl NameImpl for Ptr<Name> {
    fn construct(&self, mut s: Ptr<i8>) {
        field!((*self), len).write(0);
        'loop_: while ((elem!(s, (*self).with(|__s| __s.len)).read()) != 0) {
            field!((*self), len).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
}
pub trait ObserverImpl {
    fn construct(&self, c: Ptr<Counter>);
}
impl ObserverImpl for Ptr<Observer> {
    fn construct(&self, c: Ptr<Counter>) {
        field!((*self), seen).write(c.with(|__s| __s.hits));
        field!(c, hits).with_mut(|__v| __v.postfix_inc());
    }
}
pub trait OwnerImpl {
    fn construct_1(&self, c: Ptr<Celsius>);
    fn construct_2(&self, c: Ptr<Celsius>);
}
impl OwnerImpl for Ptr<Owner> {
    fn construct_1(&self, c: Ptr<Celsius>) {
        field!((*self), taken).write(0);
        field!((*self), copied).write(c.with(|__s| __s.degrees));
    }
    fn construct_2(&self, c: Ptr<Celsius>) {
        field!((*self), taken).write(c.with(|__s| __s.degrees));
        field!((*self), copied).write(0);
    }
}
pub trait TagImpl {
    fn construct(&self, u: Ptr<Celsius>);
}
impl TagImpl for Ptr<Tag> {
    fn construct(&self, u: Ptr<Celsius>) {
        field!((*self), code).write((u.with(|__s| __s.degrees) + 100));
    }
}
pub fn __cpp2rust_init_globals() {}
