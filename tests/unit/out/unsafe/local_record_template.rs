#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn get_0(mut t: Local_1) -> i32 {
    return (t.x as i32);
}
pub unsafe fn get_2(mut t: Local_3) -> i32 {
    return t.x;
}
pub unsafe fn get_4(mut t: Local_5) -> i32 {
    return t.x;
}
pub unsafe fn get_6(mut t: Local_7) -> i32 {
    return (t.x as i32);
}
pub unsafe fn twice_8(mut t: Local_3) -> i32 {
    return ((t.x) * (2));
}
pub unsafe fn wrap_9(mut v: i32) -> i32 {
    let mut l: Local_5 = Local_5 { x: v };
    return get_4(l);
}
pub unsafe fn wrap_10(mut v: i64) -> i32 {
    let mut l: Local_7 = Local_7 { x: v };
    return get_6(l);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Local_5 {
    pub x: i32,
}
impl IsNothrowMoveConstructible for Local_5 {
    type Type = TrueType;
}
impl IsCopyConstructible for Local_5 {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Local_7 {
    pub x: i64,
}
impl IsNothrowMoveConstructible for Local_7 {
    type Type = TrueType;
}
impl IsCopyConstructible for Local_7 {
    type Type = TrueType;
}
pub unsafe fn other_11() -> i32 {
    let mut l: Local_1 = Local_1 { x: 3_i64, y: 4_i64 };
    return ((get_0(l)) + (l.y as i32));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Local_1 {
    pub x: i64,
    pub y: i64,
}
impl IsNothrowMoveConstructible for Local_1 {
    type Type = TrueType;
}
impl IsCopyConstructible for Local_1 {
    type Type = TrueType;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut l: Local_3 = Local_3 { x: 7 };
    assert!(((get_2(l,)) == (7)));
    assert!(((twice_8(l,)) == (14)));
    assert!(((other_11()) == (7)));
    assert!(((wrap_9(5,)) == (5)));
    assert!(((wrap_10(6_i64,)) == (6)));
    return 0;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Local_3 {
    pub x: i32,
}
impl IsNothrowMoveConstructible for Local_3 {
    type Type = TrueType;
}
impl IsCopyConstructible for Local_3 {
    type Type = TrueType;
}
pub unsafe fn __cpp2rust_init_globals() {}
