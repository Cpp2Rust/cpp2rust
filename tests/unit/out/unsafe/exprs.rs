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
pub struct X {
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Y {
    pub x: X,
    pub p: *mut X,
}
impl Y {
    pub unsafe fn foo(self: LvalueRef<Self>) -> LvalueRef<X> {
        let this = (self.as_ptr() as *mut Y);
        return LvalueRef::bind(&mut (*this).x);
    }
    pub unsafe fn ptr(self: LvalueRef<Self>) -> *mut X {
        let this = (self.as_ptr() as *mut Y);
        return (&mut (*this).x as *mut X);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x1: i32 = 5;
    let mut x2: i32 = x1;
    let mut x3: i32 = ((x1) + (5));
    let mut x4: i32 = ((x3) + (x2));
    x1 = 5;
    x2 = x1;
    x3 = ((x1) + (5));
    x4 = ((x3) + (x2));
    let mut p1: *mut i32 = (&mut x1 as *mut i32);
    p1 = (&mut x2 as *mut i32);
    (*p1) = x1;
    (*p1) = (((x1) + (x4)) + (1));
    let mut x5: i32 = (*p1);
    let mut x6: i32 = (((*p1) + (x3)) + (5));
    let r: *mut i32 = &mut x1;
    (*r) = 5;
    (*r) = ((*p1) + (5));
    let mut x7: i32 = (*r);
    let mut x8: i32 = (((*r) + (x1)) + (5));
    let mut p2: *mut i32 = (r);
    let mut x: X = X { x: 1 };
    let mut y: Y = Y {
        x: X { x: 0 },
        p: (&mut x as *mut X),
    };
    y.x.x = 5;
    (*(((&raw mut y).bind_lvalue().foo()).as_ptr() as *mut X)).x = 1;
    (*y.p).x = 10;
    let mut p3: *mut Y = (&mut y as *mut Y);
    (*(*p3).p).x = 100;
    (*(&raw mut y).bind_lvalue().ptr()).x = 1;
    (*(&raw mut y).bind_lvalue().ptr()).x = 50;
    assert!(((x.x) == (100)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
