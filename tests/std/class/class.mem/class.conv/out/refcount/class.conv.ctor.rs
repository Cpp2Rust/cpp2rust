extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl p1_template_constructor_from_own_type_Probe {
    pub fn construct_1(this: Ptr<Self>, u: Ptr<p1_template_constructor_from_own_type_Probe>) {
        field!(this, value).write((u.with(|__s| __s.value) + 1));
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
    ConstructibleFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(i32, construct_2, value)]
#[byte_size(4)]
pub struct p1_template_constructor_from_own_type_Probe {
    #[offset(0)]
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub fn construct_2(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
pub fn test_0() {
    object!(
        probe,
        p1_template_constructor_from_own_type_Probe::construct_2(22)
    );
    object!(
        converted,
        p1_template_constructor_from_own_type_Probe::construct_1(probe.as_pointer())
    );
    assert!(({ (*converted.borrow()).value } == 23));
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
#[constructible_from(i32, construct, value)]
#[byte_size(4)]
pub struct p1_implicit_conversion_by_constructor_Meters {
    #[offset(0)]
    pub value: i32,
}
pub fn test_1() {
    let mut m: p1_implicit_conversion_by_constructor_Meters = {
        let __v: Value<p1_implicit_conversion_by_constructor_Meters> = Rc::new(RefCell::new(
            <p1_implicit_conversion_by_constructor_Meters>::zero_init(),
        ));
        p1_implicit_conversion_by_constructor_MetersImpl::construct(&__v.as_pointer(), 5);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((m.value == 5));
    let source: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(3)),
        Rc::new(RefCell::new(4)),
    )));
    let copied: Value<(
        Value<p1_implicit_conversion_by_constructor_Meters>,
        Value<i64>,
    )> = Rc::new(RefCell::new({
        let __first: Value<p1_implicit_conversion_by_constructor_Meters> = Rc::new(RefCell::new(
            <p1_implicit_conversion_by_constructor_Meters>::zero_init(),
        ));
        ConstructibleFrom::constructor(
            &__first.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*source.borrow()).0.as_pointer(),
            ),),
        );
        let __second: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
        ConstructibleFrom::constructor(
            &__second.as_pointer(),
            (LvalueRef::<Const<i32>>::bind(
                (*source.borrow()).1.as_pointer(),
            ),),
        );
        (__first, __second)
    }));
    assert!(
        ({
            ({ (*(*copied.borrow()).0.borrow()).value } == 3)
                && ((*(*copied.borrow()).1.borrow()) == 4_i64)
        })
    );
    let moved: Value<(
        Value<p1_implicit_conversion_by_constructor_Meters>,
        Value<i64>,
    )> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new(6)),
            Rc::new(RefCell::new(7)),
        )))
        .as_pointer(),)
        {
            (__tmp_0,) => {
                let __first: Value<p1_implicit_conversion_by_constructor_Meters> = Rc::new(
                    RefCell::new(<p1_implicit_conversion_by_constructor_Meters>::zero_init()),
                );
                ConstructibleFrom::constructor(
                    &__first.as_pointer(),
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).0.as_pointer(),
                    ),),
                );
                let __second: Value<i64> = Rc::new(RefCell::new(<i64>::zero_init()));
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
    assert!(
        ({
            ({ (*(*moved.borrow()).0.borrow()).value } == 6)
                && ((*(*moved.borrow()).1.borrow()) == 7_i64)
        })
    );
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
#[constructible_from(i32, construct, value, explicit)]
#[byte_size(4)]
pub struct p2_explicit_constructor_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
pub fn test_2() {
    object!(direct, p2_explicit_constructor_Celsius(3));
    assert!(({ (*direct.borrow()).degrees } == 3));
    let mut cast: p2_explicit_constructor_Celsius = {
        let __v: Value<p2_explicit_constructor_Celsius> =
            Rc::new(RefCell::new(<p2_explicit_constructor_Celsius>::zero_init()));
        p2_explicit_constructor_CelsiusImpl::construct(&__v.as_pointer(), 4);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((cast.degrees == 4));
    let converted: Value<(Value<p2_explicit_constructor_Celsius>, Value<i32>)> =
        Rc::new(RefCell::new(
            match (Rc::new(RefCell::new((
                Rc::new(RefCell::new(5)),
                Rc::new(RefCell::new(6)),
            )))
            .as_pointer(),)
            {
                (__tmp_1,) => {
                    let __first: Value<p2_explicit_constructor_Celsius> =
                        Rc::new(RefCell::new(<p2_explicit_constructor_Celsius>::zero_init()));
                    ConstructibleFrom::constructor(
                        &__first.as_pointer(),
                        (RvalueRef::<i32>::bind(
                            (*__tmp_1.upgrade().deref()).0.as_pointer(),
                        ),),
                    );
                    let __second: Value<i32> = Rc::new(RefCell::new(<i32>::zero_init()));
                    ConstructibleFrom::constructor(
                        &__second.as_pointer(),
                        (RvalueRef::<i32>::bind(
                            (*__tmp_1.upgrade().deref()).1.as_pointer(),
                        ),),
                    );
                    (__first, __second)
                }
            },
        ));
    assert!(
        ({
            ({ (*(*converted.borrow()).0.borrow()).degrees } == 5)
                && ((*(*converted.borrow()).1.borrow()) == 6)
        })
    );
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
pub struct p2_explicit_constructor_and_conversion_function_Source {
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[constructible_from(
    p2_explicit_constructor_and_conversion_function_Source,
    construct_1,
    ptr,
    explicit
)]
#[constructible_from(i32, construct_2, value)]
#[byte_size(4)]
pub struct p2_explicit_constructor_and_conversion_function_Target {
    #[offset(0)]
    pub from: i32,
}
impl
    ConversionFunction<
        p2_explicit_constructor_and_conversion_function_Target,
        LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    > for p2_explicit_constructor_and_conversion_function_Source
{
    fn conversion_function(
        this: LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
        to: Ptr<p2_explicit_constructor_and_conversion_function_Target>,
    ) {
        let this = &this.as_pointer();
        p2_explicit_constructor_and_conversion_function_TargetImpl::construct_2(&to, 2);
        return;
    }
}
impl
    ImplicitConversionFunction<
        p2_explicit_constructor_and_conversion_function_Target,
        LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    > for p2_explicit_constructor_and_conversion_function_Source
{
}
pub fn test_3() {
    let source: Value<p2_explicit_constructor_and_conversion_function_Source> = Rc::new(
        RefCell::new(p2_explicit_constructor_and_conversion_function_Source { value: 0 }),
    );
    object!(
        direct,
        p2_explicit_constructor_and_conversion_function_Target::construct_1(source.as_pointer())
    );
    assert!(({ (*direct.borrow()).from } == 1));
    let mut copied: p2_explicit_constructor_and_conversion_function_Target = {
        let __v: Value<p2_explicit_constructor_and_conversion_function_Target> = Rc::new(
            RefCell::new(<p2_explicit_constructor_and_conversion_function_Target>::default()),
        );
        p2_explicit_constructor_and_conversion_function_Source::conversion_function(
            LvalueRef::bind(source.as_pointer()),
            Ptr::clone(&__v.as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((copied.from == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub trait p1_implicit_conversion_by_constructor_MetersImpl {
    fn construct(&self, v: i32);
}
impl p1_implicit_conversion_by_constructor_MetersImpl
    for Ptr<p1_implicit_conversion_by_constructor_Meters>
{
    fn construct(&self, mut v: i32) {
        field!((*self), value).write(v);
    }
}
pub trait p1_template_constructor_from_own_type_ProbeImpl {
    fn construct_1(&self, u: Ptr<p1_template_constructor_from_own_type_Probe>);
    fn construct_2(&self, v: i32);
}
impl p1_template_constructor_from_own_type_ProbeImpl
    for Ptr<p1_template_constructor_from_own_type_Probe>
{
    fn construct_1(&self, u: Ptr<p1_template_constructor_from_own_type_Probe>) {
        field!((*self), value).write((u.with(|__s| __s.value) + 1));
    }
    fn construct_2(&self, mut v: i32) {
        field!((*self), value).write(v);
    }
}
pub trait p2_explicit_constructor_CelsiusImpl {
    fn construct(&self, d: i32);
}
impl p2_explicit_constructor_CelsiusImpl for Ptr<p2_explicit_constructor_Celsius> {
    fn construct(&self, mut d: i32) {
        field!((*self), degrees).write(d);
    }
}
pub trait p2_explicit_constructor_and_conversion_function_TargetImpl {
    fn construct_1(&self, _a0: Ptr<p2_explicit_constructor_and_conversion_function_Source>);
    fn construct_2(&self, f: i32);
}
impl p2_explicit_constructor_and_conversion_function_TargetImpl
    for Ptr<p2_explicit_constructor_and_conversion_function_Target>
{
    fn construct_1(&self, _a0: Ptr<p2_explicit_constructor_and_conversion_function_Source>) {
        field!((*self), from).write(1);
    }
    fn construct_2(&self, mut f: i32) {
        field!((*self), from).write(f);
    }
}
pub fn __cpp2rust_init_globals() {}
