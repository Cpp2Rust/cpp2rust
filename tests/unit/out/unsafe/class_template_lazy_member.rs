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
pub struct Point {
    pub x: i32,
}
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
pub struct Box_int_ {
    pub val: i32,
}
impl Box_int_ {
    pub unsafe fn twice(this: *mut Self) -> i32 {
        return (((*this).val) + ((*this).val));
    }
}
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
pub struct Box_Point_ {
    pub val: Point,
}
impl Box_Point_ {
    pub unsafe fn get(this: *mut Self) -> Point {
        return (*this).val;
    }
}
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
pub struct Deduced_int_ {
    pub val: i32,
}
impl Deduced_int_ {
    pub unsafe fn twice(this: *mut Self) -> i32 {
        return (((*this).val) + ((*this).val));
    }
}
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
pub struct Deduced_Point_ {
    pub val: Point,
}
impl Deduced_Point_ {
    pub unsafe fn get(this: *mut Self) -> Point {
        return (*this).val;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i: Box_int_ = Box_int_ { val: 3 };
    assert!(((unsafe { Box_int_::twice(&raw mut i,) }) == (6)));
    let mut p: Box_Point_ = Box_Point_ {
        val: Point { x: 4 },
    };
    assert!((((unsafe { Box_Point_::get(&raw mut p,) }).x) == (4)));
    let mut d: Deduced_int_ = Deduced_int_ { val: 5 };
    assert!(((unsafe { Deduced_int_::twice(&raw mut d,) }) == (10)));
    let mut dp: Deduced_Point_ = Deduced_Point_ {
        val: Point { x: 6 },
    };
    assert!((((unsafe { Deduced_Point_::get(&raw mut dp,) }).x) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
