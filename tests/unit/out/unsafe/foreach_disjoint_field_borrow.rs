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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct S {
    pub v: Vec<i32>,
    pub a: i32,
}
impl DefaultConstructibleUnsafe for S {
    unsafe fn default_constructor(&mut self) {
        (&raw mut self.v).write(Vec::new());
        (&raw mut self.a).write(0_i32);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = <S>::zero_init();
    DefaultConstructibleUnsafe::default_constructor(&mut s);
    {
        let __a1 = move_constructed_unsafe(&raw mut 1);
        s.v.push(__a1)
    };
    'loop_: for e in IterRange::new(s.v.begin(), s.v.end()) {
        let mut e: i32 = (*e.iter_deref());
        s.a.postfix_inc();
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
