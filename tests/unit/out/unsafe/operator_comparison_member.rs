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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_eq(this: *const Self, o: LvalueRef<Const<S>>) -> bool {
        let o = (o.as_ptr() as *const S);
        return (((*this).v) == ((*o).v));
    }
    pub unsafe fn operator_ne(this: *const Self, o: LvalueRef<Const<S>>) -> bool {
        let o = (o.as_ptr() as *const S);
        return (((*this).v) != ((*o).v));
    }
    pub unsafe fn operator_lt_3(this: *const Self, o: LvalueRef<Const<S>>) -> bool {
        let o = (o.as_ptr() as *const S);
        return (((*this).v) < ((*o).v));
    }
    pub unsafe fn operator_gt(this: *const Self, o: LvalueRef<Const<S>>) -> bool {
        let o = (o.as_ptr() as *const S);
        return (((*this).v) > ((*o).v));
    }
    pub unsafe fn operator_le(this: *const Self, o: LvalueRef<Const<S>>) -> bool {
        let o = (o.as_ptr() as *const S);
        return (((*this).v) <= ((*o).v));
    }
    pub unsafe fn operator_ge(this: *const Self, o: LvalueRef<Const<S>>) -> bool {
        let o = (o.as_ptr() as *const S);
        return (((*this).v) >= ((*o).v));
    }
    pub unsafe fn operator_lt_7(this: *const Self, mut o: i32) -> bool {
        return (((*this).v) < (o));
    }
}
operators!(
    S,
    is_equal = |__lhs, __rhs| { S::operator_eq(&raw const (*__lhs), LvalueRef::bind(__rhs),) },
    is_not_equal = |__lhs, __rhs| { S::operator_ne(&raw const (*__lhs), LvalueRef::bind(__rhs),) },
    is_less = |__lhs, __rhs| { S::operator_lt_3(&raw const (*__lhs), LvalueRef::bind(__rhs),) },
    is_greater = |__lhs, __rhs| { S::operator_gt(&raw const (*__lhs), LvalueRef::bind(__rhs),) },
    is_less_equal = |__lhs, __rhs| { S::operator_le(&raw const (*__lhs), LvalueRef::bind(__rhs),) },
    is_greater_equal =
        |__lhs, __rhs| { S::operator_ge(&raw const (*__lhs), LvalueRef::bind(__rhs),) },
);
operators!(
    S,
    i32,
    is_less = |__lhs, __rhs| { S::operator_lt_7(&raw const (*__lhs), (*__rhs),) },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    let mut c: S = S { v: 1 };
    assert!(S::operator_eq(&raw const a, LvalueRef::bind(&c),));
    assert!(S::operator_ne(&raw const a, LvalueRef::bind(&b),));
    assert!(S::operator_lt_3(&raw const a, LvalueRef::bind(&b),));
    assert!(S::operator_gt(&raw const b, LvalueRef::bind(&a),));
    assert!(S::operator_le(&raw const a, LvalueRef::bind(&c),));
    assert!(S::operator_ge(&raw const a, LvalueRef::bind(&c),));
    assert!(!(S::operator_lt_3(&raw const b, LvalueRef::bind(&a),)));
    assert!(S::operator_lt_7(&raw const a, 5,));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
