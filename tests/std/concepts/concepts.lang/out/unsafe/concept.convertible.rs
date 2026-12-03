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
)]
pub struct p1_convertible_to_Meters {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p1_convertible_to_Meters {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConvertibleToUnsafe<p1_convertible_to_Meters> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p1_convertible_to_Meters {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p1_convertible_to_Meters as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p1_convertible_to_Meters> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p1_convertible_to_Meters {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p1_convertible_to_Meters as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p1_convertible_to_Meters> for RvalueRefUnsafe<i32> {}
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
)]
pub struct p1_convertible_to_Celsius {
    pub degrees: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p1_convertible_to_Celsius {
    unsafe fn constructor(this: *mut Self, (mut d,): (i32,)) {
        (&raw mut (*this).degrees).write(d);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p1_convertible_to_Celsius {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p1_convertible_to_Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p1_convertible_to_Celsius {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p1_convertible_to_Celsius as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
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
        let this = this.as_ptr() as *mut p1_convertible_to_Ratio;
        to.write((((*this).numerator) / ((*this).denominator)));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut bool,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<bool>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut i64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
    for p1_convertible_to_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_convertible_to_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<p1_convertible_to_Ratio>>>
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
            LvalueRefUnsafe::bind(&mut ratio),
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
            object_unsafe!(
                __first,
                p1_convertible_to_Meters,
                (RvalueRefUnsafe<i32>,),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_0).0),)
            );
            object_unsafe!(
                __second,
                i32,
                (RvalueRefUnsafe<p1_convertible_to_Ratio>,),
                (RvalueRefUnsafe::<p1_convertible_to_Ratio>::bind(
                    &raw mut (*__tmp_0).1
                ),)
            );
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
        object_unsafe!(
            __first,
            i64,
            (LvalueRefUnsafe<Const<i32>>,),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const source.0),)
        );
        object_unsafe!(
            __second,
            i32,
            (LvalueRefUnsafe<Const<i16>>,),
            (LvalueRefUnsafe::<Const<i16>>::bind(&raw const source.1),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((converted.0) == (1_i64)) && ((converted.1) == (2)));
    let mut flags: (bool, f64) = match ((&mut (3, 4) as *mut (i32, i32)),) {
        (__tmp_1,) => {
            object_unsafe!(
                __first,
                bool,
                (RvalueRefUnsafe<i32>,),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).0),)
            );
            object_unsafe!(
                __second,
                f64,
                (RvalueRefUnsafe<i32>,),
                (RvalueRefUnsafe::<i32>::bind(&raw mut (*__tmp_1).1),)
            );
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
