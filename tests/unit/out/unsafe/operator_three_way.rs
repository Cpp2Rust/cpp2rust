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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<S>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        if (((*this).v) < ((*o).v)) {
            return (libcc2rs::STRONG_ORDERING_LESS);
        }
        if (((*this).v) > ((*o).v)) {
            return (libcc2rs::STRONG_ORDERING_GREATER);
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) == ((*o).v));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    assert!(
        (libcc2rs::is_lt(
            ((&raw const a)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&b),))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ((&raw const b)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&a),))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ((&raw const a)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&b),))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ((&raw const b)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&a),))
        ))
    );
    assert!(
        (!((&raw const a)
            .bind_lvalue_const()
            .operator_eq(LvalueRef::bind(&b),)))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ((&raw const a)
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(&b))),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
