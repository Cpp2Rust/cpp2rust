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
    pub v: i32,
}
pub unsafe fn operator_add_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) + ((*b).v)),
    };
}
pub unsafe fn operator_sub_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) - ((*b).v)),
    };
}
pub unsafe fn operator_mul_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) * ((*b).v)),
    };
}
pub unsafe fn operator_div_3(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) / ((*b).v)),
    };
}
pub unsafe fn operator_rem_4(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) % ((*b).v)),
    };
}
pub unsafe fn operator_pos_5(a: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    return S { v: (*a).v };
}
pub unsafe fn operator_neg_6(a: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    return S { v: -(*a).v };
}
pub unsafe fn operator_inc_7(a: LvalueRef<S>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    (*a).v.prefix_inc();
    return LvalueRef::bind(a);
}
pub unsafe fn operator_post_inc_8(a: LvalueRef<S>, mut _a1: i32) -> S {
    let a = (a.as_ptr() as *mut S);
    let mut old: S = (*a);
    (*a).v.prefix_inc();
    return old;
}
pub unsafe fn operator_dec_9(a: LvalueRef<S>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    (*a).v.prefix_dec();
    return LvalueRef::bind(a);
}
pub unsafe fn operator_post_dec_10(a: LvalueRef<S>, mut _a1: i32) -> S {
    let a = (a.as_ptr() as *mut S);
    let mut old: S = (*a);
    (*a).v.prefix_dec();
    return old;
}
pub unsafe fn operator_add_11(a: LvalueRef<Const<S>>, mut b: i32) -> S {
    let a = (a.as_ptr() as *const S);
    return S {
        v: (((*a).v) + (b)),
    };
}
pub unsafe fn operator_add_12(mut a: i32, b: LvalueRef<Const<S>>) -> S {
    let b = (b.as_ptr() as *const S);
    return S {
        v: ((a) + ((*b).v)),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 7 };
    let mut b: S = S { v: 2 };
    assert!(
        ((({
            let _a: *const S = &a;
            operator_add_0(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (9))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_sub_1(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (5))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_mul_2(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (14))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_div_3(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (3))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_rem_4(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (1))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_pos_5(LvalueRef::bind(_a))
        })
        .v) == (7))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_neg_6(LvalueRef::bind(_a))
        })
        .v) == (-7_i32))
    );
    assert!(
        (((*(({
            let _a: *mut S = &mut a;
            operator_inc_7(LvalueRef::bind(_a))
        })
        .as_ptr() as *mut S))
            .v)
            == (8))
    );
    assert!(
        ((({
            let _a: *mut S = &mut a;
            operator_post_inc_8(LvalueRef::bind(_a), 0)
        })
        .v) == (8))
    );
    assert!(((a.v) == (9)));
    assert!(
        (((*(({
            let _a: *mut S = &mut a;
            operator_dec_9(LvalueRef::bind(_a))
        })
        .as_ptr() as *mut S))
            .v)
            == (8))
    );
    assert!(
        ((({
            let _a: *mut S = &mut a;
            operator_post_dec_10(LvalueRef::bind(_a), 0)
        })
        .v) == (8))
    );
    assert!(((a.v) == (7)));
    assert!(
        ((({
            let _a: *const S = &a;
            operator_add_11(LvalueRef::bind(_a), 1)
        })
        .v) == (8))
    );
    assert!((((operator_add_12(1, LvalueRef::bind(&a),)).v) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
