extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i64 = (-1_i32 as i64);
    let mut pp: anon_0 = <anon_0>::default();
    pp.as_signed = (&mut x as *mut i64);
    (*pp.as_unsigned) = 42_u64;
    assert!(((x) == (42_i64)));
    return 0;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub union anon_0 {
    pub as_unsigned: *mut u64,
    pub as_signed: *mut i64,
}
impl Default for anon_0 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
