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
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct S {
    pub v: Vec<i32>,
    pub a: i32,
}
impl MoveConstructibleUnsafe for S {
    unsafe fn move_constructor(&mut self, _a0: *mut S) {
        (&raw mut self.v).write(std::mem::take(&mut (*_a0).v));
        (&raw mut self.a).write((*_a0).a);
    }
}
impl MoveAssignableUnsafe for S {
    unsafe fn move_assign(&mut self, _a0: *mut S) -> *mut S {
        {
            self.v = std::mem::take(&mut (*_a0).v);
        };
        self.a = (*_a0).a;
        return &mut (*(self as *mut S));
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
    {
        let __a1 = 1;
        s.v.push(__a1)
    };
    'loop_: for e in IterRange::new(s.v.begin(), s.v.end()) {
        let mut e: i32 = (*e.iter_deref());
        s.a.postfix_inc();
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
