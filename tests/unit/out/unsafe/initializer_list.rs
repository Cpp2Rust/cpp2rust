#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(mut bytes: Vec<i32>) -> usize {
    let mut buf: *mut Vec<i32> = (Box::leak(Box::new(bytes.clone())) as *mut Vec<i32>);
    let mut n: usize = bytes.len();
    {
        let __p = buf;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((f_0(Vec::from([1, 2, 3,]),)) == (3_usize)));
    let mut v: Vec<i32> = Vec::from([4, 5, 6]);
    assert!(((v.len()) == (3_usize)));
    assert!(((((v[(0_usize)]) + (v[(1_usize)])) + (v[(2_usize)])) == (15)));
    let mut l: Vec<i32> = Vec::from([7, 8]);
    assert!(((l.len()) == (2_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
