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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct S {
    pub n: i32,
    pub step: i32,
}
impl S {
    pub unsafe fn add(this: *mut Self, mut k: i32) {
        (*this).n += k;
    }
    pub unsafe fn scaled(this: *const Self) -> i32 {
        return (((*this).n) * ((*this).step));
    }
    pub unsafe fn bump(this: *mut Self, mut by: i32) {
        let mut inc: FnPtr<fn(i32)> = lambda_unsafe!(
            {
                let this_: *mut S = this;
            },
            |mut k: i32| {
                (*this_).n += k;
            }
        );
        (unsafe { inc.call(by) });
        (unsafe { inc.call(by) });
    }
    pub unsafe fn bump_via_method(this: *mut Self, mut by: i32) {
        let mut inc: FnPtr<fn(i32)> = lambda_unsafe!(
            {
                let this_: *mut S = this;
            },
            |mut k: i32| {
                (unsafe { S::add(&raw mut (*this_), k) });
            }
        );
        (unsafe { inc.call(by) });
    }
    pub unsafe fn read_scaled(this: *const Self) -> i32 {
        let mut get: FnPtr<fn() -> i32> = lambda_unsafe!(
            {
                let this_: *const S = this;
            },
            || -> i32 {
                return (unsafe { S::scaled(&raw const (*this_)) });
            }
        );
        return (unsafe { get.call() });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { n: 0, step: 2 };
    (unsafe { S::bump(&raw mut s, 3) });
    assert!(((s.n) == (6)));
    (unsafe { S::bump_via_method(&raw mut s, 4) });
    assert!(((s.n) == (10)));
    assert!(((unsafe { S::read_scaled(&raw const s,) }) == (20)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
