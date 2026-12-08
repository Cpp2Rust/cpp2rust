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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct S_int_ {
    pub x: i32,
}
impl S_int_ {
    pub unsafe fn set(this: *mut Self, mut v: i32) {
        (*this).x = v;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S_int_ {
    fn default() -> Self {
        unsafe { S_int_ { x: 0 } }
    }
}
impl IsNothrowMoveConstructible for S_int_ {
    type Type = TrueType;
}
impl IsCopyConstructible for S_int_ {
    type Type = TrueType;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: S_int_ = <S_int_>::default();
    S_int_::set(&raw mut p, 3);
    assert!(((f_0((&mut p as *mut S_int_),)) == (3)));
    return 0;
}
impl S_int_ {
    pub unsafe fn get(this: *mut Self) -> i32 {
        return (*this).x;
    }
}
pub unsafe fn f_0(mut p: *mut S_int_) -> i32 {
    return S_int_::get(&raw mut (*p));
}
pub unsafe fn __cpp2rust_init_globals() {}
