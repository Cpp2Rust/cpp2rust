extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p4_1_both_null_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl IsNothrowMoveConstructible for p4_1_both_null_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p4_1_both_null_HasTwoInts {
    type Type = TrueType;
}
pub fn test_0() {
    let mut first_null: DataMemberPointer = DataMemberPointer::null();
    let mut second_null: DataMemberPointer = DataMemberPointer::null();
    assert!((first_null == second_null));
    assert!(!(first_null != second_null));
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p4_2_one_null_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl IsNothrowMoveConstructible for p4_2_one_null_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p4_2_one_null_HasTwoInts {
    type Type = TrueType;
}
pub fn test_1() {
    let mut null_pm: DataMemberPointer = DataMemberPointer::null();
    let mut first_pm: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(p4_2_one_null_HasTwoInts, first) as isize);
    assert!((first_pm != null_pm));
    assert!(!(first_pm == null_pm));
    assert!((null_pm != first_pm));
    assert!(!(null_pm == first_pm));
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct p4_5_members_of_same_union_HasTwoIntMembers {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl p4_5_members_of_same_union_HasTwoIntMembers {
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn second(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
impl IsNothrowMoveConstructible for p4_5_members_of_same_union_HasTwoIntMembers {
    type Type = TrueType;
}
impl IsCopyConstructible for p4_5_members_of_same_union_HasTwoIntMembers {
    type Type = TrueType;
}
pub fn test_2() {
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(0);
    let mut second_pm: DataMemberPointer = DataMemberPointer::from_offset(0);
    assert!((first_pm == second_pm));
    assert!(!(first_pm != second_pm));
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p4_6_data_members_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl IsNothrowMoveConstructible for p4_6_data_members_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p4_6_data_members_HasTwoInts {
    type Type = TrueType;
}
pub fn test_3() {
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p4_6_data_members_HasTwoInts,
        first
    ) as isize);
    let mut also_first_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p4_6_data_members_HasTwoInts,
        first
    ) as isize);
    let mut second_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p4_6_data_members_HasTwoInts,
        second
    ) as isize);
    assert!((first_pm == also_first_pm));
    assert!(!(first_pm != also_first_pm));
    assert!((first_pm != second_pm));
    assert!(!(first_pm == second_pm));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
