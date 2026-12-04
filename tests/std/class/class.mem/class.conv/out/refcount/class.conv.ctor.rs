extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl p1_template_constructor_from_own_type_Probe {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        u: LvalueRef<p1_template_constructor_from_own_type_Probe>,
    ) {
        let u = u.as_pointer();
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
#[constructor(
    constructor_2_1,
    lvalue_ref(p1_template_constructor_from_own_type_Probe)
)]
#[byte_size(4)]
pub struct p1_template_constructor_from_own_type_Probe {
    #[offset(0)]
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
pub fn test_0() {
    object!(
        probe,
        p1_template_constructor_from_own_type_Probe::constructor_1(22)
    );
    object!(
        converted,
        p1_template_constructor_from_own_type_Probe::constructor_2_1(LvalueRef::bind(
            probe.as_pointer()
        ))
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
#[byte_size(4)]
pub struct p1_implicit_conversion_by_constructor_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_implicit_conversion_by_constructor_Meters {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
pub fn test_1() {
    let mut m: p1_implicit_conversion_by_constructor_Meters = {
        let __v: Value<p1_implicit_conversion_by_constructor_Meters> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        p1_implicit_conversion_by_constructor_Meters::constructor_1(__v.as_pointer(), 5);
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
        object!(
            __first,
            p1_implicit_conversion_by_constructor_Meters,
            |__this| ConstructibleFrom::construct(
                __this,
                (LvalueRef::<Const<i32>>::bind(
                    (*source.borrow()).0.as_pointer()
                ),)
            )
        );
        object!(__second, i64, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind(
                (*source.borrow()).1.as_pointer()
            ),)
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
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
                object!(
                    __first,
                    p1_implicit_conversion_by_constructor_Meters,
                    |__this| ConstructibleFrom::construct(
                        __this,
                        (RvalueRef::<i32>::bind(
                            (*__tmp_0.upgrade().deref()).0.as_pointer()
                        ),)
                    )
                );
                object!(__second, i64, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<i32>::bind(
                        (*__tmp_0.upgrade().deref()).1.as_pointer()
                    ),)
                ));
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, explicit, value(i32))]
#[byte_size(4)]
pub struct p2_explicit_constructor_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl p2_explicit_constructor_Celsius {
    pub fn constructor_1(this: Ptr<Self>, mut d: i32) {
        field!(this, degrees).write(d);
    }
}
pub fn test_2() {
    object!(direct, p2_explicit_constructor_Celsius::constructor_1(3));
    assert!(({ (*direct.borrow()).degrees } == 3));
    let mut cast: p2_explicit_constructor_Celsius = {
        let __v: Value<p2_explicit_constructor_Celsius> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        p2_explicit_constructor_Celsius::constructor_1(__v.as_pointer(), 4);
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
                    object!(__first, p2_explicit_constructor_Celsius, |__this| {
                        ConstructibleFrom::construct(
                            __this,
                            (RvalueRef::<i32>::bind(
                                (*__tmp_1.upgrade().deref()).0.as_pointer(),
                            ),),
                        )
                    });
                    object!(__second, i32, |__this| ConstructibleFrom::construct(
                        __this,
                        (RvalueRef::<i32>::bind(
                            (*__tmp_1.upgrade().deref()).1.as_pointer()
                        ),)
                    ));
                    (
                        Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                        Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                    )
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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[conversion_function(
    conversion_function_1,
    p2_explicit_constructor_and_conversion_function_Target,
    const_lvalue_ref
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(
    constructor_1,
    explicit,
    const_lvalue_ref(p2_explicit_constructor_and_conversion_function_Source)
)]
#[constructor(constructor_2, value(i32))]
#[byte_size(4)]
pub struct p2_explicit_constructor_and_conversion_function_Target {
    #[offset(0)]
    pub from: i32,
}
impl p2_explicit_constructor_and_conversion_function_Target {
    pub fn constructor_1(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, from).write(1);
    }
    pub fn constructor_2(this: Ptr<Self>, mut f: i32) {
        field!(this, from).write(f);
    }
}
impl p2_explicit_constructor_and_conversion_function_Source {
    pub fn conversion_function_1(
        this: LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>,
        __return: Ptr<p2_explicit_constructor_and_conversion_function_Target>,
    ) {
        let this = this.as_pointer();
        p2_explicit_constructor_and_conversion_function_Target::constructor_2(__return.clone(), 2);
        return;
    }
}
pub fn test_3() {
    let source: Value<p2_explicit_constructor_and_conversion_function_Source> = Rc::new(
        RefCell::new(p2_explicit_constructor_and_conversion_function_Source { value: 0 }),
    );
    object!(
        direct,
        p2_explicit_constructor_and_conversion_function_Target::constructor_1(LvalueRef::bind(
            source.as_pointer()
        ))
    );
    assert!(({ (*direct.borrow()).from } == 1));
    let mut copied: p2_explicit_constructor_and_conversion_function_Target = {
        let __v: Value<p2_explicit_constructor_and_conversion_function_Target> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        p2_explicit_constructor_and_conversion_function_Source::conversion_function_1(
            <LvalueRef<Const<p2_explicit_constructor_and_conversion_function_Source>>>::bind(
                source.as_pointer(),
            ),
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
pub fn __cpp2rust_init_globals() {}
