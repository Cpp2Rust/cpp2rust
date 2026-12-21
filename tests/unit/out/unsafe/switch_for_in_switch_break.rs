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
pub unsafe fn for_in_switch_break_0(mut n: i32) -> i32 {
    let mut r: i32 = 0;
    'switch: {
        match { n } {
            __v if __v == 0 => {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (10)) {
                        'for_body: {
                            if ((i) == (3)) {
                                break 'loop_;
                            }
                            r += i;
                        }
                        i.prefix_inc();
                    }
                }
                r += 100;
                break 'switch;
            }
            _ => {
                r = -1_i32;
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
    assert!(((for_in_switch_break_0(0,)) == (103)));
    assert!(((for_in_switch_break_0(99,)) == (-1_i32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
