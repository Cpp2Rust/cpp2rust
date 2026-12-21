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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a0: f64 = 3.14_f64;
    let mut a1: f64 = 2.71_f64;
    {
        let __a: *const _ = (&mut a0);
        let __b: *const _ = (&mut a1);
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
