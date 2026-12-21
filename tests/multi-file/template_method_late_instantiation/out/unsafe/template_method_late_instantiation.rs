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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct S_int_ {
    pub x: i32,
}
impl S_int_ {
    pub unsafe fn set(self: LvalueRef<Self>, mut v: i32) {
        let this = (self.as_ptr() as *mut S_int_);
        (*this).x = v;
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
}
impl Default for S_int_ {
    fn default() -> Self {
        unsafe { S_int_ { x: 0 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: S_int_ = <S_int_>::default();
    (&raw mut p).bind_lvalue().set(3);
    assert!(((f_0((&mut p as *mut S_int_),)) == (3)));
    return 0;
}
impl S_int_ {
    pub unsafe fn get(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut S_int_);
        return (*this).x;
    }
}
pub unsafe fn f_0(mut p: *mut S_int_) -> i32 {
    return (&raw mut (*p)).bind_lvalue().get();
}
pub unsafe fn __cpp2rust_init_globals() {}
