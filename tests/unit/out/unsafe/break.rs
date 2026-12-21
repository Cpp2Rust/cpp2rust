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
pub unsafe fn for_test_0(n: i32) -> i32 {
    let mut x: i32 = 0;
    {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                x += 1;
                if ((x) == (100)) {
                    break 'loop_;
                }
                {
                    let mut k: i32 = 0;
                    let mut w: i32 = 0;
                    'loop_: while ((w) < (j)) {
                        'for_body: {
                            break 'loop_;
                        }
                        {
                            {
                                w += 1;
                                k += 1
                            };
                            i += k
                        };
                    }
                }
                x = ((x) + (1));
            }
            {
                j = i;
                i += 1
            };
        }
    }
    return x;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((for_test_0(200,)) == (400)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
