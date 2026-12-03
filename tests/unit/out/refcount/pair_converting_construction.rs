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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(value(i32))]
#[byte_size(4)]
pub struct Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl ConstructibleFrom<(i32,)> for Celsius {
    fn constructor(this: Ptr<Self>, (mut d,): (i32,)) {
        field!(this, degrees).write(d);
    }
}
impl ConvertibleTo<Celsius> for i32 {}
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
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(i32, const_lvalue_ref)]
#[byte_size(4)]
pub struct Meters {
    #[offset(0)]
    pub value: i32,
}
impl ConversionFunction<i32, LvalueRef<Const<Meters>>> for Meters {
    fn conversion_function(this: LvalueRef<Const<Meters>>, to: Ptr<i32>) {
        let this = this.as_pointer();
        to.write(this.with(|__s| __s.value));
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(const_lvalue_ref(Celsius))]
#[byte_size(4)]
pub struct Label {
    #[offset(0)]
    pub id: i32,
}
impl ConstructibleFrom<(LvalueRef<Const<Celsius>>,)> for Label {
    fn constructor(this: Ptr<Self>, (c,): (LvalueRef<Const<Celsius>>,)) {
        let c = c.as_pointer();
        field!(this, id).write(c.with(|__s| __s.degrees));
    }
}
impl ConvertibleTo<Label> for LvalueRef<Const<Celsius>> {}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(const_lvalue_ref(Celsius))]
#[constructor(rvalue_ref(Celsius))]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    pub taken: i32,
    #[offset(4)]
    pub copied: i32,
}
impl ConstructibleFrom<(LvalueRef<Const<Celsius>>,)> for Owner {
    fn constructor(this: Ptr<Self>, (c,): (LvalueRef<Const<Celsius>>,)) {
        let c = c.as_pointer();
        field!(this, taken).write(0);
        field!(this, copied).write(c.with(|__s| __s.degrees));
    }
}
impl ConvertibleTo<Owner> for LvalueRef<Const<Celsius>> {}
impl ConstructibleFrom<(RvalueRef<Celsius>,)> for Owner {
    fn constructor(this: Ptr<Self>, (c,): (RvalueRef<Celsius>,)) {
        let c = c.as_pointer();
        field!(this, taken).write(c.with(|__s| __s.degrees));
        field!(this, copied).write(0);
    }
}
impl ConvertibleTo<Owner> for RvalueRef<Celsius> {}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(value(Celsius))]
#[byte_size(4)]
pub struct Holder {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(Celsius,)> for Holder {
    fn constructor(this: Ptr<Self>, (mut c,): (Celsius,)) {
        field!(this, value).write(c.degrees);
    }
}
impl ConvertibleTo<Holder> for Celsius {}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(value(i32))]
#[byte_size(4)]
pub struct Fallback {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for Fallback {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, value).write(v);
    }
}
impl ConvertibleTo<Fallback> for i32 {}
impl ConstructibleFrom<()> for Fallback {
    fn constructor(this: Ptr<Self>, _: ()) {
        {
            <Fallback as ConstructibleFrom<(i32,)>>::constructor(this.clone(), (-1_i32,));
        }
    }
}
impl Default for Fallback {
    fn default() -> Self {
        {
            {
                let __v: Value<Fallback> = Rc::new(RefCell::new(<Fallback>::zero_init()));
                <Fallback as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (-1_i32,));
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
    Conversions,
)]
#[conversions(copy, move)]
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(lvalue_ref(Counter))]
#[byte_size(4)]
pub struct Observer {
    #[offset(0)]
    pub seen: i32,
}
impl ConstructibleFrom<(LvalueRef<Counter>,)> for Observer {
    fn constructor(this: Ptr<Self>, (c,): (LvalueRef<Counter>,)) {
        let c = c.as_pointer();
        field!(this, seen).write(c.with(|__s| __s.hits));
        field!(c, hits).with_mut(|__v| __v.postfix_inc());
    }
}
impl ConvertibleTo<Observer> for LvalueRef<Counter> {}
impl ConstructibleFrom<(LvalueRef<Const<Celsius>>,)> for Tag {
    fn constructor(this: Ptr<Self>, (u,): (LvalueRef<Const<Celsius>>,)) {
        let u = u.as_pointer();
        field!(this, code).write((u.with(|__s| __s.degrees) + 100));
    }
}
impl ConvertibleTo<Tag> for LvalueRef<Const<Celsius>> {}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(const_lvalue_ref(Celsius))]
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(value(Ptr< i8 > ))]
#[byte_size(4)]
pub struct Name {
    #[offset(0)]
    pub len: i32,
}
impl ConstructibleFrom<(Ptr<i8>,)> for Name {
    fn constructor(this: Ptr<Self>, (mut s,): (Ptr<i8>,)) {
        field!(this, len).write(0);
        'loop_: while ((elem!(s, this.with(|__s| __s.len)).read()) != 0) {
            field!(this, len).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
}
impl ConvertibleTo<Name> for Ptr<i8> {}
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
            <Celsius as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (1,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
            <Celsius as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (2,));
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
                <LvalueRef<Const<Meters>>>::bind(m.as_pointer()),
                Ptr::clone(&__v.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new(
            ({
                let __v: Value<i32> = Rc::new(RefCell::new(0_i32));
                Meters::conversion_function(
                    <LvalueRef<Const<Meters>>>::bind(m.as_pointer()),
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
                object!(__first, i64, |__this| Conversions::construct(
                    __this,
                    &[overload::Arg::rvalue(
                        (*__tmp_0.upgrade().deref()).0.as_pointer()
                    )]
                ));
                object!(__second, f64, |__this| Conversions::construct(
                    __this,
                    &[overload::Arg::rvalue(
                        (*__tmp_0.upgrade().deref()).1.as_pointer()
                    )]
                ));
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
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
        object!(__first, Celsius, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue((*ints.borrow()).0.as_pointer())]
        ));
        object!(__second, i64, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue((*ints.borrow()).1.as_pointer())]
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_copied_pair.borrow()).0.borrow()).degrees } == 5));
    assert!(({ ((*(*from_copied_pair.borrow()).1.borrow()) == 6_i64) }));
    let meters: Value<(Value<Meters>, Value<Meters>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((Meters { value: 8 }))),
        Rc::new(RefCell::new((Meters { value: 9 }))),
    )));
    let from_operator_pair: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new({
        object!(__first, i32, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue(
                (*meters.borrow()).0.as_pointer()
            )]
        ));
        object!(__second, i32, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue(
                (*meters.borrow()).1.as_pointer()
            )]
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ ((*(*from_operator_pair.borrow()).0.borrow()) == 8) }));
    assert!(({ ((*(*from_operator_pair.borrow()).1.borrow()) == 9) }));
    let celsius: Value<(Value<Celsius>, Value<Celsius>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
            <Celsius as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (10,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
            <Celsius as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (11,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    let from_record_pair: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new({
        object!(__first, Label, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue(
                (*celsius.borrow()).0.as_pointer()
            )]
        ));
        object!(__second, Owner, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue(
                (*celsius.borrow()).1.as_pointer()
            )]
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_record_pair.borrow()).0.borrow()).id } == 10));
    assert!(({ (*(*from_record_pair.borrow()).1.borrow()).copied } == 11));
    assert!(({ (*(*from_record_pair.borrow()).1.borrow()).taken } == 0));
    let from_moved_record_pair: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
                <Celsius as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (12,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
                <Celsius as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (13,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
        )))
        .as_pointer(),)
        {
            (__tmp_1,) => {
                object!(__first, Label, |__this| Conversions::construct(
                    __this,
                    &[overload::Arg::rvalue(
                        (*__tmp_1.upgrade().deref()).0.as_pointer()
                    )]
                ));
                object!(__second, Owner, |__this| Conversions::construct(
                    __this,
                    &[overload::Arg::rvalue(
                        (*__tmp_1.upgrade().deref()).1.as_pointer()
                    )]
                ));
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    assert!(({ (*(*from_moved_record_pair.borrow()).0.borrow()).id } == 12));
    assert!(({ (*(*from_moved_record_pair.borrow()).1.borrow()).taken } == 13));
    assert!(({ (*(*from_moved_record_pair.borrow()).1.borrow()).copied } == 0));
    let from_by_value_pair: Value<(Value<Holder>, Value<Holder>)> = Rc::new(RefCell::new({
        object!(__first, Holder, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue(
                (*celsius.borrow()).0.as_pointer()
            )]
        ));
        object!(__second, Holder, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue(
                (*celsius.borrow()).1.as_pointer()
            )]
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_by_value_pair.borrow()).0.borrow()).value } == 10));
    assert!(({ (*(*from_by_value_pair.borrow()).1.borrow()).value } == 11));
    let from_moved_by_value_pair: Value<(Value<Holder>, Value<Holder>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
                <Celsius as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (14,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
            Rc::new(RefCell::new({
                let __v: Value<Celsius> = Rc::new(RefCell::new(<Celsius>::zero_init()));
                <Celsius as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (15,));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })),
        )))
        .as_pointer(),)
        {
            (__tmp_2,) => {
                object!(__first, Holder, |__this| Conversions::construct(
                    __this,
                    &[overload::Arg::rvalue(
                        (*__tmp_2.upgrade().deref()).0.as_pointer()
                    )]
                ));
                object!(__second, Holder, |__this| Conversions::construct(
                    __this,
                    &[overload::Arg::rvalue(
                        (*__tmp_2.upgrade().deref()).1.as_pointer()
                    )]
                ));
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    assert!(({ (*(*from_moved_by_value_pair.borrow()).0.borrow()).value } == 14));
    assert!(({ (*(*from_moved_by_value_pair.borrow()).1.borrow()).value } == 15));
    object!(defaulted, Fallback, (i32,), (-1_i32,));
    assert!(({ (*defaulted.borrow()).value } == -1_i32));
    let from_defaulted_ctor: Value<(Value<Fallback>, Value<i64>)> = Rc::new(RefCell::new({
        object!(__first, Fallback, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue((*ints.borrow()).0.as_pointer())]
        ));
        object!(__second, i64, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue((*ints.borrow()).1.as_pointer())]
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_defaulted_ctor.borrow()).0.borrow()).value } == 5));
    assert!(({ ((*(*from_defaulted_ctor.borrow()).1.borrow()) == 6_i64) }));
    let counter: Value<Counter> = Rc::new(RefCell::new(Counter { hits: 3 }));
    let forwarded_mutable_ref: Value<(Value<Observer>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Observer> = Rc::new(RefCell::new(<Observer>::zero_init()));
            <Observer as ConstructibleFrom<(LvalueRef<Counter>,)>>::constructor(
                __v.as_pointer(),
                (LvalueRef::bind(counter.as_pointer()),),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new(0)),
    )));
    assert!(({ (*(*forwarded_mutable_ref.borrow()).0.borrow()).seen } == 3));
    assert!(({ (*counter.borrow()).hits } == 4));
    let from_template_ctor: Value<(Value<Tag>, Value<Tag>)> = Rc::new(RefCell::new({
        object!(__first, Tag, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue(
                (*celsius.borrow()).0.as_pointer()
            )]
        ));
        object!(__second, Tag, |__this| Conversions::construct(
            __this,
            &[overload::Arg::const_lvalue(
                (*celsius.borrow()).1.as_pointer()
            )]
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    assert!(({ (*(*from_template_ctor.borrow()).0.borrow()).code } == 110));
    assert!(({ (*(*from_template_ctor.borrow()).1.borrow()).code } == 111));
    object!(lvalue_source, Celsius, (i32,), (16,));
    object!(moved_source, Celsius, (i32,), (17,));
    let forwarded_records: Value<(Value<Label>, Value<Owner>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Label> = Rc::new(RefCell::new(<Label>::zero_init()));
            <Label as ConstructibleFrom<(LvalueRef<Const<Celsius>>,)>>::constructor(
                __v.as_pointer(),
                (LvalueRef::bind(lvalue_source.as_pointer()),),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
            <Owner as ConstructibleFrom<(RvalueRef<Celsius>,)>>::constructor(
                __v.as_pointer(),
                (RvalueRef::bind(moved_source.as_pointer()),),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    assert!(({ (*(*forwarded_records.borrow()).0.borrow()).id } == 16));
    assert!(({ (*(*forwarded_records.borrow()).1.borrow()).taken } == 17));
    assert!(({ (*(*forwarded_records.borrow()).1.borrow()).copied } == 0));
    let from_string_literals: Value<(Value<Name>, Value<Name>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Name> = Rc::new(RefCell::new(<Name>::zero_init()));
            <Name as ConstructibleFrom<(Ptr<i8>,)>>::constructor(
                __v.as_pointer(),
                (Ptr::<i8>::from_string_literal(b"ab"),),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Name> = Rc::new(RefCell::new(<Name>::zero_init()));
            <Name as ConstructibleFrom<(Ptr<i8>,)>>::constructor(
                __v.as_pointer(),
                (Ptr::<i8>::from_string_literal(b"cde"),),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    assert!(({ (*(*from_string_literals.borrow()).0.borrow()).len } == 2));
    assert!(({ (*(*from_string_literals.borrow()).1.borrow()).len } == 3));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
