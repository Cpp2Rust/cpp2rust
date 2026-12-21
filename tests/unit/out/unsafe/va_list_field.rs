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
pub unsafe fn sum_0(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    object!(guard, Guard_1::constructor_1(&mut ap));
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                total += (*guard.ap).arg::<i32>();
            }
            i.prefix_inc();
        }
    }
    return total;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct Guard_1 {
    pub ap: *mut *const VaArg,
    pub active: bool,
}
impl Guard_1 {
    pub unsafe fn constructor_1(self: *mut Self, val: *mut *const VaArg) {
        (&raw mut (*self).ap).write(val);
        (&raw mut (*self).active).write(true);
    }
}
impl Destructible for Guard_1 {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Guard_1);
        if (*this).active {}
    }
}
pub unsafe fn sum_ptr_2(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut cursor: Cursor_3 = Cursor_3 {
        ap: (&mut ap as *mut *const VaArg),
    };
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                total += (*cursor.ap).arg::<i32>();
            }
            i.prefix_inc();
        }
    };
    return total;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Cursor_3 {
    pub ap: *mut *const VaArg,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((sum_0(3, Box::new([(1).into(), (2).into(), (3).into(),]))) == (6)));
    assert!(((sum_ptr_2(2, Box::new([(4).into(), (5).into(),]))) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
