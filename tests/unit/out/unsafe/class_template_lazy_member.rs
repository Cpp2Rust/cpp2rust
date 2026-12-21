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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_int_ {
    pub val: i32,
}
impl Box_int_ {
    pub unsafe fn twice(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut Box_int_);
        return (((*this).val) + ((*this).val));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_Point_ {
    pub val: Point,
}
impl Box_Point_ {
    pub unsafe fn get(self: LvalueRef<Self>) -> Point {
        let this = (self.as_ptr() as *mut Box_Point_);
        return (*this).val;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Deduced_int_ {
    pub val: i32,
}
impl Deduced_int_ {
    pub unsafe fn twice(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut Deduced_int_);
        return (((*this).val) + ((*this).val));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Deduced_Point_ {
    pub val: Point,
}
impl Deduced_Point_ {
    pub unsafe fn get(self: LvalueRef<Self>) -> Point {
        let this = (self.as_ptr() as *mut Deduced_Point_);
        return (*this).val;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i: Box_int_ = Box_int_ { val: 3 };
    assert!((((&raw mut i).bind_lvalue().twice()) == (6)));
    let mut p: Box_Point_ = Box_Point_ {
        val: Point { x: 4 },
    };
    assert!((((&raw mut p).bind_lvalue().get().x) == (4)));
    let mut d: Deduced_int_ = Deduced_int_ { val: 5 };
    assert!((((&raw mut d).bind_lvalue().twice()) == (10)));
    let mut dp: Deduced_Point_ = Deduced_Point_ {
        val: Point { x: 6 },
    };
    assert!((((&raw mut dp).bind_lvalue().get().x) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
