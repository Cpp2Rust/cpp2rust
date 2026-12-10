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
    multiplication_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_mul_assign_0(_a, { __rhs })
            })),
        ))
    },
    division_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_div_assign_1(_a, { __rhs })
            })),
        ))
    },
    remainder_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_rem_assign_2(_a, { __rhs })
            })),
        ))
    },
    addition_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_add_assign_3(_a, { __rhs })
            })),
        ))
    },
    subtraction_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_sub_assign_4(_a, { __rhs })
            })),
        ))
    },
    bitwise_and_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_bitand_assign_5(_a, { __rhs })
            })),
        ))
    },
    bitwise_xor_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_bitxor_assign_6(_a, { __rhs })
            })),
        ))
    },
    bitwise_or_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_bitor_assign_7(_a, { __rhs })
            })),
        ))
    },
);
operators!(
    S,
    i32,
    left_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_shl_assign_8(_a, { (*__rhs) })
            })),
        ))
    },
    right_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = { __lhs };
                operator_shr_assign_9(_a, { (*__rhs) })
            })),
        ))
    },
);
pub unsafe fn operator_add_assign_3(a: *mut S, b: *const S) -> *mut S {
    (*a).v = ((*a).v).wrapping_add({ (*b).v });
    return { a };
}
pub unsafe fn operator_sub_assign_4(a: *mut S, b: *const S) -> *mut S {
    (*a).v = ((*a).v).wrapping_sub({ (*b).v });
    return { a };
}
pub unsafe fn operator_mul_assign_0(a: *mut S, b: *const S) -> *mut S {
    (*a).v = ((*a).v).wrapping_mul({ (*b).v });
    return { a };
}
pub unsafe fn operator_div_assign_1(a: *mut S, b: *const S) -> *mut S {
    (*a).v = ((*a).v).wrapping_div({ (*b).v });
    return { a };
}
pub unsafe fn operator_rem_assign_2(a: *mut S, b: *const S) -> *mut S {
    (*a).v = ((*a).v).wrapping_rem({ (*b).v });
    return { a };
}
pub unsafe fn operator_bitand_assign_5(a: *mut S, b: *const S) -> *mut S {
    (*a).v &= { (*b).v };
    return { a };
}
pub unsafe fn operator_bitor_assign_7(a: *mut S, b: *const S) -> *mut S {
    (*a).v |= { (*b).v };
    return { a };
}
pub unsafe fn operator_bitxor_assign_6(a: *mut S, b: *const S) -> *mut S {
    (*a).v ^= { (*b).v };
    return { a };
}
pub unsafe fn operator_shl_assign_8(a: *mut S, mut n: i32) -> *mut S {
    (*a).v <<= { n };
    return { a };
}
pub unsafe fn operator_shr_assign_9(a: *mut S, mut n: i32) -> *mut S {
    (*a).v >>= { n };
    return { a };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 6_u32 };
    let mut b: S = S { v: 4_u32 };
    ({
        let _a: *mut S = &mut a;
        operator_add_assign_3(_a, &b)
    });
    assert!((({ a.v }) == (10_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_sub_assign_4(_a, &b)
    });
    assert!((({ a.v }) == (6_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_mul_assign_0(_a, &b)
    });
    assert!((({ a.v }) == (24_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_div_assign_1(_a, &b)
    });
    assert!((({ a.v }) == (6_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_rem_assign_2(_a, &b)
    });
    assert!((({ a.v }) == (2_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_bitor_assign_7(_a, &b)
    });
    assert!((({ a.v }) == (6_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_bitand_assign_5(_a, &b)
    });
    assert!((({ a.v }) == (4_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_bitxor_assign_6(_a, &b)
    });
    assert!((({ a.v }) == (0_u32)));
    a.v = 3_u32;
    ({
        let _a: *mut S = &mut a;
        operator_shl_assign_8(_a, 2)
    });
    assert!((({ a.v }) == (12_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_shr_assign_9(_a, 1)
    });
    assert!((({ a.v }) == (6_u32)));
    ({
        let _a: *mut S = &mut (*({
            let _a: *mut S = &mut a;
            operator_add_assign_3(_a, &b)
        }));
        let _b: *const S = &b;
        operator_add_assign_3(_a, _b)
    });
    assert!((({ a.v }) == (14_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
