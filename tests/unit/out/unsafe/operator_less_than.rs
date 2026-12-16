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
pub struct Pair {
    pub x: i32,
    pub y: i32,
}
impl Pair {
    pub unsafe fn operator_lt(this: LvalueRef<Pair>, other: LvalueRef<Const<Pair>>) -> bool {
        let this = (this.as_ptr() as *mut Pair);
        let other = (other.as_ptr() as *const Pair);
        return (((*this).x) < ((*other).x))
            || ((((*this).x) == ((*other).x)) && (((*this).y) < ((*other).y)));
    }
}
operators!(
    Pair,
    is_less = |__lhs: LvalueRef<Pair>, __rhs: LvalueRef<Const<Pair>>| {
        Pair::operator_lt(LvalueRef::bind(&raw mut (*__lhs)), LvalueRef::bind(__rhs))
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut pair1: Pair = Pair { x: 1, y: 2 };
    let mut pair2: Pair = Pair { x: 1, y: 3 };
    assert!(Pair::operator_lt(
        LvalueRef::bind(&raw mut pair1),
        LvalueRef::bind(&pair2,)
    ));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
