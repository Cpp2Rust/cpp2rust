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
pub struct Foo {
    pub x1: i32,
    pub x2: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: [Foo; 2] = [Foo { x1: 1, x2: 2 }, Foo { x1: 3, x2: 4 }];
    let mut p1: *mut i32 = (&mut arr[(1) as usize].x1 as *mut i32);
    let mut a: i32 = (*p1);
    let mut p2: *mut Foo = (&mut arr[(0) as usize] as *mut Foo);
    assert!((((a) + ((*p2).x2)) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
