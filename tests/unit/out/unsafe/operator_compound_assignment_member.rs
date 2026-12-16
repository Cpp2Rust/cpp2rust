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
impl S {
    pub unsafe fn operator_assign_1(this: *mut Self, mut n: u32) -> *mut S {
        (*this).v = n;
        return &raw mut (*this);
    }
    pub unsafe fn operator_add_assign(this: *mut Self, o: *const S) -> *mut S {
        (*this).v = ((*this).v).wrapping_add((*o).v);
        return &raw mut (*this);
    }
    pub unsafe fn operator_sub_assign(this: *mut Self, o: *const S) -> *mut S {
        (*this).v = ((*this).v).wrapping_sub((*o).v);
        return &raw mut (*this);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, o: *const S) -> *mut S {
        (*this).v = ((*this).v).wrapping_mul((*o).v);
        return &raw mut (*this);
    }
    pub unsafe fn operator_div_assign(this: *mut Self, o: *const S) -> *mut S {
        (*this).v = ((*this).v).wrapping_div((*o).v);
        return &raw mut (*this);
    }
    pub unsafe fn operator_rem_assign(this: *mut Self, o: *const S) -> *mut S {
        (*this).v = ((*this).v).wrapping_rem((*o).v);
        return &raw mut (*this);
    }
    pub unsafe fn operator_bitand_assign(this: *mut Self, o: *const S) -> *mut S {
        (*this).v &= (*o).v;
        return &raw mut (*this);
    }
    pub unsafe fn operator_bitor_assign(this: *mut Self, o: *const S) -> *mut S {
        (*this).v |= (*o).v;
        return &raw mut (*this);
    }
    pub unsafe fn operator_bitxor_assign(this: *mut Self, o: *const S) -> *mut S {
        (*this).v ^= (*o).v;
        return &raw mut (*this);
    }
    pub unsafe fn operator_shl_assign(this: *mut Self, mut n: i32) -> *mut S {
        (*this).v <<= n;
        return &raw mut (*this);
    }
    pub unsafe fn operator_shr_assign(this: *mut Self, mut n: i32) -> *mut S {
        (*this).v >>= n;
        return &raw mut (*this);
    }
}
operators!(
    S,
    multiplication_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_mul_assign(&raw mut (*__lhs), __rhs))))
    },
    division_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_div_assign(&raw mut (*__lhs), __rhs))))
    },
    remainder_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_rem_assign(&raw mut (*__lhs), __rhs))))
    },
    addition_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_add_assign(&raw mut (*__lhs), __rhs))))
    },
    subtraction_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_sub_assign(&raw mut (*__lhs), __rhs))))
    },
    bitwise_and_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_bitand_assign(&raw mut (*__lhs), __rhs))))
    },
    bitwise_xor_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_bitxor_assign(&raw mut (*__lhs), __rhs))))
    },
    bitwise_or_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_bitor_assign(&raw mut (*__lhs), __rhs))))
    },
);
operators!(
    S,
    i32,
    left_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_shl_assign(&raw mut (*__lhs), (*__rhs)))))
    },
    right_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(&raw mut (*S::operator_shr_assign(&raw mut (*__lhs), (*__rhs)))))
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 6_u32 };
    let mut b: S = S { v: 4_u32 };
    S::operator_add_assign(&raw mut a, &raw const b);
    assert!(((a.v) == (10_u32)));
    S::operator_sub_assign(&raw mut a, &raw const b);
    assert!(((a.v) == (6_u32)));
    S::operator_mul_assign(&raw mut a, &raw const b);
    assert!(((a.v) == (24_u32)));
    S::operator_div_assign(&raw mut a, &raw const b);
    assert!(((a.v) == (6_u32)));
    S::operator_rem_assign(&raw mut a, &raw const b);
    assert!(((a.v) == (2_u32)));
    S::operator_bitor_assign(&raw mut a, &raw const b);
    assert!(((a.v) == (6_u32)));
    S::operator_bitand_assign(&raw mut a, &raw const b);
    assert!(((a.v) == (4_u32)));
    S::operator_bitxor_assign(&raw mut a, &raw const b);
    assert!(((a.v) == (0_u32)));
    S::operator_assign_1(&raw mut a, 3_u32);
    assert!(((a.v) == (3_u32)));
    S::operator_shl_assign(&raw mut a, 2);
    assert!(((a.v) == (12_u32)));
    S::operator_shr_assign(&raw mut a, 1);
    assert!(((a.v) == (6_u32)));
    ({
        let _o: *const S = &raw const b;
        S::operator_add_assign(
            &raw mut (*S::operator_add_assign(&raw mut a, &raw const b)),
            _o,
        )
    });
    assert!(((a.v) == (14_u32)));
    let mut c: S = S { v: 0_u32 };
    c = (*S::operator_assign_1(&raw mut a, 1_u32));
    assert!(((a.v) == (1_u32)));
    assert!(((c.v) == (1_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
