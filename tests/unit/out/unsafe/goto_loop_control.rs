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
pub unsafe fn loopctl_0() -> i32 {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                goto_block!({
                    '__entry: {
                        if ((i) == (1)) {
                            break 'for_body;
                        }
                        if ((i) == (4)) {
                            break 'loop_;
                        }
                        goto!('add);
                    }
                    'add: {
                        sum += 1;
                    }
                });
            }
            i.postfix_inc();
        }
    }
    return sum;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((loopctl_0()) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
