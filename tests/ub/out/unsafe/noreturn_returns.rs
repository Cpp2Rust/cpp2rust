#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn other_0(mut x: *mut i32) {
    (*x).prefix_inc();
}
pub unsafe fn returns_1(mut x: *mut i32) -> ! {
    if ((*x) > (0)) {
        panic!("ub: noreturn function returns");
    }
    other_0(x);
    panic!("ub: noreturn function returns");
}
pub unsafe fn falls_off_2(mut x: *mut i32) -> ! {
    (*x).prefix_inc();
    panic!("ub: noreturn function returns")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 0;
    returns_1((&mut x as *mut i32));
    falls_off_2((&mut x as *mut i32));
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
