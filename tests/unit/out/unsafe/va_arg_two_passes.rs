#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sum_then_product_0(mut first: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    let mut sum: i32 = first;
    let mut product: i32 = first;
    ap = __args.as_ptr();
    let mut val: i32 = 0_i32;
    'loop_: while (({
        val = ap.arg::<i32>();
        val
    }) != (0))
    {
        sum += val;
    }
    ap = __args.as_ptr();
    'loop_: while (({
        val = ap.arg::<i32>();
        val
    }) != (0))
    {
        product *= val;
    }
    return ((sum) + (product));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((sum_then_product_0(2, Box::new([(3).into(), (4).into(), (0).into(),]))) == (33)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
