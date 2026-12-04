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
pub struct Test {
    pub x: i32,
}
impl Test {
    pub unsafe fn inc(this: *mut Self) {
        (*this).x.postfix_inc();
    }
    pub unsafe fn dec(this: *mut Self) {
        (*this).x.postfix_dec();
    }
    pub unsafe fn as_ptr(this: *mut Self) -> *mut i32 {
        return (&mut (*this).x as *mut i32);
    }
    pub unsafe fn update(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).x = ((x) + (y));
    }
}
pub unsafe fn Update_0(mut t: *mut Test) -> *mut Test {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    x.prefix_inc();
    (unsafe { Test::update(&raw mut (*t), x, y) });
    x = (*t).x;
    y = (*t).x;
    (unsafe { Test::update(&raw mut (*t), x, y) });
    return t;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t1: Test = Test { x: 100 };
    let mut t2: *mut Test = (unsafe { Update_0((&mut t1 as *mut Test)) });
    let mut t3: *mut Test = std::ptr::null_mut();
    t3 = t2;
    (*t3).x = 15;
    (*(unsafe { Test::as_ptr(&raw mut (*t3)) })) += 10;
    assert!((((((*t3).x) + ((*t2).x)) + (t1.x)) == (75)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
