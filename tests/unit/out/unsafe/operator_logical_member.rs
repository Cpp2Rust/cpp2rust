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
    pub unsafe fn operator_not(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const S);
        return (((*this).v) == (0));
    }
    pub unsafe fn operator_and(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) != (0)) && (((*o).v) != (0));
    }
    pub unsafe fn operator_or(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) != (0)) || (((*o).v) != (0));
    }
}
operators!(
    S,
    logical_not = |__lhs| -> bool { S::operator_not(LvalueRef::bind(&raw const (*__lhs)),) },
    logical_and = |__lhs, __rhs| -> bool {
        S::operator_and(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))
    },
    logical_or = |__lhs, __rhs| -> bool {
        S::operator_or(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: S = S { v: 1 };
    let mut f: S = S { v: 0 };
    assert!(S::operator_not(LvalueRef::bind(&raw const f),));
    assert!(!(S::operator_not(LvalueRef::bind(&raw const t),)));
    assert!(
        ({
            let _o: *const S = &t;
            S::operator_and(LvalueRef::bind(&raw const t), LvalueRef::bind(_o))
        })
    );
    assert!(!(S::operator_and(LvalueRef::bind(&raw const t), LvalueRef::bind(&f),)));
    assert!(S::operator_or(
        LvalueRef::bind(&raw const t),
        LvalueRef::bind(&f),
    ));
    assert!(
        !({
            let _o: *const S = &f;
            S::operator_or(LvalueRef::bind(&raw const f), LvalueRef::bind(_o))
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
