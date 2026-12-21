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
    let mut f: f32 = 1_f32;
    let mut bits: *mut u32 = ((&mut f as *mut f32) as *mut u32);
    assert!(((*bits) == (1065353216_u32)));
    (*bits) = 1073741824_u32;
    assert!(((f) == (2_f32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
