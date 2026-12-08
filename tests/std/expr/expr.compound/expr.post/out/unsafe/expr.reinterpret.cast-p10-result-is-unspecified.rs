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
pub struct HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for HasTwoInts {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct AlsoHasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for AlsoHasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for AlsoHasTwoInts {
    type Type = TrueType;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut converted: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(HasTwoInts, second) as isize);
    return (((converted)
        == (DataMemberPointer::from_offset(::std::mem::offset_of!(AlsoHasTwoInts, second) as isize)))
        as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
