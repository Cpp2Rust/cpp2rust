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
#[constructor(value(i32))]
pub struct p1_convertible_to_Meters {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p1_convertible_to_Meters {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConvertibleToUnsafe<p1_convertible_to_Meters> for i32 {}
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
#[constructor(explicit, value(i32))]
pub struct p1_convertible_to_Celsius {
    pub degrees: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p1_convertible_to_Celsius {
    unsafe fn constructor(this: *mut Self, (mut d,): (i32,)) {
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
#[conversion_function(i32, const_lvalue_ref)]
pub struct p1_convertible_to_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut i32,
    ) {
        let this = this.as_ptr() as *mut p1_convertible_to_Ratio;
        to.write((((*this).numerator) / ((*this).denominator)));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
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
            let mut __v: p1_convertible_to_Meters = <p1_convertible_to_Meters>::zero_init();
            <p1_convertible_to_Meters as ConstructibleFromUnsafe<(i32,)>>::constructor(
                &raw mut __v,
                (7,),
            );
            __v
        })
    });
    assert!(((meters.value) == (7)));
    let mut ratio: p1_convertible_to_Ratio = p1_convertible_to_Ratio {
        numerator: 8,
        denominator: 4,
    };
    let mut value: i32 = {
        let mut __v: i32 = 0_i32;
        p1_convertible_to_Ratio::conversion_function(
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
                ConversionsUnsafe::construct(
                    __this,
                    &[overload::Arg::rvalue_unsafe(&raw mut (*__tmp_0).0)],
                )
            });
            object_unsafe!(__second, i32, |__this| ConversionsUnsafe::construct(
                __this,
                &[overload::Arg::rvalue_unsafe(&raw mut (*__tmp_0).1)]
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
        object_unsafe!(__first, i64, |__this| ConversionsUnsafe::construct(
            __this,
            &[overload::Arg::lvalue_unsafe(&raw mut source.0)]
        ));
        object_unsafe!(__second, i32, |__this| ConversionsUnsafe::construct(
            __this,
            &[overload::Arg::lvalue_unsafe(&raw mut source.1)]
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((converted.0) == (1_i64)) && ((converted.1) == (2)));
    let mut flags: (bool, f64) = match ((&mut (3, 4) as *mut (i32, i32)),) {
        (__tmp_1,) => {
            object_unsafe!(__first, bool, |__this| ConversionsUnsafe::construct(
                __this,
                &[overload::Arg::rvalue_unsafe(&raw mut (*__tmp_1).0)]
            ));
            object_unsafe!(__second, f64, |__this| ConversionsUnsafe::construct(
                __this,
                &[overload::Arg::rvalue_unsafe(&raw mut (*__tmp_1).1)]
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
