#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut a0: UnsafeRandomAccessIterator<i32>) {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut vec_: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (4_usize,));
        __v
    };
    let mut it: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
        (&mut vec_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    foo_0((it).clone());
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
