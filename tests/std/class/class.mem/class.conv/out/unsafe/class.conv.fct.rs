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
    CppFromUnsafe,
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
        let this = unsafe { &mut *(this.as_ptr() as *mut p2_non_const_conversion_function_Gauge) };
        to.write((*this.value.prefix_inc()));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>
    for p2_non_const_conversion_function_Gauge
{
}
pub unsafe fn test_0() {
    let mut gauge: p2_non_const_conversion_function_Gauge =
        p2_non_const_conversion_function_Gauge { value: 20_i64 };
    let mut converted: i64 = {
        let mut __v: i64 = 0_i64;
        <p2_non_const_conversion_function_Gauge as ConversionFunctionUnsafe<
            i64,
            LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>,
        >>::conversion_function(
            <LvalueRefUnsafe<p2_non_const_conversion_function_Gauge>>::bind(&mut gauge),
            &mut __v,
        );
        __v
    };
    assert!(((converted) == (21_i64)));
    assert!(((gauge.value) == (21_i64)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
