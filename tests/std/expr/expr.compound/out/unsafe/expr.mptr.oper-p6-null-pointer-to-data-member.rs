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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut pm: DataMemberPointer = DataMemberPointer::null();
    let mut obj: HasTwoInts = HasTwoInts {
        first: 3,
        second: 4,
    };
    return (*(&mut obj as *mut HasTwoInts)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>());
}
pub unsafe fn __cpp2rust_init_globals() {}
