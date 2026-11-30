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
    Default,
)]
pub struct S {
    pub a: i32,
    pub b: i32,
}
impl S {
    pub unsafe fn construct(&mut self, mut a: i32, mut b: i32) {
        (&raw mut self.a).write(a);
        (&raw mut self.b).write(b);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s1: S = {
        let mut __v: S = <S>::zero_init();
        S::construct(&mut __v, { 1 }, { 2 });
        __v
    };
    let s2: *mut S = &mut s1;
    assert!((((*s2).a) == (1)));
    assert!((((*s2).b) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
