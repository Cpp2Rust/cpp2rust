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
pub struct S {
    pub n: i32,
}
impl S {
    pub unsafe fn twice(this: *const Self) -> i32 {
        return (((*this).n) * (2));
    }
    pub unsafe fn modify_copy(this: *mut Self) -> i32 {
        let mut f: FnPtr<fn() -> i32> = lambda!(
            {
                let this_: S = (*this);
            },
            || -> i32 {
                (*(&raw mut this_)).n += 10;
                return (*(&raw mut this_)).n;
            }
        );
        let mut r: i32 = f.call();
        return (((r) * (100)) + ((*this).n));
    }
    pub unsafe fn snapshot(this: *mut Self) -> i32 {
        let mut f: FnPtr<fn() -> i32> = lambda!(
            {
                let this_: S = (*this);
            },
            || -> i32 {
                return S::twice(&raw const (*(&raw mut this_)));
            }
        );
        (*this).n = 99;
        return f.call();
    }
    pub unsafe fn mixed(this: *mut Self, mut k: i32) -> i32 {
        let mut f: FnPtr<fn() -> i32> = lambda!(
            {
                let this_: S = (*this);
                let k: i32 = k;
            },
            || -> i32 {
                return (((*(&raw mut this_)).n) + (k));
            }
        );
        (*this).n = 0;
        return f.call();
    }
}
impl IsNothrowMoveConstructible for S {
    type Type = TrueType;
}
impl IsCopyConstructible for S {
    type Type = TrueType;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { n: 1 };
    assert!(((S::modify_copy(&raw mut s,)) == (1101)));
    assert!(((s.n) == (1)));
    assert!(((S::snapshot(&raw mut s,)) == (2)));
    assert!(((s.n) == (99)));
    assert!(((S::mixed(&raw mut s, 1,)) == (100)));
    assert!(((s.n) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
