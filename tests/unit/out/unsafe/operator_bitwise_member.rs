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
    pub unsafe fn operator_bitnot(this: LvalueRef<Const<Self>>) -> S {
        let this = (this.as_ptr() as *const S);
        return S { v: !(*this).v };
    }
    pub unsafe fn operator_bitand(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) & ((*o).v)),
        };
    }
    pub unsafe fn operator_bitor(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) | ((*o).v)),
        };
    }
    pub unsafe fn operator_bitxor(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) ^ ((*o).v)),
        };
    }
    pub unsafe fn operator_shl(this: LvalueRef<Const<Self>>, mut n: i32) -> S {
        let this = (this.as_ptr() as *const S);
        return S {
            v: (((*this).v) << (n)),
        };
    }
    pub unsafe fn operator_shr(this: LvalueRef<Const<Self>>, mut n: i32) -> S {
        let this = (this.as_ptr() as *const S);
        return S {
            v: (((*this).v) >> (n)),
        };
    }
}
operators!(
    S,
    bitwise_not = |__return, __lhs| -> S {
        __return.write(S::operator_bitnot(LvalueRef::bind(&raw const (*__lhs))));
    },
    bitwise_and = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_bitand(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
    bitwise_xor = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_bitxor(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
    bitwise_or = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_bitor(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
);
operators!(
    S,
    i32,
    left_shift = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_shl(
            LvalueRef::bind(&raw const (*__lhs)),
            (*__rhs),
        ));
    },
    right_shift = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_shr(
            LvalueRef::bind(&raw const (*__lhs)),
            (*__rhs),
        ));
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 12_u32 };
    let mut b: S = S { v: 10_u32 };
    assert!((((S::operator_bitnot(LvalueRef::bind(&raw const a),)).v) == (!12_u32)));
    assert!(
        (((S::operator_bitand(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),)).v) == (8_u32))
    );
    assert!(
        (((S::operator_bitor(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),)).v) == (14_u32))
    );
    assert!(
        (((S::operator_bitxor(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),)).v) == (6_u32))
    );
    assert!((((S::operator_shl(LvalueRef::bind(&raw const a), 2,)).v) == (48_u32)));
    assert!((((S::operator_shr(LvalueRef::bind(&raw const a), 2,)).v) == (3_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
