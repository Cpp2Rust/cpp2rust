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
    let mut b: i32 = 2;
    let mut b_ptr: *mut i32 = (&mut b as *mut i32);
    (*b_ptr) = 3;
    let mut b_ptr_ptr: *mut *mut i32 = (&mut b_ptr as *mut *mut i32);
    (*(*b_ptr_ptr)) = 4;
    (*b_ptr) = (*(*b_ptr_ptr));
    let mut offset: usize = ((((b_ptr as usize).wrapping_sub(b_ptr as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64)
        as usize);
    assert!(((b) == (4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
