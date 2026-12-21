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
pub unsafe fn foo_0(a: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    let a = (a.as_ptr() as *const i32);
    return LvalueRef::bind(a);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 1;
    let mut pa: *mut i32 = (&mut a as *mut i32);
    let b: *const i32 = ((foo_0(LvalueRef::bind(&(*pa)))).as_ptr() as *const i32);
    assert!(((*b) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
