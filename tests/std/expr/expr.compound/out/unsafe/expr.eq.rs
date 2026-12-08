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
pub struct p4_1_both_null_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p4_1_both_null_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p4_1_both_null_HasTwoInts {
    type Type = TrueType;
}
pub unsafe fn test_0() {
    let mut first_null: DataMemberPointer = DataMemberPointer::null();
    let mut second_null: DataMemberPointer = DataMemberPointer::null();
    assert!(((first_null) == (second_null)));
    assert!(!((first_null) != (second_null)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_2_one_null_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p4_2_one_null_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p4_2_one_null_HasTwoInts {
    type Type = TrueType;
}
pub unsafe fn test_1() {
    let mut null_pm: DataMemberPointer = DataMemberPointer::null();
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p4_2_one_null_HasTwoInts,
        first
    ) as isize);
    assert!(((first_pm) != (null_pm)));
    assert!(!((first_pm) == (null_pm)));
    assert!(((null_pm) != (first_pm)));
    assert!(!((null_pm) == (first_pm)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union p4_5_members_of_same_union_HasTwoIntMembers {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p4_5_members_of_same_union_HasTwoIntMembers {
    type Type = TrueType;
}
impl IsCopyConstructible for p4_5_members_of_same_union_HasTwoIntMembers {
    type Type = TrueType;
}
pub unsafe fn test_2() {
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(0);
    let mut second_pm: DataMemberPointer = DataMemberPointer::from_offset(0);
    assert!(((first_pm) == (second_pm)));
    assert!(!((first_pm) != (second_pm)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_data_members_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for p4_6_data_members_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p4_6_data_members_HasTwoInts {
    type Type = TrueType;
}
pub unsafe fn test_3() {
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p4_6_data_members_HasTwoInts,
        first
    ) as isize);
    let mut also_first_pm: DataMemberPointer = DataMemberPointer::from_offset(
        ::std::mem::offset_of!(p4_6_data_members_HasTwoInts, first) as isize,
    );
    let mut second_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p4_6_data_members_HasTwoInts,
        second
    ) as isize);
    assert!(((first_pm) == (also_first_pm)));
    assert!(!((first_pm) != (also_first_pm)));
    assert!(((first_pm) != (second_pm)));
    assert!(!((first_pm) == (second_pm)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
