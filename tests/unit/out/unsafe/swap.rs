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
pub unsafe fn identity_0(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn swap_by_ptr_1(mut a: *mut i32, mut b: *mut i32) {
    let mut tmp: i32 = (*a);
    (*a) = (*b);
    (*b) = tmp;
}
pub unsafe fn swap_by_ref_2(a: LvalueRef<i32>, b: LvalueRef<i32>) {
    let a = (a.as_ptr() as *mut i32);
    let b = (b.as_ptr() as *mut i32);
    let mut tmp: i32 = (*a);
    (*a) = (*b);
    (*b) = tmp;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut local: i32 = 0;
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut c: i32 = identity_0(local);
    let mut p: *mut i32 = (&mut a as *mut i32);
    p = (&mut (b) as *mut i32);
    p = (&mut a as *mut i32);
    swap_by_ptr_1(p, (&mut b as *mut i32));
    swap_by_ref_2(LvalueRef::bind(&mut a), LvalueRef::bind(&mut c));
    assert!(((c) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
