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
pub unsafe fn operator_eq_0(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = (x.as_ptr() as *const S);
    let y = (y.as_ptr() as *const S);
    return (((*x).data_) == ((*y).data_));
}
pub unsafe fn operator_lt_1(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = (x.as_ptr() as *const S);
    let y = (y.as_ptr() as *const S);
    return (((*x).data_) < ((*y).data_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct S {
    data_: i32,
}
impl S {
    pub unsafe fn constructor_1(self: *mut Self, mut data: i32) {
        (&raw mut (*self).data_).write(data);
    }
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = (_a0.as_ptr() as *mut S);
        (&raw mut (*self).data_).write((*_a0).data_);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, S::constructor_1(1));
    object!(b, S::constructor_1(2));
    object!(c, S::constructor_1(1));
    assert!(
        ({
            let _x: *const S = &a;
            operator_eq_0(LvalueRef::bind(_x), LvalueRef::bind(&c))
        })
    );
    assert!(
        ({
            let _x: *const S = &a;
            operator_lt_1(LvalueRef::bind(_x), LvalueRef::bind(&b))
        })
    );
    assert!(
        (!({
            let _x: *const S = &b;
            operator_lt_1(LvalueRef::bind(_x), LvalueRef::bind(&a))
        }))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
