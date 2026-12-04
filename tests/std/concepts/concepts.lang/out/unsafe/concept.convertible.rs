extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct p1_convertible_to_Meters {
    pub value: i32,
}
impl p1_convertible_to_Meters {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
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
#[constructor(constructor_1, explicit, value(i32))]
pub struct p1_convertible_to_Celsius {
    pub degrees: i32,
}
impl p1_convertible_to_Celsius {
    pub unsafe fn constructor_1(this: *mut Self, mut d: i32) {
        (&raw mut (*this).degrees).write(d);
    }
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
#[conversion_function(conversion_function_1, i32, const_lvalue_ref)]
pub struct p1_convertible_to_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl p1_convertible_to_Ratio {
    pub unsafe fn conversion_function_1(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        __return: *mut i32,
    ) {
        let this = this.as_ptr() as *mut p1_convertible_to_Ratio;
        __return.write((((*this).numerator) / ((*this).denominator)));
        return;
    }
}
const _: () = assert!(true, "std::convertible_to<int, Meters>");
const _: () = assert!(!(false), "!std::convertible_to<int, Celsius>");
const _: () = assert!(true, "std::convertible_to<const Ratio &, int>");
pub unsafe fn to_meters_0(mut meters: p1_convertible_to_Meters) -> p1_convertible_to_Meters {
    return meters;
}
pub unsafe fn test_1() {
    let mut meters: p1_convertible_to_Meters = (unsafe {
        to_meters_0({
            let mut __v: p1_convertible_to_Meters = ZeroInitializationUnsafe::zero_init();
            p1_convertible_to_Meters::constructor_1(&raw mut __v, 7);
            __v
        })
    });
    assert!(((meters.value) == (7)));
    let mut ratio: p1_convertible_to_Ratio = p1_convertible_to_Ratio {
        numerator: 8,
        denominator: 4,
    };
    let mut value: i32 = {
        let mut __v: i32 = ZeroInitializationUnsafe::zero_init();
        p1_convertible_to_Ratio::conversion_function_1(
            <LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>::bind(&mut ratio),
            &raw mut __v,
        );
        __v
    };
    assert!(((value) == (2)));
    let mut converted: (p1_convertible_to_Meters, i32) = match ((&mut (
        3,
        (p1_convertible_to_Ratio {
            numerator: 10,
            denominator: 5,
        }),
    )
        as *mut (i32, p1_convertible_to_Ratio)),)
    {
        (__tmp_0,) => {
            object_unsafe!(__first, p1_convertible_to_Meters, |__this| {
                ConstructibleFromUnsafe::construct(
                    __this,
                    (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),),
                )
            });
            object_unsafe!(__second, i32, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<p1_convertible_to_Ratio>::bind(
                    &raw mut (*__tmp_0).1
                ),)
            ));
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    assert!(((converted.0.value) == (3)) && ((converted.1) == (2)));
}
pub unsafe fn test_2() {
    let mut source: (i32, i16) = (1, (2 as i16));
    let mut converted: (i64, i32) = {
        object_unsafe!(__first, i64, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<i32>::bind(&raw mut source.0),)
        ));
        object_unsafe!(__second, i32, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<i16>::bind(&raw mut source.1),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((converted.0) == (1_i64)) && ((converted.1) == (2)));
    let mut flags: (bool, f64) = match ((&mut (3, 4) as *mut (i32, i32)),) {
        (__tmp_1,) => {
            object_unsafe!(__first, bool, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).0),)
            ));
            object_unsafe!(__second, f64, |__this| ConstructibleFromUnsafe::construct(
                __this,
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).1),)
            ));
            (
                move_constructed_unsafe(&raw mut __first),
                move_constructed_unsafe(&raw mut __second),
            )
        }
    };
    assert!((flags.0) && ((flags.1) == (4_f64)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_1() });
    (unsafe { test_2() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
