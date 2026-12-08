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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_Named {
    pub a: i32,
    pub b: i32,
}
impl IsNothrowMoveConstructible for Outer_Named {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer_Named {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    pub c: i32,
    pub d: i32,
}
impl IsNothrowMoveConstructible for anon_0 {
    type Type = TrueType;
}
impl IsCopyConstructible for anon_0 {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_1 {
    pub g: i32,
    pub h: i32,
}
impl IsNothrowMoveConstructible for anon_1 {
    type Type = TrueType;
}
impl IsCopyConstructible for anon_1 {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_2 {
    pub e: i32,
    pub f: i32,
}
impl IsNothrowMoveConstructible for anon_2 {
    type Type = TrueType;
}
impl IsCopyConstructible for anon_2 {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_4 {
    pub j: i32,
}
impl IsNothrowMoveConstructible for anon_4 {
    type Type = TrueType;
}
impl IsCopyConstructible for anon_4 {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_5 {
    pub k: i32,
}
impl IsNothrowMoveConstructible for anon_5 {
    type Type = TrueType;
}
impl IsCopyConstructible for anon_5 {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_3 {
    pub i: i32,
    pub inner_named: anon_4,
    pub anon_5: anon_5,
}
impl IsNothrowMoveConstructible for anon_3 {
    type Type = TrueType;
}
impl IsCopyConstructible for anon_3 {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer {
    pub named: Outer_Named,
    pub anonymous_named_0: anon_0,
    pub anonymous_named_1: anon_1,
    pub anon_2: anon_2,
    pub anon_3: anon_3,
}
impl IsNothrowMoveConstructible for Outer {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer {
    type Type = TrueType;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut o: Outer = <Outer>::default();
    o.named.a = 1;
    o.named.b = 2;
    o.anonymous_named_0.c = 3;
    o.anonymous_named_0.d = 4;
    o.anonymous_named_1.g = 5;
    o.anonymous_named_1.h = 6;
    o.anon_2.e = 7;
    o.anon_2.f = 8;
    o.anon_3.i = 9;
    o.anon_3.inner_named.j = 10;
    o.anon_3.anon_5.k = 11;
    assert!(((o.named.a) == (1)));
    assert!(((o.named.b) == (2)));
    assert!(((o.anonymous_named_0.c) == (3)));
    assert!(((o.anonymous_named_0.d) == (4)));
    assert!(((o.anonymous_named_1.g) == (5)));
    assert!(((o.anonymous_named_1.h) == (6)));
    assert!(((o.anon_2.e) == (7)));
    assert!(((o.anon_2.f) == (8)));
    assert!(((o.anon_3.i) == (9)));
    assert!(((o.anon_3.inner_named.j) == (10)));
    assert!(((o.anon_3.anon_5.k) == (11)));
    let mut s: anon_6 = <anon_6>::default();
    s.x = 1;
    s.z = 2;
    assert!(
        ({
            s.x = 1;
            s.x
        } != 0)
    );
    assert!(
        ({
            s.z = 2;
            s.z
        } != 0)
    );
    return 0;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_6 {
    pub x: i32,
    pub z: i32,
}
impl IsNothrowMoveConstructible for anon_6 {
    type Type = TrueType;
}
impl IsCopyConstructible for anon_6 {
    type Type = TrueType;
}
pub unsafe fn __cpp2rust_init_globals() {}
