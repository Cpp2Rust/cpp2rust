extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Inner {
    pub x: i32,
    pub y: i32,
}
impl DefaultConstructibleUnsafe for Inner {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).x).write(3);
        (&raw mut (*this).y).write(4);
    }
}
impl Default for Inner {
    fn default() -> Self {
        unsafe { Inner { x: 3, y: 4 } }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct S {
    pub a: i32,
    pub b: libc::c_char,
    pub c: Inner,
    pub d: Inner,
}
impl DefaultConstructibleUnsafe for S {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).a).write(1);
        (&raw mut (*this).b).write((2 as libc::c_char));
        (&raw mut (*this).c).write(<Inner>::default());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).d);
    }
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct Boxed_int_ {
    pub v: i32,
    pub tag: i32,
}
impl Boxed_int_ {
    pub unsafe fn construct(this: *mut Self, mut x: i32, mut t: i32) {
        (&raw mut (*this).v).write(x);
        (&raw mut (*this).tag).write(t);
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
    object_unsafe!(s, S);
    assert!(((s.a) == (1)));
    assert!(((s.b as i32) == (2)));
    assert!(((s.c.x) == (3)));
    assert!(((s.c.y) == (4)));
    assert!(((s.d.x) == (3)));
    assert!(((s.d.y) == (4)));
    object_unsafe!(boxed, Boxed_int_(5, 9));
    assert!(((boxed.v) == (5)));
    assert!(((boxed.tag) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
