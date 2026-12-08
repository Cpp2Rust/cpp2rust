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
    object!(vec_, UnsafeCxxVector<i32>, |vec_| Constructor::constructor(
        (vec_),
        (4_usize,)
    ));
    let mut it: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin((&mut vec_).bind_lvalue());
    foo_0({
        let mut __v: UnsafeRandomAccessIterator<i32> = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor((&raw mut __v), (&mut it).bind_lvalue_const());
        __v
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
