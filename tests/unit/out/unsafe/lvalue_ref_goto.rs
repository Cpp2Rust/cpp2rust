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
    temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
    let mut r: *const i32 = <*const i32>::default();
    goto_block!({
        '__entry: {
            r = temporary!(__tmp_0 = 5);
            goto!('body);
        }
        'body: {
            assert!(((*r) == (5)));
            return 0;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {}
