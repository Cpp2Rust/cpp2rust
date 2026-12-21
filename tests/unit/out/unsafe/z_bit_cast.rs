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
pub unsafe fn decay_cast_0(mut a1: *mut u32) {}
pub unsafe fn bit_cast_1(mut p: *const ::libc::c_void) {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a1: [u32; 3] = [1_u32, 2_u32, 3_u32];
    decay_cast_0(a1.as_mut_ptr());
    decay_cast_0((&mut a1[(0) as usize] as *mut u32));
    bit_cast_1((a1.as_mut_ptr() as *const ::libc::c_void));
    bit_cast_1(((&mut a1[(0) as usize] as *mut u32) as *const ::libc::c_void));
    bit_cast_1(((&mut a1 as *mut [u32; 3]) as *const ::libc::c_void));
    let mut ptr: *mut ::libc::c_void = (a1.as_mut_ptr() as *mut ::libc::c_void);
    assert!(((ptr) == (a1.as_mut_ptr() as *mut ::libc::c_void)));
    assert!(((*(ptr as *mut u32).offset((0) as isize)) == (a1[(0) as usize])));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
