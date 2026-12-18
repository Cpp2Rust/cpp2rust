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
operators!(
    S,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const S = __lhs;
            operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            let _a: *const S = __lhs;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const S = __lhs;
            operator_lt_2(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            let _a: *const S = __lhs;
            operator_gt_3(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({
            let _a: *const S = __lhs;
            operator_le_4(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            let _a: *const S = __lhs;
            operator_ge_5(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
        })
    },
);
operators!(
    S,
    i32,
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const S = __lhs;
            operator_lt_6(LvalueRef::bind(_a), (*__rhs))
        })
    },
);
operators!(
    i32,
    S,
    is_less = |__lhs, __rhs| {
        ({
            let _a: i32 = (*__lhs);
            operator_lt_7(_a, LvalueRef::bind(__rhs))
        })
    },
);
pub unsafe fn operator_eq_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_ne_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return (((*a).v) != ((*b).v));
}
pub unsafe fn operator_lt_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_gt_3(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return (((*a).v) > ((*b).v));
}
pub unsafe fn operator_le_4(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return (((*a).v) <= ((*b).v));
}
pub unsafe fn operator_ge_5(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return (((*a).v) >= ((*b).v));
}
pub unsafe fn operator_lt_6(a: LvalueRef<Const<S>>, mut b: i32) -> bool {
    let a = (a.as_ptr() as *const S);
    return (((*a).v) < (b));
}
pub unsafe fn operator_lt_7(mut a: i32, b: LvalueRef<Const<S>>) -> bool {
    let b = (b.as_ptr() as *const S);
    return ((a) < ((*b).v));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct V {
    pub v: i32,
}
operators!(
    V,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: V = (*__lhs);
            operator_eq_8(_a, (*__rhs))
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            let _a: V = (*__lhs);
            operator_ne_9(_a, (*__rhs))
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _a: V = (*__lhs);
            operator_lt_10(_a, (*__rhs))
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            let _a: V = (*__lhs);
            operator_gt_11(_a, (*__rhs))
        })
    },
);
pub unsafe fn operator_eq_8(mut a: V, mut b: V) -> bool {
    return ((a.v) == (b.v));
}
pub unsafe fn operator_ne_9(mut a: V, mut b: V) -> bool {
    return ((a.v) != (b.v));
}
pub unsafe fn operator_lt_10(mut a: V, mut b: V) -> bool {
    return ((a.v) < (b.v));
}
pub unsafe fn operator_gt_11(mut a: V, mut b: V) -> bool {
    return ((a.v) > (b.v));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: V = V { v: 1 };
    let mut y: V = V { v: 2 };
    let mut z: V = V { v: 1 };
    assert!(
        ({
            let _a: V = x;
            operator_eq_8(_a, z)
        })
    );
    assert!(
        ({
            let _a: V = x;
            operator_ne_9(_a, y)
        })
    );
    assert!(
        ({
            let _a: V = x;
            operator_lt_10(_a, y)
        })
    );
    assert!(
        ({
            let _a: V = y;
            operator_gt_11(_a, x)
        })
    );
    assert!(
        (!({
            let _a: V = y;
            operator_lt_10(_a, x)
        }))
    );
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    let mut c: S = S { v: 1 };
    assert!(
        ({
            let _a: *const S = &a;
            operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(&c))
        })
    );
    assert!(
        ({
            let _a: *const S = &a;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
    );
    assert!(
        ({
            let _a: *const S = &a;
            operator_lt_2(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
    );
    assert!(
        ({
            let _a: *const S = &b;
            operator_gt_3(LvalueRef::bind(_a), LvalueRef::bind(&a))
        })
    );
    assert!(
        ({
            let _a: *const S = &a;
            operator_le_4(LvalueRef::bind(_a), LvalueRef::bind(&c))
        })
    );
    assert!(
        ({
            let _a: *const S = &a;
            operator_ge_5(LvalueRef::bind(_a), LvalueRef::bind(&c))
        })
    );
    assert!(
        (!({
            let _a: *const S = &b;
            operator_lt_2(LvalueRef::bind(_a), LvalueRef::bind(&a))
        }))
    );
    assert!(
        ({
            let _a: *const S = &a;
            operator_lt_6(LvalueRef::bind(_a), 5)
        })
    );
    assert!((operator_lt_7(0, LvalueRef::bind(&a),)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
