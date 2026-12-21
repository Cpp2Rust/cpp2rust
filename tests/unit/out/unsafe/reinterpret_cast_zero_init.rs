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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut val: u32 = 0_u32;
    let mut bytes: *mut u8 = ((&mut val as *mut u32) as *mut u8);
    (*bytes.offset((0) as isize)) = 239_u8;
    (*bytes.offset((1) as isize)) = 190_u8;
    (*bytes.offset((2) as isize)) = 173_u8;
    (*bytes.offset((3) as isize)) = 222_u8;
    assert!(((val) == (3735928559_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
