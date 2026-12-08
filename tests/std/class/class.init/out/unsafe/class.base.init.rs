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
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p13_3_member_reads_earlier_member_Pair {
    pub first: i32,
    pub second: i32,
}
impl p13_3_member_reads_earlier_member_Pair {
    pub unsafe fn constructor_1(this: *mut Self, mut first: i32) {
        (&raw mut (*this).first).write(first);
        (&raw mut (*this).second).write((((*this).first) + (1)));
    }
}
impl IsNothrowMoveConstructible for p13_3_member_reads_earlier_member_Pair {
    type Type = TrueType;
}
impl IsCopyConstructible for p13_3_member_reads_earlier_member_Pair {
    type Type = TrueType;
}
pub unsafe fn test_0() {
    object!(
        pair,
        p13_3_member_reads_earlier_member_Pair::constructor_1(5)
    );
    assert!(((pair.first) == (5)));
    assert!(((pair.second) == (6)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
