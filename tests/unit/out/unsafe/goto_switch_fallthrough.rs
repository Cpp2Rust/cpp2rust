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
pub unsafe fn sm_0(mut n: i32) -> i32 {
    let mut ret: i32 = 0_i32;
    goto_block!({
        '__entry: {
            ret = 0;
            switch!(match n {
                __v if __v == 0 => {
                    ret += 1;
                }
                __v if __v == 1 => {
                    ret += 10;
                    goto!('out);
                }
                _ => {
                    ret += 100;
                    break;
                }
            });
            ret += 1000;
        }
        'out: {
            return ret;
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
    assert!(((sm_0(0,)) == (11)));
    assert!(((sm_0(1,)) == (10)));
    assert!(((sm_0(9,)) == (1100)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
