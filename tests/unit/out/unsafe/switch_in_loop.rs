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
pub unsafe fn switch_in_loop_0(mut n: i32) -> i32 {
    let mut r: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                'switch: {
                    match { ((i) % (3)) } {
                        __v if __v == 0 => {
                            r += 1;
                            break 'switch;
                        }
                        __v if __v == 1 => {
                            r += 2;
                            break 'switch;
                        }
                        _ => {
                            r += 3;
                            break 'switch;
                        }
                    }
                };
                r += 10;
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
    assert!(((switch_in_loop_0(6,)) == (72)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
