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
    let mut visits: i32 = 0;
    let mut tail: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                goto_block!({
                    '__entry: {}
                    'outer: {
                        visits.postfix_inc();
                        {
                            goto_block!({
                                '__entry: {}
                                'inner: {
                                    if ((i) == (0)) {
                                        break 'loop_;
                                    }
                                }
                            });
                        }
                        tail.postfix_inc();
                    }
                });
            }
            i.postfix_inc();
        }
    }
    assert!(((visits) == (1)));
    assert!(((tail) == (0)));
    visits = 0;
    tail = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                switch!(match i {
                    __v if __v == 0 => {
                        {
                            goto_block!({
                                '__entry: {}
                                'switch_outer: {
                                    visits.postfix_inc();
                                    {
                                        goto_block!({
                                            '__entry: {}
                                            'switch_inner: {
                                                if ((i) == (0)) {
                                                    break;
                                                }
                                            }
                                        });
                                    }
                                    tail.postfix_inc();
                                }
                            });
                        }
                    }
                    __v if __v == 1 => {
                        tail += 10;
                        break;
                    }
                    _ => {
                        tail += 100;
                        break;
                    }
                });
            }
            i.postfix_inc();
        }
    }
    assert!(((visits) == (1)));
    assert!(((tail) == (110)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
