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
pub struct Inner {
    pub x: i32,
    pub y: i32,
}
impl Inner {
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
}
impl Default for Inner {
    fn default() -> Self {
        unsafe { Inner { x: 3, y: 4 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct S {
    pub a: i32,
    pub b: libc::c_char,
    pub c: Inner,
    pub d: Inner,
}
impl S {
    pub unsafe fn constructor_1(self: *mut Self) {
        (&raw mut (*self).a).write(1);
        (&raw mut (*self).b).write((2 as libc::c_char));
        (&raw mut (*self).c).write(Inner { x: 3, y: 4 });
        (&raw mut (*self).d).write(<Inner>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Boxed_int_ {
    pub v: i32,
    pub tag: i32,
}
impl Boxed_int_ {
    pub unsafe fn constructor_1(self: *mut Self, mut x: i32, mut t: i32) {
        (&raw mut (*self).v).write(x);
        (&raw mut (*self).tag).write(t);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1());
    assert!(((s.a) == (1)));
    assert!(((s.b as i32) == (2)));
    assert!(((s.c.x) == (3)));
    assert!(((s.c.y) == (4)));
    assert!(((s.d.x) == (3)));
    assert!(((s.d.y) == (4)));
    object!(boxed, Boxed_int_::constructor_1(5, 9));
    assert!(((boxed.v) == (5)));
    assert!(((boxed.tag) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
