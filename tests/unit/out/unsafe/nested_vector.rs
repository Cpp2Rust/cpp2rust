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
    let mut v1: Vec<Vec<i32>> = Vec::new();
    let mut v2: Vec<i32> = Vec::from([1]);
    v1.push_copied(&mut v2);
    assert!(
        (((*{
            let __n = v1.len() - 1;
            &mut v1[__n]
        })[0_usize])
            == (1))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
