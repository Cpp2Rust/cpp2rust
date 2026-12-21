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
    let mut val: u32 = 42_u32;
    let mut original: *mut u32 = (&mut val as *mut u32);
    let mut as_u16: *mut u16 = (original as *mut u16);
    let mut back: *mut u32 = (as_u16 as *mut u32);
    assert!(((back) == (original)));
    assert!(((*back) == (42_u32)));
    let mut as_u8: *mut u8 = (original as *mut u8);
    let mut back2: *mut u32 = (as_u8 as *mut u32);
    assert!(((back2) == (original)));
    assert!(((*back2) == (42_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
