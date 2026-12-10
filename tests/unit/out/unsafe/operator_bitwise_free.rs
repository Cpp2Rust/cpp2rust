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
                operator_bitnot_0(_a)
            }),
        );
    },
    bitwise_and = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_bitand_1(_a, __rhs)
            }),
        );
    },
    bitwise_xor = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_bitxor_2(_a, __rhs)
            }),
        );
    },
    bitwise_or = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_bitor_3(_a, __rhs)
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
                operator_shl_4(_a, (*__rhs))
            }),
        );
    },
    right_shift = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_shr_5(_a, (*__rhs))
            }),
        );
    },
);
pub unsafe fn operator_bitnot_0(a: *const S) -> S {
    return S { v: !(*a).v };
}
pub unsafe fn operator_bitand_1(a: *const S, b: *const S) -> S {
    return S {
        v: (((*a).v) & ((*b).v)),
    };
}
pub unsafe fn operator_bitor_3(a: *const S, b: *const S) -> S {
    return S {
        v: (((*a).v) | ((*b).v)),
    };
}
pub unsafe fn operator_bitxor_2(a: *const S, b: *const S) -> S {
    return S {
        v: (((*a).v) ^ ((*b).v)),
    };
}
pub unsafe fn operator_shl_4(a: *const S, mut n: i32) -> S {
    return S {
        v: (((*a).v) << (n)),
    };
}
pub unsafe fn operator_shr_5(a: *const S, mut n: i32) -> S {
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
    {
        temporary!(__tmp_0: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_0 = ({
                        let _a: *const S = &a;
                        operator_bitnot_0(_a)
                    })
                );
                &mut __tmp_0
            })
            .v) == (!12_u32))
        )
    };
    {
        temporary!(__tmp_1: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_1 = ({
                        let _a: *const S = &a;
                        operator_bitand_1(_a, &b)
                    })
                );
                &mut __tmp_1
            })
            .v) == (8_u32))
        )
    };
    {
        temporary!(__tmp_2: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_2 = ({
                        let _a: *const S = &a;
                        operator_bitor_3(_a, &b)
                    })
                );
                &mut __tmp_2
            })
            .v) == (14_u32))
        )
    };
    {
        temporary!(__tmp_3: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_3 = ({
                        let _a: *const S = &a;
                        operator_bitxor_2(_a, &b)
                    })
                );
                &mut __tmp_3
            })
            .v) == (6_u32))
        )
    };
    {
        temporary!(__tmp_4: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_4 = ({
                        let _a: *const S = &a;
                        operator_shl_4(_a, 2)
                    })
                );
                &mut __tmp_4
            })
            .v) == (48_u32))
        )
    };
    {
        temporary!(__tmp_5: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_5 = ({
                        let _a: *const S = &a;
                        operator_shr_5(_a, 2)
                    })
                );
                &mut __tmp_5
            })
            .v) == (3_u32))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
