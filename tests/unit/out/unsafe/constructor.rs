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
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn const_method(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).v) * (2));
    }
    pub unsafe fn mut_method(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        (*this).v += 1;
    }
    pub unsafe fn constructor_1(this: *mut Self, mut init: i32) {
        (&raw mut (*this).v).write(init);
        S::mut_method(LvalueRef::bind(this));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            S::const_method(LvalueRef::bind((this).cast_const()));
    }
}
impl Destructible for S {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        S::mut_method(LvalueRef::bind(this));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            S::const_method(LvalueRef::bind((this).cast_const()));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32, i32)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        Point::constructor_1(this, v, ((v) + (1)));
        (*this).y *= 10;
    }
    pub unsafe fn constructor_3(this: *mut Self) {
        Point::constructor_2(this, 4);
        (*this).x += 100;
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
