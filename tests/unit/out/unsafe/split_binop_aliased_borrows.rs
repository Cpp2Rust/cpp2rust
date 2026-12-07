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
    let mut v: Vec<i32> = Vec::from([1, 2]);
    let mut p: UnsafeRandomAccessIterator<i32> = v.begin();
    let r: *const i32 = &v[(1_usize)];
    (*p.iter_deref()) = (*r);
    assert!(((v[(0_usize)]) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
