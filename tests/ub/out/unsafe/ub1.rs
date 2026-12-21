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
pub unsafe fn dangling_0() -> LvalueRef<i32> {
    let mut x: i32 = 1;
    let mut p: *mut i32 = (&mut x as *mut i32);
    return LvalueRef::bind(&mut (*p));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let x: *mut i32 = ((dangling_0()).as_ptr() as *mut i32);
    return (*x);
}
pub unsafe fn __cpp2rust_init_globals() {}
