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
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32, i32)]
pub struct StructWithCtor {
    x1_: i32,
    x2_: i32,
}
impl StructWithCtor {
    pub unsafe fn constructor_1(this: *mut Self, mut x1: i32, mut x2: i32) {
        (&raw mut (*this).x1_).write(x1);
        (&raw mut (*this).x2_).write(x2);
        (*this).x1_.prefix_inc();
        (*this).x2_.prefix_dec();
    }
    pub unsafe fn x1(this: LvalueRef<Const<StructWithCtor>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const StructWithCtor);
        return LvalueRef::bind(&(*this).x1_);
    }
    pub unsafe fn x2(this: LvalueRef<Const<StructWithCtor>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const StructWithCtor);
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
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Value_ {
    pub v: i32,
}
impl Value_ {
    pub unsafe fn constructor_1(this: *mut Self, mut u: i32) {
        (&raw mut (*this).v).write(u);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Ptr_ {
    pub v1: Value_,
    pub v2: Value_,
}
impl Ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Value_::constructor_1(&raw mut (*this).v1, 11);
        Value_::constructor_1(&raw mut (*this).v2, 22);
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
        (((*((foo_0(LvalueRef::bind(&mut x,))).as_ptr() as *mut i32)) == (3))
            && ((*((StructWithCtor::x1(LvalueRef::bind(&raw const struct_with_ctor),)).as_ptr()
                as *const i32))
                == (2)))
            && ((*((StructWithCtor::x2(LvalueRef::bind(&raw const struct_with_ctor),)).as_ptr()
                as *const i32))
                == (1))
    );
    object!(p, Ptr_::constructor_1());
    assert!(((p.v1.v) == (11)));
    assert!(((p.v2.v) == (22)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
