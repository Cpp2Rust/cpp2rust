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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut out: i32 = 0;
    let mut i: i32 = 0;
    'loop_: while ((i) < (10)) {
        if (((i) % (2)) == (0)) {
            i.prefix_inc();
            continue 'loop_;
        }
        out.prefix_inc();
        i.prefix_inc();
    }
    {
        let mut j: i32 = 0;
        'loop_: while ((j) < (10)) {
            'for_body: {
                if (((i) % (2)) == (0)) {
                    break 'for_body;
                }
                out.prefix_inc();
            }
            j.postfix_inc();
        }
    }
    {
        let mut k1: i32 = 0;
        'loop_: while ((k1) < (5)) {
            'for_body: {
                {
                    let mut k2: i32 = 0;
                    'loop_: while ((k2) < (5)) {
                        'for_body: {
                            let mut k3: i32 = 0;
                            'loop_: while ((k3) < (5)) {
                                if (((((k1) + (k2)) + (k3)) % (2)) == (0)) {
                                    k3.postfix_inc();
                                    continue 'loop_;
                                }
                                out.prefix_inc();
                                k3.postfix_inc();
                            }
                            if ((((k1) + (k2)) % (2)) == (0)) {
                                break 'for_body;
                            }
                            out.prefix_inc();
                        }
                        k2.postfix_inc();
                    }
                }
                if (((k1) % (2)) == (0)) {
                    break 'for_body;
                }
                out.prefix_inc();
            }
            k1.postfix_inc();
        }
    }
    assert!(((out) == (81)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
