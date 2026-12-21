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
    let mut a: i32 = 0;
    let mut p: *mut i32 = (&mut a as *mut i32);
    assert!((!((p).is_null())));
    assert!((!((p).is_null())));
    p = std::ptr::null_mut();
    assert!(((p).is_null()));
    assert!(((p).is_null()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
