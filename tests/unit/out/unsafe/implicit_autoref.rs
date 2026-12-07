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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Holder {
    pub v: Vec<i32>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        unsafe { Holder { v: Vec::new() } }
    }
}
pub unsafe fn write_through_0(mut p: *mut i32) {
    (*p) = 42;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push_moved(&mut 10);
    v.push_moved(&mut 20);
    let mut p: *mut Vec<i32> = (&mut v as *mut Vec<i32>);
    let mut a: i32 = (&mut (*p))[(0_usize)];
    (&mut (*p))[(1_usize)] = 30;
    let mut h: Holder = <Holder>::default();
    h.v.push_moved(&mut 40);
    h.v.push_moved(&mut 50);
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    let mut b: i32 = (&mut (*hp)).v[(0_usize)];
    (&mut (*hp)).v[(1_usize)] = 60;
    assert!(((a) == (10)));
    assert!((((&mut (*p))[(1_usize)]) == (30)));
    assert!(((b) == (40)));
    assert!((((&mut (*hp)).v[(1_usize)]) == (60)));
    write_through_0((&raw mut (&mut (*p))[0_usize]));
    assert!((((&mut (*p))[(0_usize)]) == (42)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
