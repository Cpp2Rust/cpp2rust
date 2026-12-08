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
pub struct p1_null_distinct_from_first_member_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl IsNothrowMoveConstructible for p1_null_distinct_from_first_member_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_null_distinct_from_first_member_HasTwoInts {
    type Type = TrueType;
}
pub fn test_0() {
    let mut null_pm: DataMemberPointer = DataMemberPointer::null();
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p1_null_distinct_from_first_member_HasTwoInts,
        first
    ) as isize);
    let mut second_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p1_null_distinct_from_first_member_HasTwoInts,
        second
    ) as isize);
    assert!((first_pm != null_pm));
    assert!((second_pm != null_pm));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
