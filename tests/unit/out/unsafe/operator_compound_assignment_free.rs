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
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_mul_assign_0(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
    division_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_div_assign_1(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
    remainder_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_rem_assign_2(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
    addition_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_add_assign_3(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
    subtraction_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_sub_assign_4(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
    bitwise_and_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_bitand_assign_5(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
    bitwise_xor_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_bitxor_assign_6(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
    bitwise_or_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_bitor_assign_7(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
);
operators!(
    S,
    i32,
    left_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_shl_assign_8(LvalueRef::bind(_a), (*__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
    right_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*(({
                let _a: *mut S = __lhs;
                operator_shr_assign_9(LvalueRef::bind(_a), (*__rhs))
            })
            .as_ptr() as *mut S)),
        ))
    },
);
pub unsafe fn operator_add_assign_3(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    let b = (b.as_ptr() as *const S);
    (*a).v = ((*a).v).wrapping_add((*b).v);
    return LvalueRef::bind(a);
}
pub unsafe fn operator_sub_assign_4(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    let b = (b.as_ptr() as *const S);
    (*a).v = ((*a).v).wrapping_sub((*b).v);
    return LvalueRef::bind(a);
}
pub unsafe fn operator_mul_assign_0(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    let b = (b.as_ptr() as *const S);
    (*a).v = ((*a).v).wrapping_mul((*b).v);
    return LvalueRef::bind(a);
}
pub unsafe fn operator_div_assign_1(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    let b = (b.as_ptr() as *const S);
    (*a).v = ((*a).v).wrapping_div((*b).v);
    return LvalueRef::bind(a);
}
pub unsafe fn operator_rem_assign_2(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    let b = (b.as_ptr() as *const S);
    (*a).v = ((*a).v).wrapping_rem((*b).v);
    return LvalueRef::bind(a);
}
pub unsafe fn operator_bitand_assign_5(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    let b = (b.as_ptr() as *const S);
    (*a).v &= (*b).v;
    return LvalueRef::bind(a);
}
pub unsafe fn operator_bitor_assign_7(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    let b = (b.as_ptr() as *const S);
    (*a).v |= (*b).v;
    return LvalueRef::bind(a);
}
pub unsafe fn operator_bitxor_assign_6(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    let b = (b.as_ptr() as *const S);
    (*a).v ^= (*b).v;
    return LvalueRef::bind(a);
}
pub unsafe fn operator_shl_assign_8(a: LvalueRef<S>, mut n: i32) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    (*a).v <<= n;
    return LvalueRef::bind(a);
}
pub unsafe fn operator_shr_assign_9(a: LvalueRef<S>, mut n: i32) -> LvalueRef<S> {
    let a = (a.as_ptr() as *mut S);
    (*a).v >>= n;
    return LvalueRef::bind(a);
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
        operator_add_assign_3(LvalueRef::bind(_a), LvalueRef::bind(&b))
    });
    assert!(((a.v) == (10_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_sub_assign_4(LvalueRef::bind(_a), LvalueRef::bind(&b))
    });
    assert!(((a.v) == (6_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_mul_assign_0(LvalueRef::bind(_a), LvalueRef::bind(&b))
    });
    assert!(((a.v) == (24_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_div_assign_1(LvalueRef::bind(_a), LvalueRef::bind(&b))
    });
    assert!(((a.v) == (6_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_rem_assign_2(LvalueRef::bind(_a), LvalueRef::bind(&b))
    });
    assert!(((a.v) == (2_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_bitor_assign_7(LvalueRef::bind(_a), LvalueRef::bind(&b))
    });
    assert!(((a.v) == (6_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_bitand_assign_5(LvalueRef::bind(_a), LvalueRef::bind(&b))
    });
    assert!(((a.v) == (4_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_bitxor_assign_6(LvalueRef::bind(_a), LvalueRef::bind(&b))
    });
    assert!(((a.v) == (0_u32)));
    a.v = 3_u32;
    ({
        let _a: *mut S = &mut a;
        operator_shl_assign_8(LvalueRef::bind(_a), 2)
    });
    assert!(((a.v) == (12_u32)));
    ({
        let _a: *mut S = &mut a;
        operator_shr_assign_9(LvalueRef::bind(_a), 1)
    });
    assert!(((a.v) == (6_u32)));
    ({
        let _a: *mut S = &mut (*(({
            let _a: *mut S = &mut a;
            operator_add_assign_3(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
        .as_ptr() as *mut S));
        let _b: *const S = &b;
        operator_add_assign_3(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
    assert!(((a.v) == (14_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
