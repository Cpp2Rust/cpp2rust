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
pub struct Test {
    pub x: i32,
}
impl Test {
    pub unsafe fn inc(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Test);
        (*this).x.postfix_inc();
    }
    pub unsafe fn dec(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Test);
        (*this).x.postfix_dec();
    }
    pub unsafe fn as_ptr_(self: LvalueRef<Self>) -> *mut i32 {
        let this = (self.as_ptr() as *mut Test);
        return (&mut (*this).x as *mut i32);
    }
    pub unsafe fn update(self: LvalueRef<Self>, mut x: i32, mut y: i32) {
        let this = (self.as_ptr() as *mut Test);
        (*this).x = ((x) + (y));
    }
}
pub unsafe fn Update_0(mut t: *mut Test) -> *mut Test {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    x.prefix_inc();
    (&raw mut (*t)).bind_lvalue().update(x, y);
    x = (*t).x;
    y = (*t).x;
    (&raw mut (*t)).bind_lvalue().update(x, y);
    return t;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t1: Test = Test { x: 100 };
    let mut t2: *mut Test = Update_0((&mut t1 as *mut Test));
    let mut t3: *mut Test = std::ptr::null_mut();
    t3 = t2;
    (*t3).x = 15;
    (*(&raw mut (*t3)).bind_lvalue().as_ptr_()) += 10;
    assert!((((((*t3).x) + ((*t2).x)) + (t1.x)) == (75)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
