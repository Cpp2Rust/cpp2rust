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
    pub unsafe fn operator_bitnot(this: *const Self) -> S {
        return S { v: !(*this).v };
    }
    pub unsafe fn operator_bitand(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) & ((*o).v)),
        };
    }
    pub unsafe fn operator_bitor(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) | ((*o).v)),
        };
    }
    pub unsafe fn operator_bitxor(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) ^ ((*o).v)),
        };
    }
    pub unsafe fn operator_shl(this: *const Self, mut n: i32) -> S {
        return S {
            v: (((*this).v) << (n)),
        };
    }
    pub unsafe fn operator_shr(this: *const Self, mut n: i32) -> S {
        return S {
            v: (((*this).v) >> (n)),
        };
    }
}
operators!(
    S,
    bitwise_not = |__return, __lhs| -> S {
        __return.write(S::operator_bitnot(&raw const (*__lhs)));
    },
    bitwise_and = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_bitand(&raw const (*__lhs), __rhs));
    },
    bitwise_xor = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_bitxor(&raw const (*__lhs), __rhs));
    },
    bitwise_or = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_bitor(&raw const (*__lhs), __rhs));
    },
);
operators!(
    S,
    i32,
    left_shift = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_shl(&raw const (*__lhs), (*__rhs)));
    },
    right_shift = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_shr(&raw const (*__lhs), (*__rhs)));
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
    {
        temporary!(__tmp_0: S );
        assert!(
            (((*{
                temporary!(__tmp_0 = (S::operator_bitnot(&raw const a,)));
                &mut __tmp_0
            })
            .v) == (!12_u32))
        )
    };
    {
        temporary!(__tmp_1: S );
        assert!(
            (((*{
                temporary!(__tmp_1 = (S::operator_bitand(&raw const a, &b,)));
                &mut __tmp_1
            })
            .v) == (8_u32))
        )
    };
    {
        temporary!(__tmp_2: S );
        assert!(
            (((*{
                temporary!(__tmp_2 = (S::operator_bitor(&raw const a, &b,)));
                &mut __tmp_2
            })
            .v) == (14_u32))
        )
    };
    {
        temporary!(__tmp_3: S );
        assert!(
            (((*{
                temporary!(__tmp_3 = (S::operator_bitxor(&raw const a, &b,)));
                &mut __tmp_3
            })
            .v) == (6_u32))
        )
    };
    {
        temporary!(__tmp_4: S );
        assert!(
            (((*{
                temporary!(__tmp_4 = (S::operator_shl(&raw const a, 2,)));
                &mut __tmp_4
            })
            .v) == (48_u32))
        )
    };
    {
        temporary!(__tmp_5: S );
        assert!(
            (((*{
                temporary!(__tmp_5 = (S::operator_shr(&raw const a, 2,)));
                &mut __tmp_5
            })
            .v) == (3_u32))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
