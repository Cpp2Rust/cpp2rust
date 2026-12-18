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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<S>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        if (((*this).v) < ((*o).v)) {
            return (*(((&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                as *const libcc2rs::StrongOrdering));
        }
        if (((*this).v) > ((*o).v)) {
            return (*(((&raw const libcc2rs::STRONG_ORDERING_GREATER).bind_lvalue_const()).as_ptr()
                as *const libcc2rs::StrongOrdering));
        }
        return (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::StrongOrdering));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) == ((*o).v));
    }
}
operators!(
    S,
    is_equal = |__lhs, __rhs| {
        S::operator_eq(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))
    },
    is_not_equal = |__lhs, __rhs| {
        !(S::operator_eq(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs)))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (S::operator_cmp(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (S::operator_cmp(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (S::operator_cmp(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (S::operator_cmp(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        S::operator_cmp(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))
    },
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
    assert!(
        (libcc2rs::is_lt((S::operator_cmp(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))))
    );
    assert!(
        (libcc2rs::is_gt((S::operator_cmp(LvalueRef::bind(&raw const b), LvalueRef::bind(&a),))))
    );
    assert!(
        (libcc2rs::is_lteq((S::operator_cmp(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))))
    );
    assert!(
        (libcc2rs::is_gteq((S::operator_cmp(LvalueRef::bind(&raw const b), LvalueRef::bind(&a),))))
    );
    assert!((!(S::operator_eq(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (S::operator_cmp(LvalueRef::bind(&raw const a), LvalueRef::bind(&b))),
            );
            let __b = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::StrongOrdering)),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
