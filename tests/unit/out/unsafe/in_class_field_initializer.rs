extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub struct Inner {
    pub x: i32,
    pub y: i32,
}
impl Default for Inner {
    fn default() -> Self {
        unsafe { Inner { x: 3, y: 4 } }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub struct S {
    pub a: i32,
    pub b: libc::c_char,
    pub c: Inner,
    pub d: Inner,
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            S {
                a: 1,
                b: (2 as libc::c_char),
                c: <Inner>::default(),
                d: <Inner>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub struct Boxed_int_ {
    pub v: i32,
    pub tag: i32,
}
impl Boxed_int_ {
    pub unsafe fn construct(&mut self, mut x: i32, mut t: i32) {
        (&raw mut self.v).write(x);
        (&raw mut self.tag).write(t);
    }
}
impl Default for Boxed_int_ {
    fn default() -> Self {
        unsafe { <Boxed_int_>::zero_init() }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = <S>::default();
    assert!(((s.a) == (1)));
    assert!(((s.b as i32) == (2)));
    assert!(((s.c.x) == (3)));
    assert!(((s.c.y) == (4)));
    assert!(((s.d.x) == (3)));
    assert!(((s.d.y) == (4)));
    let mut boxed: Boxed_int_ = {
        let mut __v: Boxed_int_ = <Boxed_int_>::zero_init();
        Boxed_int_::construct(&mut __v, { 5 }, { 9 });
        __v
    };
    assert!(((boxed.v) == (5)));
    assert!(((boxed.tag) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
