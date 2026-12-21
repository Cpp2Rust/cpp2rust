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
pub unsafe fn switch_complex_cond_0(mut p: *mut i32, mut bias: i32) -> i32 {
    'switch: {
        match { ((*p) + (bias)) } {
            __v if __v == 0 => {
                return 1;
            }
            __v if __v == 5 => {
                return 2;
            }
            __v if __v == 10 => {
                return 3;
            }
            _ => {
                return 0;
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
    let mut p_val: i32 = 5;
    assert!(((switch_complex_cond_0((&mut p_val as *mut i32), 0,)) == (2)));
    assert!(((switch_complex_cond_0((&mut p_val as *mut i32), 5,)) == (3)));
    assert!(((switch_complex_cond_0((&mut p_val as *mut i32), -5_i32,)) == (1)));
    assert!(((switch_complex_cond_0((&mut p_val as *mut i32), 99,)) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
