extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
static mut inner_const_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct C {}
impl C {
    pub unsafe fn get(this: *mut Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_0));
    }
}
pub static mut inner_const_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub type anon_3 = u32;
pub const anon_3_kValue: anon_3 = 3;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct S {}
impl S {
    pub unsafe fn f() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2));
    }
}
pub static mut counter_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 10 });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: C = unsafe { <C>::zero_init() };
    assert!(((unsafe { C::get(&raw mut c,) }) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_1)) == (2)));
    let mut s: S = unsafe { <S>::zero_init() };
    let mut p: *mut S = (&mut s as *mut S);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_1)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_1)) == (2)));
    assert!(((anon_3_kValue as i32) == (3)));
    assert!(((anon_3_kValue as i32) == (3)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) = 20;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (20)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) += 5;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (25)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (25)));
    assert!(((unsafe { S::f() }) == (25)));
    assert!(((unsafe { S::f() }) == (25)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const inner_const_0);
    std::cell::LazyCell::force(&*&raw const inner_const_1);
    std::cell::LazyCell::force(&*&raw const counter_2);
}
