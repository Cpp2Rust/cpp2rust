#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> = {
        let mut __v: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut bytes: *mut u16 = ((UnsafeCxxVector::data(
        (&mut v as LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>).bind(),
    )) as *mut u16);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
