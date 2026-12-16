#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_eq_0(x: *const S, y: *const S) -> bool {
    return (((*x).data_) == ((*y).data_));
}
pub unsafe fn operator_lt_1(x: *const S, y: *const S) -> bool {
    return (((*x).data_) < ((*y).data_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise)]
#[memberwise(move_constructor)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct S {
    data_: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut data: i32) {
        (&raw mut (*this).data_).write(data);
    }
}
operators!(
    S,
    is_equal = |__lhs, __rhs| {
        ({
            let _x: *const S = __lhs;
            operator_eq_0(_x, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _x: *const S = __lhs;
            operator_lt_1(_x, __rhs)
        })
    },
);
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
            let _x: *const S = &raw const a;
            operator_eq_0(_x, &raw const c)
        })
    );
    assert!(
        ({
            let _x: *const S = &raw const a;
            operator_lt_1(_x, &raw const b)
        })
    );
    assert!(
        !({
            let _x: *const S = &raw const b;
            operator_lt_1(_x, &raw const a)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
