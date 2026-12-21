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
pub unsafe fn continue_inside_switch_0(mut n: i32) -> i32 {
    let mut r: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                'switch: {
                    match { i } {
                        __v if __v == 0 || __v == 2 || __v == 4 => {
                            break 'for_body;
                        }
                        _ => {
                            r += i;
                            break 'switch;
                        }
                    }
                };
                r += 1000;
            }
            i.prefix_inc();
        }
    }
    return r;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((continue_inside_switch_0(6,)) == ((((1) + (3)) + (5)) + ((3) * (1000)))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
