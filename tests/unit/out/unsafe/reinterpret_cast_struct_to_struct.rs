#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: u32,
    pub y: u32,
}
impl IsNothrowMoveConstructible for Point {
    type Type = TrueType;
}
impl IsCopyConstructible for Point {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub first: u32,
    pub second: u32,
}
impl IsNothrowMoveConstructible for Pair {
    type Type = TrueType;
}
impl IsCopyConstructible for Pair {
    type Type = TrueType;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut pt: Point = Point {
        x: 10_u32,
        y: 20_u32,
    };
    let mut pair: *mut Pair = ((&mut pt as *mut Point) as *mut Pair);
    assert!((((*pair).first) == (10_u32)));
    assert!((((*pair).second) == (20_u32)));
    (*pair).first = 42_u32;
    assert!(((pt.x) == (42_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
