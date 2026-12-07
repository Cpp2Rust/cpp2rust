#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn for_switch_for_break_0(mut n: i32) -> i32 {
    let mut r: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                'switch: {
                    match { i } {
                        __v if __v == 1 => {
                            {
                                let mut j: i32 = 0;
                                'loop_: while ((j) < (10)) {
                                    'for_body: {
                                        if ((j) == (2)) {
                                            break 'loop_;
                                        }
                                        r += 1;
                                    }
                                    PrefixIncrement::prefix_increment((&mut j).bind_lvalue());
                                }
                            }
                            r += 100;
                            break 'switch;
                        }
                        _ => {
                            r += 10;
                            break 'switch;
                        }
                    }
                };
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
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
    assert!(((for_switch_for_break_0(3,)) == (122)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
