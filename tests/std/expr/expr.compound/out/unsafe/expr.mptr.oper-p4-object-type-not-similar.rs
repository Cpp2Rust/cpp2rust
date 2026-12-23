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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct HasTwoInts {
    pub first: i32,
    pub second: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct HasTwoShorts {
    pub first: i16,
    pub second: i16,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut pm: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(HasTwoInts, second) as isize);
    let mut obj: HasTwoShorts = HasTwoShorts {
        first: 3_i16,
        second: 4_i16,
    };
    return (*((&mut obj as *mut HasTwoShorts) as *mut HasTwoInts)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>());
}
pub unsafe fn __cpp2rust_init_globals() {}
