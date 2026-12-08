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
pub struct p1_null_distinct_from_first_member_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p1_null_distinct_from_first_member_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_null_distinct_from_first_member_HasTwoInts {
    type Type = TrueType;
}
pub unsafe fn test_0() {
    let mut null_pm: DataMemberPointer = DataMemberPointer::null();
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p1_null_distinct_from_first_member_HasTwoInts,
        first
    ) as isize);
    let mut second_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p1_null_distinct_from_first_member_HasTwoInts,
        second
    ) as isize);
    assert!(((first_pm) != (null_pm)));
    assert!(((second_pm) != (null_pm)));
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
