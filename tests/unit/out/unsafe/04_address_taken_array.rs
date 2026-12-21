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
    let mut arr2: [i32; 2] = [2, 2];
    arr2[(0) as usize] = 3;
    arr2[(1) as usize] = 4;
    let mut arr2_ptr: *mut i32 = arr2.as_mut_ptr();
    (*arr2_ptr.offset((0) as isize)) = 5;
    (*arr2_ptr.offset((1) as isize)) = 6;
    let arr2_ref1: *mut i32 = &mut arr2[(1) as usize];
    (*arr2_ref1) = 7;
    assert!((((arr2[(0) as usize]) + (arr2[(1) as usize])) == (12)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
