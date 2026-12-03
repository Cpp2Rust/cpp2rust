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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p2_non_const_conversion_function_Gauge {
    pub value: i64,
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut i64,
    ) {
        let this = this.as_ptr() as *mut p2_non_const_conversion_function_Gauge;
        to.write((*(*this).value.prefix_inc()));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut bool,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<bool>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<bool, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i8, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u8, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i16, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u16, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut i32,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u32, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u64, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i128, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u128, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<isize, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<usize, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f32, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: i64 = 0_i64;
            p2_non_const_conversion_function_Gauge::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f64, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
pub unsafe fn test_0() {
    let mut gauge: p2_non_const_conversion_function_Gauge =
        p2_non_const_conversion_function_Gauge { value: 20_i64 };
    let mut converted: i64 = {
        let mut __v: i64 = 0_i64;
        p2_non_const_conversion_function_Gauge::conversion_function(
            LvalueRefUnsafe::bind(&mut gauge),
            &raw mut __v,
        );
        __v
    };
    assert!(((converted) == (21_i64)));
    assert!(((gauge.value) == (21_i64)));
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
pub struct p2_implicit_conversion_function_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut i32,
    ) {
        let this = this.as_ptr() as *mut p2_implicit_conversion_function_Ratio;
        to.write((((*this).numerator) / ((*this).denominator)));
        return;
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i32,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut bool,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<bool>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        bool,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i8,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u8,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i16,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u16,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u32,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut i64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i64,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u64,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i128,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u128,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        isize,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        usize,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        f32,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>>
    for p2_implicit_conversion_function_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_implicit_conversion_function_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        f64,
        LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    > for p2_implicit_conversion_function_Ratio
{
}
pub unsafe fn test_1() {
    let mut ratio: p2_implicit_conversion_function_Ratio = p2_implicit_conversion_function_Ratio {
        numerator: 9,
        denominator: 3,
    };
    let mut value: i32 = {
        let mut __v: i32 = 0_i32;
        p2_implicit_conversion_function_Ratio::conversion_function(
            LvalueRefUnsafe::bind(&mut ratio),
            &raw mut __v,
        );
        __v
    };
    assert!(((value) == (3)));
    let mut source: (
        p2_implicit_conversion_function_Ratio,
        p2_implicit_conversion_function_Ratio,
    ) = (
        (p2_implicit_conversion_function_Ratio {
            numerator: 8,
            denominator: 2,
        }),
        (p2_implicit_conversion_function_Ratio {
            numerator: 6,
            denominator: 3,
        }),
    );
    let mut converted: (i32, i64) = {
        object_unsafe!(
            __first,
            i32,
            (LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,),
            (LvalueRefUnsafe::<
                Const<p2_implicit_conversion_function_Ratio>,
            >::bind(&raw const source.0),)
        );
        object_unsafe!(
            __second,
            i64,
            (LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,),
            (LvalueRefUnsafe::<
                Const<p2_implicit_conversion_function_Ratio>,
            >::bind(&raw const source.1),)
        );
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((converted.0) == (4)) && ((converted.1) == (2_i64)));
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
pub struct p2_explicit_conversion_function_Flag {
    pub value: i32,
}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut bool,
    ) {
        let this = this.as_ptr() as *mut p2_explicit_conversion_function_Flag;
        to.write((((*this).value) != (0)));
        return;
    }
}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut i32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut i64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>>
    for p2_explicit_conversion_function_Flag
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag>>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(this, &raw mut __v);
            <bool as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
pub unsafe fn test_2() {
    let mut on: p2_explicit_conversion_function_Flag =
        p2_explicit_conversion_function_Flag { value: 1 };
    let mut off: p2_explicit_conversion_function_Flag =
        p2_explicit_conversion_function_Flag { value: 0 };
    assert!({
        let mut __v: bool = false;
        p2_explicit_conversion_function_Flag::conversion_function(
            LvalueRefUnsafe::bind(&mut on),
            &raw mut __v,
        );
        __v
    });
    assert!(
        !({
            let mut __v: bool = false;
            p2_explicit_conversion_function_Flag::conversion_function(
                LvalueRefUnsafe::bind(&mut off),
                &raw mut __v,
            );
            __v
        })
    );
    let mut cast: bool = {
        let mut __v: bool = false;
        p2_explicit_conversion_function_Flag::conversion_function(
            LvalueRefUnsafe::bind(&mut on),
            &raw mut __v,
        );
        __v
    };
    assert!(cast);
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
pub struct p1_conversion_function_to_reference_Holder {
    pub value: i32,
}
impl
    ConversionFunctionUnsafe<
        LvalueRefUnsafe<i32>,
        LvalueRefUnsafe<p1_conversion_function_to_reference_Holder>,
    > for p1_conversion_function_to_reference_Holder
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<p1_conversion_function_to_reference_Holder>,
        to: *mut LvalueRefUnsafe<i32>,
    ) {
        let this = this.as_ptr() as *mut p1_conversion_function_to_reference_Holder;
        to.write(<LvalueRefUnsafe<i32>>::bind(&mut (*this).value));
        return;
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        LvalueRefUnsafe<i32>,
        LvalueRefUnsafe<p1_conversion_function_to_reference_Holder>,
    > for p1_conversion_function_to_reference_Holder
{
}
pub unsafe fn test_3() {
    let mut holder: p1_conversion_function_to_reference_Holder =
        p1_conversion_function_to_reference_Holder { value: 1 };
    let ref_: *mut i32 = {
        let mut __v: LvalueRefUnsafe<i32> = <LvalueRefUnsafe<i32>>::default();
        p1_conversion_function_to_reference_Holder::conversion_function(
            LvalueRefUnsafe::bind(&mut holder),
            &raw mut __v,
        );
        ((__v).as_ptr() as *mut i32)
    };
    (*ref_) = 5;
    assert!(((holder.value) == (5)));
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
