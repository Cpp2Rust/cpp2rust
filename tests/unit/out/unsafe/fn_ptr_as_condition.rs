#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn double_it_0(mut x: *mut i32) {
    (*x) *= 2;
}
pub unsafe fn maybe_call_1(mut cb: Option<unsafe fn(*mut i32)>, mut x: *mut i32) {
    if !(cb).is_none() {
        (cb).unwrap()(x);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 5;
    maybe_call_1(
        Some(double_it_0 as unsafe fn(*mut i32)),
        (&mut a as *mut i32),
    );
    assert!(((a) == (10)));
    let mut b: i32 = 5;
    maybe_call_1(None, (&mut b as *mut i32));
    assert!(((b) == (5)));
    let mut fn_: Option<unsafe fn(*mut i32)> = None;
    if !(!(fn_).is_none()) {
        fn_ = Some(double_it_0 as unsafe fn(*mut i32));
    }
    let mut c: i32 = 3;
    if !(fn_).is_none() {
        (fn_).unwrap()((&mut c as *mut i32));
    }
    assert!(((c) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
