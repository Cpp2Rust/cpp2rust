extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        u: LvalueRefUnsafe<p1_template_constructor_from_own_type_Probe>,
    ) {
        let u = (u.as_ptr() as *mut p1_template_constructor_from_own_type_Probe);
        (&raw mut (*this).value).write((((*u).value) + (1)));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
#[constructor(
    constructor_2_1,
    lvalue_ref(p1_template_constructor_from_own_type_Probe)
)]
pub struct p1_template_constructor_from_own_type_Probe {
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
pub unsafe fn test_0() {
    object_unsafe!(
        probe,
        p1_template_constructor_from_own_type_Probe::constructor_1(22)
    );
    object_unsafe!(
        converted,
        p1_template_constructor_from_own_type_Probe::constructor_2_1(LvalueRefUnsafe::bind(
            &mut probe
        ))
    );
    assert!(((converted.value) == (23)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
pub struct p1_implicit_conversion_by_constructor_Meters {
    pub value: i32,
}
impl p1_implicit_conversion_by_constructor_Meters {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
pub unsafe fn test_1() {
    let mut m: p1_implicit_conversion_by_constructor_Meters = {
        let mut __v: p1_implicit_conversion_by_constructor_Meters =
            ZeroInitializationUnsafe::zero_init();
        p1_implicit_conversion_by_constructor_Meters::constructor_1(&raw mut __v, 5);
        __v
    };
    assert!(((m.value) == (5)));
    let mut source: (i32, i32) = (3, 4);
    let mut copied: (p1_implicit_conversion_by_constructor_Meters, i64) = {
        object_unsafe!(
            __first,
            p1_implicit_conversion_by_constructor_Meters,
            |__this| ConstructibleFromUnsafe::construct(
                __this,
                (LvalueRefUnsafe::<Const<i32>>::bind(&raw const source.0),)
            )
        );
        object_unsafe!(__second, i64, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const source.1),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((copied.0.value) == (3)) && ((copied.1) == (4_i64)));
    let mut moved: (p1_implicit_conversion_by_constructor_Meters, i64) =
        match ((&mut (6, 7) as *mut (i32, i32)),) {
            (__tmp_0,) => {
                object_unsafe!(
                    __first,
                    p1_implicit_conversion_by_constructor_Meters,
                    |__this| ConstructibleFromUnsafe::construct(
                        __this,
                        (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),)
                    )
                );
                object_unsafe!(__second, i64, |__this| ConstructibleFromUnsafe::construct(
                    __this,
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).1),)
                ));
                (
                    move_constructed_unsafe(&raw mut __first),
                    move_constructed_unsafe(&raw mut __second),
                )
            }
        };
    assert!(((moved.0.value) == (6)) && ((moved.1) == (7_i64)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, explicit, value(i32))]
pub struct p2_explicit_constructor_Celsius {
    pub degrees: i32,
}
impl p2_explicit_constructor_Celsius {
    pub unsafe fn constructor_1(this: *mut Self, mut d: i32) {
        (&raw mut (*this).degrees).write(d);
    }
}
pub unsafe fn test_2() {
    object_unsafe!(direct, p2_explicit_constructor_Celsius::constructor_1(3));
    assert!(((direct.degrees) == (3)));
    let mut cast: p2_explicit_constructor_Celsius = {
        let mut __v: p2_explicit_constructor_Celsius = ZeroInitializationUnsafe::zero_init();
        p2_explicit_constructor_Celsius::constructor_1(&raw mut __v, 4);
        __v
    };
    assert!(((cast.degrees) == (4)));
    let mut converted: (p2_explicit_constructor_Celsius, i32) =
        match ((&mut (5, 6) as *mut (i32, i32)),) {
            (__tmp_1,) => {
                object_unsafe!(__first, p2_explicit_constructor_Celsius, |__this| {
                    ConstructibleFromUnsafe::construct(
                        __this,
                        (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).0),),
                    )
                });
                object_unsafe!(__second, i32, |__this| ConstructibleFromUnsafe::construct(
                    __this,
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).1),)
                ));
                (
                    move_constructed_unsafe(&raw mut __first),
                    move_constructed_unsafe(&raw mut __second),
                )
            }
        };
    assert!(((converted.0.degrees) == (5)) && ((converted.1) == (6)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[conversion_function(
    conversion_function_1,
    p2_explicit_constructor_and_conversion_function_Target,
    const_lvalue_ref
)]
pub struct p2_explicit_constructor_and_conversion_function_Source {
    pub value: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(
    constructor_1,
    explicit,
    const_lvalue_ref(p2_explicit_constructor_and_conversion_function_Source)
)]
#[constructor(constructor_2, value(i32))]
pub struct p2_explicit_constructor_and_conversion_function_Target {
    pub from: i32,
}
impl p2_explicit_constructor_and_conversion_function_Target {
    pub unsafe fn constructor_1(
        this: *mut Self,
        _a0: LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p2_explicit_constructor_and_conversion_function_Source);
        (&raw mut (*this).from).write(1);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut f: i32) {
        (&raw mut (*this).from).write(f);
    }
}
impl p2_explicit_constructor_and_conversion_function_Source {
    pub unsafe fn conversion_function_1(
        this: LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>,
        __return: *mut p2_explicit_constructor_and_conversion_function_Target,
    ) {
        let this = this.as_ptr() as *mut p2_explicit_constructor_and_conversion_function_Source;
        p2_explicit_constructor_and_conversion_function_Target::constructor_2(__return, 2);
        return;
    }
}
pub unsafe fn test_3() {
    let mut source: p2_explicit_constructor_and_conversion_function_Source =
        p2_explicit_constructor_and_conversion_function_Source { value: 0 };
    object_unsafe!(
        direct,
        p2_explicit_constructor_and_conversion_function_Target::constructor_1(
            LvalueRefUnsafe::bind(&source)
        )
    );
    assert!(((direct.from) == (1)));
    let mut copied: p2_explicit_constructor_and_conversion_function_Target = {
        let mut __v: p2_explicit_constructor_and_conversion_function_Target =
            ZeroInitializationUnsafe::zero_init();
        p2_explicit_constructor_and_conversion_function_Source::conversion_function_1(
            <LvalueRefUnsafe<Const<p2_explicit_constructor_and_conversion_function_Source>>>::bind(
                &mut source,
            ),
            &raw mut __v,
        );
        __v
    };
    assert!(((copied.from) == (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_2() });
    (unsafe { test_3() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
