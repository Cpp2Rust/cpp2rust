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
pub struct S {
    pub a: i32,
    pub b: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s1: S = S { a: 1, b: 2 };
    let mut s2: S = S { a: 1, b: 2 };
    let mut s3: S = S { a: 1, b: 3 };
    assert!(
        ({
            let _x: *const S = &s1;
            operator_eq_0(LvalueRef::bind(_x), LvalueRef::bind(&s2))
        })
    );
    assert!(
        ({
            let _x: *const S = &s1;
            operator_ne_1(LvalueRef::bind(_x), LvalueRef::bind(&s3))
        })
    );
    assert!(
        (!({
            let _x: *const S = &s1;
            operator_eq_0(LvalueRef::bind(_x), LvalueRef::bind(&s3))
        }))
    );
    assert!(
        ({
            let _x: *const S = &s1;
            operator_lt_2(LvalueRef::bind(_x), LvalueRef::bind(&s3))
        })
    );
    assert!(
        (!({
            let _x: *const S = &s3;
            operator_lt_2(LvalueRef::bind(_x), LvalueRef::bind(&s1))
        }))
    );
    assert!(((compare_3(LvalueRef::bind(&s1), LvalueRef::bind(&s3),)) == (-1_i32)));
    assert!(((compare_3(LvalueRef::bind(&s3), LvalueRef::bind(&s1),)) == (1)));
    assert!(((compare_3(LvalueRef::bind(&s1), LvalueRef::bind(&s2),)) == (0)));
    return 0;
}
pub unsafe fn operator_eq_0(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = (x.as_ptr() as *const S);
    let y = (y.as_ptr() as *const S);
    return (((*x).a) == ((*y).a)) && (((*x).b) == ((*y).b));
}
pub unsafe fn operator_ne_1(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = (x.as_ptr() as *const S);
    let y = (y.as_ptr() as *const S);
    return !({
        let _x: *const S = x;
        operator_eq_0(LvalueRef::bind(_x), LvalueRef::bind(y))
    });
}
pub unsafe fn operator_lt_2(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = (x.as_ptr() as *const S);
    let y = (y.as_ptr() as *const S);
    return (((*x).a) < ((*y).a)) || ((((*x).a) == ((*y).a)) && (((*x).b) < ((*y).b)));
}
pub unsafe fn compare_3(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> i32 {
    let x = (x.as_ptr() as *const S);
    let y = (y.as_ptr() as *const S);
    if ({
        let _x: *const S = x;
        operator_lt_2(LvalueRef::bind(_x), LvalueRef::bind(y))
    }) {
        return -1_i32;
    }
    if ({
        let _x: *const S = y;
        operator_lt_2(LvalueRef::bind(_x), LvalueRef::bind(x))
    }) {
        return 1;
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
