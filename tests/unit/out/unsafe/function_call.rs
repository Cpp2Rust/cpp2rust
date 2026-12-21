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
pub unsafe fn function_0(mut y: i32, mut z: i32) -> i32 {
    let mut x: i32 = 5;
    return (((x) + (y)) + (z));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut y: i32 = function_0(10, 1);
    assert!(((y) == (16)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
