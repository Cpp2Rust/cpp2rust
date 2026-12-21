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
pub static mut total_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn const_method(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) * (2));
    }
    pub unsafe fn mut_method(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut S);
        (*this).v += 1;
    }
    pub unsafe fn constructor_1(self: *mut Self, mut init: i32) {
        (&raw mut (*self).v).write(init);
        self.bind_lvalue().mut_method();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            (self).cast_const().bind_lvalue_const().const_method();
    }
}
impl Destructible for S {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut S);
        this.bind_lvalue().mut_method();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            (this).cast_const().bind_lvalue_const().const_method();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(self: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*self).x).write(x);
        (&raw mut (*self).y).write(y);
    }
    pub unsafe fn constructor_2(self: *mut Self, mut v: i32) {
        Point::constructor_1(self, v, ((v) + (1)));
        (*self).y *= 10;
    }
    pub unsafe fn constructor_3(self: *mut Self) {
        Point::constructor_2(self, 4);
        (*self).x += 100;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(s, S::constructor_1(3));
        assert!(((s.v) == (4)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (8)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (18)));
    object!(p, Point::constructor_3());
    assert!(((p.x) == (104)));
    assert!(((p.y) == (50)));
    object!(q, Point::constructor_2(7));
    assert!(((q.x) == (7)));
    assert!(((q.y) == (80)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const total_0);
}
