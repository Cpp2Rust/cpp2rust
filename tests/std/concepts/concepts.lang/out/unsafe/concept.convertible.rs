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
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(i32, construct, value)]
pub struct p1_convertible_to_Meters {
    pub value: i32,
}
impl p1_convertible_to_Meters {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.value).write(v);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(i32, construct, value, explicit)]
pub struct p1_convertible_to_Celsius {
    pub degrees: i32,
}
impl p1_convertible_to_Celsius {
    pub unsafe fn construct(&mut self, mut d: i32) {
        (&raw mut self.degrees).write(d);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
        let this = unsafe { &*(this.as_ptr() as *const p1_convertible_to_Ratio) };
        to.write(((this.numerator) / (this.denominator)));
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
            p1_convertible_to_Meters::construct(&mut __v, 7);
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
        p1_convertible_to_Ratio::conversion_function(LvalueRefUnsafe::bind(&mut ratio), &mut __v);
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
            let mut __first = std::mem::MaybeUninit::<p1_convertible_to_Meters>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__first.as_mut_ptr(),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),),
            );
            let mut __second = std::mem::MaybeUninit::<i32>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__second.as_mut_ptr(),
                (RvalueRefUnsafe::<p1_convertible_to_Ratio>::bind(
                    &raw mut (*__tmp_0).1,
                ),),
            );
            (__first.assume_init(), __second.assume_init())
        }
    };
    assert!(((converted.0.value) == (3)) && ((converted.1) == (2)));
}
pub unsafe fn test_2() {
    let mut source: (i32, i16) = (1, (2 as i16));
    let mut converted: (i64, i32) = {
        let mut __v: std_pair_long__int_ = <std_pair_long__int_>::zero_init();
        std_pair_long__int_::construct_1(&mut __v, &mut source);
        __v
    };
    assert!(((converted.0) == (1_i64)) && ((converted.1) == (2)));
    let mut flags: (bool, f64) = match ((&mut (3, 4) as *mut (i32, i32)),) {
        (__tmp_1,) => {
            let mut __first = std::mem::MaybeUninit::<bool>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__first.as_mut_ptr(),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).0),),
            );
            let mut __second = std::mem::MaybeUninit::<f64>::uninit();
            ConstructibleFromUnsafe::constructor(
                &mut *__second.as_mut_ptr(),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).1),),
            );
            (__first.assume_init(), __second.assume_init())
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
