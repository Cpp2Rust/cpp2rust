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
pub struct StructWithCtor {
    x1_: i32,
    x2_: i32,
}
impl StructWithCtor {
    pub unsafe fn constructor_1(self: *mut Self, mut x1: i32, mut x2: i32) {
        (&raw mut (*self).x1_).write(x1);
        (&raw mut (*self).x2_).write(x2);
        (*self).x1_.prefix_inc();
        (*self).x2_.prefix_dec();
    }
    pub unsafe fn x1(self: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (self.as_ptr() as *const StructWithCtor);
        return LvalueRef::bind(&(*this).x1_);
    }
    pub unsafe fn x2(self: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (self.as_ptr() as *const StructWithCtor);
        return LvalueRef::bind(&(*this).x2_);
    }
}
pub unsafe fn foo_0(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = (x.as_ptr() as *mut i32);
    return LvalueRef::bind(x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Value_ {
    pub v: i32,
}
impl Value_ {
    pub unsafe fn constructor_1(self: *mut Self, mut u: i32) {
        (&raw mut (*self).v).write(u);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Ptr_ {
    pub v1: Value_,
    pub v2: Value_,
}
impl Ptr_ {
    pub unsafe fn constructor_1(self: *mut Self) {
        Value_::constructor_1(&raw mut (*self).v1, 11);
        Value_::constructor_1(&raw mut (*self).v2, 22);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(struct_with_ctor, StructWithCtor::constructor_1(1, 2));
    let mut x: i32 = 3;
    assert!(
        ((((*((foo_0(LvalueRef::bind(&mut x),)).as_ptr() as *mut i32)) == (3))
            && ((*(((&raw const struct_with_ctor).bind_lvalue_const().x1()).as_ptr()
                as *const i32))
                == (2)))
            && ((*(((&raw const struct_with_ctor).bind_lvalue_const().x2()).as_ptr()
                as *const i32))
                == (1)))
    );
    object!(p, Ptr_::constructor_1());
    assert!(((p.v1.v) == (11)));
    assert!(((p.v2.v) == (22)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
