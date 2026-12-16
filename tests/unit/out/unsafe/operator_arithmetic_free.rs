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
    unary_plus = |__return, __lhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_pos_0(LvalueRef::bind(_a))
            }),
        );
    },
    unary_minus = |__return, __lhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_neg_1(LvalueRef::bind(_a))
            }),
        );
    },
    prefix_increment = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_inc_2(LvalueRef::bind(_a))
            })
            .as_ptr() as *mut S)),
        ))
    },
    postfix_increment = |__return, __lhs| -> S {
        __return.write(
            ({
                let _a: *mut S = __lhs;
                operator_post_inc_3(LvalueRef::bind(_a), 0)
            }),
        );
    },
    prefix_decrement = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_dec_4(LvalueRef::bind(_a))
            })
            .as_ptr() as *mut S)),
        ))
    },
    postfix_decrement = |__return, __lhs| -> S {
        __return.write(
            ({
                let _a: *mut S = __lhs;
                operator_post_dec_5(LvalueRef::bind(_a), 0)
            }),
        );
    },
    multiplication = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_mul_6(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            }),
        );
    },
    division = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_div_7(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            }),
        );
    },
    remainder = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_rem_8(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            }),
        );
    },
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_add_9(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            }),
        );
    },
    subtraction = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_sub_10(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            }),
        );
    },
);
operators!(
    S,
    i32,
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_add_11(LvalueRef::bind(_a), (*__rhs))
            }),
        );
    },
);
operators!(
    i32,
    S,
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: i32 = (*__lhs);
                operator_add_12(_a, LvalueRef::bind(__rhs))
            }),
        );
    },
);
pub unsafe fn operator_add_9(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) + ((*b).v)),
    };
}
pub unsafe fn operator_sub_10(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) - ((*b).v)),
    };
}
pub unsafe fn operator_mul_6(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) * ((*b).v)),
    };
}
pub unsafe fn operator_div_7(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) / ((*b).v)),
    };
}
pub unsafe fn operator_rem_8(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) % ((*b).v)),
    };
}
pub unsafe fn operator_pos_0(a: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    return S { v: (*a).v };
}
pub unsafe fn operator_neg_1(a: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    return S { v: -(*a).v };
}
pub unsafe fn operator_inc_2(a: LvalueRef<S>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    (*a).v.prefix_inc();
    return LvalueRef::bind(a);
}
pub unsafe fn operator_post_inc_3(a: LvalueRef<S>, mut _a1: i32) -> S {
    let a = (a.as_ptr() as *mut S);
    let mut old: S = (*a);
    (*a).v.prefix_inc();
    return old;
}
pub unsafe fn operator_dec_4(a: LvalueRef<S>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    (*a).v.prefix_dec();
    return LvalueRef::bind(a);
}
pub unsafe fn operator_post_dec_5(a: LvalueRef<S>, mut _a1: i32) -> S {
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
            operator_add_9(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (9))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_sub_10(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (5))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_mul_6(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (14))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_div_7(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (3))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_rem_8(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (1))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_pos_0(LvalueRef::bind(_a))
        })
        .v) == (7))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_neg_1(LvalueRef::bind(_a))
        })
        .v) == (-7_i32))
    );
    assert!(
        (((*(({
            let _a: *mut S = &mut a;
            operator_inc_2(LvalueRef::bind(_a))
        })
        .as_ptr() as *mut S))
            .v)
            == (8))
    );
    assert!(
        ((({
            let _a: *mut S = &mut a;
            operator_post_inc_3(LvalueRef::bind(_a), 0)
        })
        .v) == (8))
    );
    assert!(((a.v) == (9)));
    assert!(
        (((*(({
            let _a: *mut S = &mut a;
            operator_dec_4(LvalueRef::bind(_a))
        })
        .as_ptr() as *mut S))
            .v)
            == (8))
    );
    assert!(
        ((({
            let _a: *mut S = &mut a;
            operator_post_dec_5(LvalueRef::bind(_a), 0)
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
