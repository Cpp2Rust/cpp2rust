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
                operator_pos_0(_a)
            }),
        );
    },
    unary_minus = |__return, __lhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_neg_1(_a)
            }),
        );
    },
    prefix_increment = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = __lhs;
                operator_inc_2(_a)
            })),
        ))
    },
    postfix_increment = |__return, __lhs| -> S {
        __return.write(
            ({
                let _a: *mut S = __lhs;
                operator_post_inc_3(_a, 0)
            }),
        );
    },
    prefix_decrement = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*({
                let _a: *mut S = __lhs;
                operator_dec_4(_a)
            })),
        ))
    },
    postfix_decrement = |__return, __lhs| -> S {
        __return.write(
            ({
                let _a: *mut S = __lhs;
                operator_post_dec_5(_a, 0)
            }),
        );
    },
    multiplication = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_mul_6(_a, __rhs)
            }),
        );
    },
    division = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_div_7(_a, __rhs)
            }),
        );
    },
    remainder = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_rem_8(_a, __rhs)
            }),
        );
    },
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_add_9(_a, __rhs)
            }),
        );
    },
    subtraction = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                let _a: *const S = __lhs;
                operator_sub_10(_a, __rhs)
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
                operator_add_11(_a, (*__rhs))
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
                operator_add_12(_a, __rhs)
            }),
        );
    },
);
pub unsafe fn operator_add_9(a: *const S, b: *const S) -> S {
    return S {
        v: (((*a).v) + ((*b).v)),
    };
}
pub unsafe fn operator_sub_10(a: *const S, b: *const S) -> S {
    return S {
        v: (((*a).v) - ((*b).v)),
    };
}
pub unsafe fn operator_mul_6(a: *const S, b: *const S) -> S {
    return S {
        v: (((*a).v) * ((*b).v)),
    };
}
pub unsafe fn operator_div_7(a: *const S, b: *const S) -> S {
    return S {
        v: (((*a).v) / ((*b).v)),
    };
}
pub unsafe fn operator_rem_8(a: *const S, b: *const S) -> S {
    return S {
        v: (((*a).v) % ((*b).v)),
    };
}
pub unsafe fn operator_pos_0(a: *const S) -> S {
    return S { v: (*a).v };
}
pub unsafe fn operator_neg_1(a: *const S) -> S {
    return S { v: -(*a).v };
}
pub unsafe fn operator_inc_2(a: *mut S) -> *mut S {
    (*a).v.prefix_inc();
    return a;
}
pub unsafe fn operator_post_inc_3(a: *mut S, mut _a1: i32) -> S {
    let mut old: S = (*a);
    (*a).v.prefix_inc();
    return old;
}
pub unsafe fn operator_dec_4(a: *mut S) -> *mut S {
    (*a).v.prefix_dec();
    return a;
}
pub unsafe fn operator_post_dec_5(a: *mut S, mut _a1: i32) -> S {
    let mut old: S = (*a);
    (*a).v.prefix_dec();
    return old;
}
pub unsafe fn operator_add_11(a: *const S, mut b: i32) -> S {
    return S {
        v: (((*a).v) + (b)),
    };
}
pub unsafe fn operator_add_12(mut a: i32, b: *const S) -> S {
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
    {
        temporary!(__tmp_0: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_0 = ({
                        let _a: *const S = &a;
                        operator_add_9(_a, &b)
                    })
                );
                &mut __tmp_0
            })
            .v) == (9))
        )
    };
    {
        temporary!(__tmp_1: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_1 = ({
                        let _a: *const S = &a;
                        operator_sub_10(_a, &b)
                    })
                );
                &mut __tmp_1
            })
            .v) == (5))
        )
    };
    {
        temporary!(__tmp_2: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_2 = ({
                        let _a: *const S = &a;
                        operator_mul_6(_a, &b)
                    })
                );
                &mut __tmp_2
            })
            .v) == (14))
        )
    };
    {
        temporary!(__tmp_3: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_3 = ({
                        let _a: *const S = &a;
                        operator_div_7(_a, &b)
                    })
                );
                &mut __tmp_3
            })
            .v) == (3))
        )
    };
    {
        temporary!(__tmp_4: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_4 = ({
                        let _a: *const S = &a;
                        operator_rem_8(_a, &b)
                    })
                );
                &mut __tmp_4
            })
            .v) == (1))
        )
    };
    {
        temporary!(__tmp_5: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_5 = ({
                        let _a: *const S = &a;
                        operator_pos_0(_a)
                    })
                );
                &mut __tmp_5
            })
            .v) == (7))
        )
    };
    {
        temporary!(__tmp_6: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_6 = ({
                        let _a: *const S = &a;
                        operator_neg_1(_a)
                    })
                );
                &mut __tmp_6
            })
            .v) == (-7_i32))
        )
    };
    assert!(
        (((*({
            let _a: *mut S = &mut a;
            operator_inc_2(_a)
        }))
        .v) == (8))
    );
    {
        temporary!(__tmp_7: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_7 = ({
                        let _a: *mut S = &mut a;
                        operator_post_inc_3(_a, 0)
                    })
                );
                &mut __tmp_7
            })
            .v) == (8))
        )
    };
    assert!(((a.v) == (9)));
    assert!(
        (((*({
            let _a: *mut S = &mut a;
            operator_dec_4(_a)
        }))
        .v) == (8))
    );
    {
        temporary!(__tmp_8: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_8 = ({
                        let _a: *mut S = &mut a;
                        operator_post_dec_5(_a, 0)
                    })
                );
                &mut __tmp_8
            })
            .v) == (8))
        )
    };
    assert!(((a.v) == (7)));
    {
        temporary!(__tmp_9: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_9 = ({
                        let _a: *const S = &a;
                        operator_add_11(_a, 1)
                    })
                );
                &mut __tmp_9
            })
            .v) == (8))
        )
    };
    {
        temporary!(__tmp_10: S );
        assert!(
            (((*{
                temporary!(__tmp_10 = (operator_add_12(1, &a,)));
                &mut __tmp_10
            })
            .v) == (8))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
