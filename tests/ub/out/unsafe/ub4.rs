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
pub unsafe fn smaller_0(x1: LvalueRef<i32>, x2: LvalueRef<i32>) -> *mut i32 {
    let x1 = (x1.as_ptr() as *mut i32);
    let x2 = (x2.as_ptr() as *mut i32);
    return if ((*x1) < (*x2)) { (x1) } else { (x2) };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut out: *mut i32 = std::ptr::null_mut();
    let mut x1: i32 = 1;
    if (x1 != 0) {
        let mut x2: i32 = -1_i32;
        out = smaller_0(LvalueRef::bind(&mut x1), LvalueRef::bind(&mut x2));
    }
    return (*out);
}
pub unsafe fn __cpp2rust_init_globals() {}
