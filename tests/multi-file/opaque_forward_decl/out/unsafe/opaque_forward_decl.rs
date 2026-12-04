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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct container {
    pub p: *mut opaque,
    pub x: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: container = container {
        p: std::ptr::null_mut(),
        x: 42,
    };
    (unsafe { touch_0((&mut c as *mut container)) });
    assert!(((c.x) == (42)));
    assert!(((c.p).is_null()));
    return 0;
}
pub unsafe fn touch_0(mut c: *mut container) {}
#[derive(
    Clone,
    Copy,
    Default,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    ConversionsUnsafe,
)]
pub struct opaque;
pub unsafe fn __cpp2rust_init_globals() {}
