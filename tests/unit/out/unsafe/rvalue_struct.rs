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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(value(i32), value(i32))]
pub struct S {
    pub a: i32,
    pub b: i32,
}
impl ConstructibleFromUnsafe<(i32, i32)> for S {
    unsafe fn constructor(this: *mut Self, (mut a, mut b): (i32, i32)) {
        (&raw mut (*this).a).write(a);
        (&raw mut (*this).b).write(b);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(s1, S, (i32, i32,), (1, 2,));
    let s2: *mut S = &mut s1;
    assert!((((*s2).a) == (1)));
    assert!((((*s2).b) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
