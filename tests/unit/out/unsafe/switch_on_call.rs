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
pub unsafe fn double_it_0(mut v: i32) -> i32 {
    return ((v) * (2));
}
pub unsafe fn switch_on_call_1(mut x: i32) -> i32 {
    'switch: {
        match { double_it_0(x) } {
            __v if __v == 0 => {
                return 100;
            }
            __v if __v == 2 => {
                return 200;
            }
            __v if __v == 4 => {
                return 400;
            }
            _ => {
                return -1_i32;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((switch_on_call_1(0,)) == (100)));
    assert!(((switch_on_call_1(1,)) == (200)));
    assert!(((switch_on_call_1(2,)) == (400)));
    assert!(((switch_on_call_1(99,)) == (-1_i32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
