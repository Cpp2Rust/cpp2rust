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
pub unsafe fn mixed_return_break_0(mut x: i32) -> i32 {
    let mut r: i32 = -1_i32;
    'switch: {
        match { x } {
            __v if __v == 0 => {
                return 100;
            }
            __v if __v == 1 => {
                r = 10;
                break 'switch;
            }
            __v if __v == 2 => {
                return 200;
            }
            _ => {
                r = 99;
                break 'switch;
            }
        }
    };
    return r;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((mixed_return_break_0(0,)) == (100)));
    assert!(((mixed_return_break_0(1,)) == (10)));
    assert!(((mixed_return_break_0(2,)) == (200)));
    assert!(((mixed_return_break_0(99,)) == (99)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
