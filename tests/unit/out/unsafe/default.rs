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
pub struct Pointers {
    pub x1: *mut i32,
    pub x2: *const i32,
    pub x3: [*mut i32; 5],
    pub x4: [*const i32; 10],
    pub x5: i32,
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
pub struct SmallArrays {
    pub a: [i32; 32],
    pub f: Option<unsafe fn(i32) -> i32>,
    pub fs: [Option<unsafe fn(i32) -> i32>; 2],
    pub p: [Pointers; 2],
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct BigArray {
    pub a: [i32; 33],
}
impl Default for BigArray {
    fn default() -> Self {
        unsafe { BigArray { a: [0_i32; 33] } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut default_pointers: *mut Pointers =
        libcc2rs::alloc_array_unsafe::<Pointers>(10_usize, || <Pointers>::default());
    {
        let __p = default_pointers;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut small: *mut SmallArrays =
        libcc2rs::alloc_array_unsafe::<SmallArrays>(2_usize, || <SmallArrays>::default());
    {
        let __p = small;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut big: *mut BigArray =
        libcc2rs::alloc_array_unsafe::<BigArray>(2_usize, || <BigArray>::default());
    {
        let __p = big;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
