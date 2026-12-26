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
pub unsafe fn set_0(mut ref_: *mut i32, mut val: i32) {
    (*((ReferenceBinding::bind_lvalue((ref_))).as_ptr() as *mut i32)) = val;
}
pub unsafe fn read_1(mut ref_: *mut i32) -> i32 {
    let r: *mut i32 = ((ReferenceBinding::bind_lvalue((ref_))).as_ptr() as *mut i32);
    return (*r);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i1: i32 = 10;
    let mut ref_1: *mut i32 = (&mut i1).bind_lvalue().as_ptr();
    (*((ReferenceBinding::bind_lvalue((ref_1))).as_ptr() as *mut i32)) = 20;
    let i2: *mut i32 = ((ReferenceBinding::bind_lvalue((ref_1))).as_ptr() as *mut i32);
    (*i2) += 5;
    write!(
        (*((libcc2rs::cout_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
        "{:}\n",
        i1,
    );
    let mut i3: i32 = 1;
    let mut i4: i32 = 2;
    let mut ref_3: *mut i32 = (&mut i3).bind_lvalue().as_ptr();
    let mut ref_4: *mut i32 = (&mut i4).bind_lvalue().as_ptr();
    (*((ReferenceBinding::bind_lvalue((ref_3))).as_ptr() as *mut i32)) =
        (ReferenceBinding::bind_lvalue((ref_4)).read());
    write!(
        (*((libcc2rs::cout_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
        "{:} {:}\n",
        i3,
        i4,
    );
    set_0(ref_1, 99);
    write!(
        (*((libcc2rs::cout_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
        "{:} {:}\n",
        i1,
        read_1(ref_1,),
    );
    let mut point: Point = Point { x: 3, y: 4 };
    let mut point_ref: *mut Point = (&mut point).bind_lvalue().as_ptr();
    (*((ReferenceBinding::bind_lvalue((point_ref))).as_ptr() as *mut Point)).x = 30;
    (*((ReferenceBinding::bind_lvalue((point_ref))).as_ptr() as *mut Point)).y = 40;
    write!(
        (*((libcc2rs::cout_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
        "{:} {:}\n",
        point.x,
        point.y,
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
