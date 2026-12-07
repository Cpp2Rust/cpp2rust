#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn scan_0(mut n: i32) -> i32 {
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                let mut j: i32 = 0_i32;
                goto_block!({
                    '__entry: {
                        j = 0;
                        'loop_: while ((j) < (10)) {
                            if ((j) == (5)) {
                                goto!('next);
                            }
                            total += 1;
                            PrefixIncrement::prefix_increment((&mut j).bind_lvalue());
                        }
                        total += 100;
                    }
                    'next: {
                        total += 1000;
                    }
                });
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    return total;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((scan_0(2,)) == (2010)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
