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
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn to_libcc_char(self: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = (self.as_ptr() as *const S);
        return ((*this).v as libc::c_char);
    }
    pub unsafe fn to_u8(self: LvalueRef<Const<Self>>) -> u8 {
        let this = (self.as_ptr() as *const S);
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
    pub unsafe fn to_i64_1(self: LvalueRef<Const<Self>>) -> i64 {
        let this = (self.as_ptr() as *const T);
        return ((*this).v as i64);
    }
    pub unsafe fn to_i64_2(self: LvalueRef<Const<Self>>) -> i64 {
        let this = (self.as_ptr() as *const T);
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
    let mut a: libc::c_char = (&raw const s).bind_lvalue_const().to_libcc_char();
    let mut b: u8 = (&raw const s).bind_lvalue_const().to_u8();
    assert!(((a as i32) == (('A' as libc::c_char) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        ((((&raw const s).bind_lvalue_const().to_libcc_char() as i32)
            + ((&raw const s).bind_lvalue_const().to_u8() as i32))
            == (131))
    );
    let mut t: T = T { v: 3 };
    let mut c: i64 = (&raw const t).bind_lvalue_const().to_i64_1();
    let mut d: i64 = (&raw const t).bind_lvalue_const().to_i64_2();
    assert!(((c) == (3_i64)));
    assert!(((d) == (4_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
