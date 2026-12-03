extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut total_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(value(i32))]
pub struct S {}
impl ConstructibleFromUnsafe<(i32,)> for S {
    unsafe fn constructor(this: *mut Self, (mut x,): (i32,)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) += x;
    }
}
impl ConvertibleToUnsafe<S> for i32 {}
pub static mut a_1: std::cell::LazyCell<S> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: S = <S>::zero_init();
        <S as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (1,));
        __v
    }
});
pub static mut b_2: std::cell::LazyCell<S> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: S = <S>::zero_init();
        <S as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (10,));
        __v
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (11)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const total_0);
    std::cell::LazyCell::force(&*&raw const a_1);
    std::cell::LazyCell::force(&*&raw const b_2);
}
