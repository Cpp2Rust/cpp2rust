#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fopen_0(
    mut path: *const libc::c_char,
    mut mode: *const libc::c_char,
) -> *mut ::libc::FILE {
    return std::ptr::null_mut();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut fp: *mut ::libc::FILE = fopen_0(
        (c"irrelevant-file".as_ptr().cast_mut()).cast_const(),
        (c"r".as_ptr().cast_mut()).cast_const(),
    );
    assert!(((fp).is_null()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
