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
pub unsafe fn run_0() -> i32 {
    let mut i: i32 = 0;
    let mut runs: i32 = 0;
    let mut __do_while = true;
    'loop_: while __do_while || ((i) < (4)) {
        __do_while = false;
        runs += 1;
        i += 1;
        if ((i) == (4)) {
            continue 'loop_;
        }
    }
    return runs;
}
pub unsafe fn nested_1() -> i32 {
    let mut oi: i32 = 0;
    let mut runs: i32 = 0;
    let mut __do_while = true;
    'loop_: while __do_while || ((oi) < (2)) {
        __do_while = false;
        oi += 1;
        let mut ii: i32 = 0;
        let mut __do_while = true;
        'loop_: while __do_while || ((ii) < (3)) {
            __do_while = false;
            runs += 1;
            ii += 1;
            if ((ii) == (3)) {
                continue 'loop_;
            }
        }
    }
    return runs;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((run_0()) == (4)));
    assert!(((nested_1()) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
