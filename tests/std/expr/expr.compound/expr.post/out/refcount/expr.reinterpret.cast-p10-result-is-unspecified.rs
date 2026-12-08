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
pub struct HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl IsNothrowMoveConstructible for HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for HasTwoInts {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct AlsoHasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl IsNothrowMoveConstructible for AlsoHasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for AlsoHasTwoInts {
    type Type = TrueType;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut converted: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(HasTwoInts, second) as isize);
    return ((converted
        == DataMemberPointer::from_offset(offset_of_field!(AlsoHasTwoInts, second) as isize))
        as i32);
}
pub fn __cpp2rust_init_globals() {}
