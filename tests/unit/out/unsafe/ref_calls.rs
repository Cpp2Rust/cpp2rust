#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn bar_0() -> i32 {
    return 1;
}
pub unsafe fn foo_1(x: *mut i32) -> *mut i32 {
    return { x };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 5;
    let mut y: i32 = { (*foo_1(&mut x)) };
    let z: *mut i32 = foo_1(&mut x);
    assert!(
        ((((({ (*foo_1(&mut x,)) }) + ({ (*foo_1(&mut y,)) })) + ({ (*foo_1({ z },)) }))
            + (bar_0()))
            == (16))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
