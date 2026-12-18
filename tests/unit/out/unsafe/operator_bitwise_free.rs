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
    pub v: u32,
}
operators!(
    S,
    bitwise_not = |__return, __lhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_bitnot_0(LvalueRef::bind(_a))
            }),
        );
    },
    bitwise_and = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_bitand_1(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            }),
        );
    },
    bitwise_xor = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_bitxor_2(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            }),
        );
    },
    bitwise_or = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_bitor_3(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            }),
        );
    },
);
operators!(
    S,
    i32,
    left_shift = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_shl_4(LvalueRef::bind(_a), (*__rhs))
            }),
        );
    },
    right_shift = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_shr_5(LvalueRef::bind(_a), (*__rhs))
            }),
        );
    },
);
pub unsafe fn operator_bitnot_0(a: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    return S { v: !(*a).v };
}
pub unsafe fn operator_bitand_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) & ((*b).v)),
    };
}
pub unsafe fn operator_bitor_3(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) | ((*b).v)),
    };
}
pub unsafe fn operator_bitxor_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return S {
        v: (((*a).v) ^ ((*b).v)),
    };
}
pub unsafe fn operator_shl_4(a: LvalueRef<Const<S>>, mut n: i32) -> S {
    let a = (a.as_ptr() as *const S);
    return S {
        v: (((*a).v) << (n)),
    };
}
pub unsafe fn operator_shr_5(a: LvalueRef<Const<S>>, mut n: i32) -> S {
    let a = (a.as_ptr() as *const S);
    return S {
        v: (((*a).v) >> (n)),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 12_u32 };
    let mut b: S = S { v: 10_u32 };
    assert!(
        ((({
            let _a: *const S = &a;
            operator_bitnot_0(LvalueRef::bind(_a))
        })
        .v) == (!12_u32))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_bitand_1(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (8_u32))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_bitor_3(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (14_u32))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_bitxor_2(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .v) == (6_u32))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_shl_4(LvalueRef::bind(_a), 2)
        })
        .v) == (48_u32))
    );
    assert!(
        ((({
            let _a: *const S = &a;
            operator_shr_5(LvalueRef::bind(_a), 2)
        })
        .v) == (3_u32))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
