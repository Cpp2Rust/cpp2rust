#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
pub struct XX {
    pub x: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut obj: XX = <XX>::default();
    let mut ptr: *mut XX = (&mut obj as *mut XX);
    (*ptr).x = 2;
    let mut c: bool = false;
    let mut r: i32 = if c { obj.x } else { (*ptr).x };
    let mut p: *mut i32 = (&mut obj.x as *mut i32);
    assert!((((*p) + (r)) == (4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
