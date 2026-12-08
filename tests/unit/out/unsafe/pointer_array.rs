#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct StackArray {
    pub arr: [*mut i32; 3],
}
impl IsNothrowMoveConstructible for StackArray {
    type Type = TrueType;
}
impl IsCopyConstructible for StackArray {
    type Type = TrueType;
}
pub unsafe fn IncrementAll_0(s: *mut StackArray) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (*(*s).arr[(i) as usize]) += 1;
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 0;
    let mut s: StackArray = StackArray {
        arr: [
            (&mut x as *mut i32),
            (&mut x as *mut i32),
            (&mut x as *mut i32),
        ],
    };
    IncrementAll_0(&mut s);
    assert!(((x) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
