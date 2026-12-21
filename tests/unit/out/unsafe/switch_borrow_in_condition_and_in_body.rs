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
pub unsafe fn borrow_in_condition_and_in_body_0(mut x: i32) -> i32 {
    switch!(match x {
        __v if __v == 0 => {}
        _ => {
            return ((x) + (1));
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((borrow_in_condition_and_in_body_0(0,)) == (1)));
    assert!(((borrow_in_condition_and_in_body_0(1,)) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
