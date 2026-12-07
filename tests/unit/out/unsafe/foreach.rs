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
    let mut v: Vec<i32> = Vec::new();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                v.push_copied(&mut i);
            }
            i.prefix_inc();
        }
    }
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(v.begin(), v.end()) {
        let mut x: i32 = (*x.iter_deref());
        sum += x;
    }
    assert!(((sum) == (45)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
