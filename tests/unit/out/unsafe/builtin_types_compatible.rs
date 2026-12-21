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
    assert!(((1) == (1)));
    assert!(((0) == (0)));
    let mut x: i32 = 0;
    assert!(((1) == (1)));
    assert!(((0) == (0)));
    let mut p: *mut i32 = std::ptr::null_mut();
    assert!(((1) == (1)));
    assert!(((0) == (0)));
    let mut ul: u64 = 0_u64;
    assert!(((1) == (1)));
    assert!(((0) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
