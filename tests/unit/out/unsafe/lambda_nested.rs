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
    pub v: i32,
}
impl S {
    pub unsafe fn nested_this(this: *mut Self) -> i32 {
        let mut outer: FnPtr<fn(i32) -> i32> = lambda_unsafe!(
            {
                let this_: *mut S = this;
            },
            |mut y: i32| -> i32 {
                let mut inner: FnPtr<fn(i32) -> i32> = lambda_unsafe!(
                    {
                        let this_: *mut S = this_;
                        let y: i32 = y;
                    },
                    |mut z: i32| -> i32 {
                        return ((((*this_).v) + (y)) + (z));
                    }
                );
                return (unsafe { inner.call(1) });
            }
        );
        return (unsafe { outer.call(20) });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 10;
    let mut outer: FnPtr<fn(i32) -> i32> = lambda_unsafe!(
        {
            let x: *mut i32 = &mut x;
        },
        |mut y: i32| -> i32 {
            let mut inner: FnPtr<fn(i32) -> i32> = lambda_unsafe!(
                {
                    let x: *mut i32 = x;
                    let y: i32 = y;
                },
                |mut z: i32| -> i32 {
                    return (((*x) + (y)) + (z));
                }
            );
            return (unsafe { inner.call(1) });
        }
    );
    assert!(((unsafe { outer.call(20,) }) == (31)));
    x = 100;
    assert!(((unsafe { outer.call(20,) }) == (121)));
    let mut s: S = S { v: 5 };
    assert!(((unsafe { S::nested_this(&raw mut s,) }) == (26)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
