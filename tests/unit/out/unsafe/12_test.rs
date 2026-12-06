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
    let mut v: Vec<Vec<i32>> = Vec::new();
    match ((&mut Vec::from_fn(10_usize, |_| 0_i32) as *mut Vec<i32>),) {
        (__tmp_0,) => v.push_moved(__tmp_0),
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
