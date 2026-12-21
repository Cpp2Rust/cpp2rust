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
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn sum_0(mut p: Point) -> i32 {
    return ((p.x) + (p.y));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: Option<Box<Point>> = Some(Box::new(Point { x: 3, y: 4 }));
    let _dtor_p = std::mem::DropGuard::new(&raw mut p, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(p)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
    .x += 10;
    (*(p)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
    .y = (((*(p)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
    .x) + ((*(p)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
    .y));
    let mut s: i32 = sum_0(
        (*(p)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point)),
    );
    assert!(((s) == (30)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
