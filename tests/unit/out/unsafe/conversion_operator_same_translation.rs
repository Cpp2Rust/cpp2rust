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
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn to_libcc_char(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = (this.as_ptr() as *const S);
        return ((*this).v as libc::c_char);
    }
    pub unsafe fn to_u8(this: LvalueRef<Const<Self>>) -> u8 {
        let this = (this.as_ptr() as *const S);
        return ((((*this).v) + (1)) as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn to_i64_1(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const T);
        return ((*this).v as i64);
    }
    pub unsafe fn to_i64_2(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const T);
        return ((((*this).v) + (1)) as i64);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 65 };
    let mut a: libc::c_char = S::to_libcc_char(LvalueRef::bind(&raw const s));
    let mut b: u8 = S::to_u8(LvalueRef::bind(&raw const s));
    assert!(((a as i32) == (('A' as libc::c_char) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        (((S::to_libcc_char(LvalueRef::bind(&raw const s),) as i32)
            + (S::to_u8(LvalueRef::bind(&raw const s),) as i32))
            == (131))
    );
    let mut t: T = T { v: 3 };
    let mut c: i64 = T::to_i64_1(LvalueRef::bind(&raw const t));
    let mut d: i64 = T::to_i64_2(LvalueRef::bind(&raw const t));
    assert!(((c) == (3_i64)));
    assert!(((d) == (4_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
