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
impl S {
    pub unsafe fn operator_add_1(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) + ((*o).v)),
        };
    }
    pub unsafe fn operator_sub_2(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) - ((*o).v)),
        };
    }
    pub unsafe fn operator_mul(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) * ((*o).v)),
        };
    }
    pub unsafe fn operator_div(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) / ((*o).v)),
        };
    }
    pub unsafe fn operator_rem(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) % ((*o).v)),
        };
    }
    pub unsafe fn operator_pos_6(this: *const Self) -> S {
        return S { v: (*this).v };
    }
    pub unsafe fn operator_neg_7(this: *const Self) -> S {
        return S { v: -(*this).v };
    }
    pub unsafe fn operator_inc_8(this: *mut Self) -> *mut S {
        (*this).v.prefix_inc();
        return &mut (*this);
    }
    pub unsafe fn operator_post_inc_9(this: *mut Self, mut _a0: i32) -> S {
        let mut old: S = (*this);
        (*this).v.prefix_inc();
        return old;
    }
    pub unsafe fn operator_dec_10(this: *mut Self) -> *mut S {
        (*this).v.prefix_dec();
        return &mut (*this);
    }
    pub unsafe fn operator_post_dec_11(this: *mut Self, mut _a0: i32) -> S {
        let mut old: S = (*this);
        (*this).v.prefix_dec();
        return old;
    }
}
operators!(
    S,
    unary_plus = |__return, __lhs| -> S {
        __return.write(S::operator_pos_6(&raw const (*__lhs)));
    },
    unary_minus = |__return, __lhs| -> S {
        __return.write(S::operator_neg_7(&raw const (*__lhs)));
    },
    prefix_increment = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(&mut (*S::operator_inc_8(&raw mut (*__lhs)))))
    },
    postfix_increment = |__return, __lhs| -> S {
        __return.write(S::operator_post_inc_9(&raw mut (*__lhs), 0));
    },
    prefix_decrement = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(&mut (*S::operator_dec_10(&raw mut (*__lhs)))))
    },
    postfix_decrement = |__return, __lhs| -> S {
        __return.write(S::operator_post_dec_11(&raw mut (*__lhs), 0));
    },
    multiplication = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_mul(&raw const (*__lhs), __rhs));
    },
    division = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_div(&raw const (*__lhs), __rhs));
    },
    remainder = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_rem(&raw const (*__lhs), __rhs));
    },
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_add_1(&raw const (*__lhs), __rhs));
    },
    subtraction = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_sub_2(&raw const (*__lhs), __rhs));
    },
);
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
                temporary!(__tmp_0 = (S::operator_add_1(&raw const a, &b,)));
                &mut __tmp_0
            })
            .v) == (9))
        )
    };
    {
        temporary!(__tmp_1: S );
        assert!(
            (((*{
                temporary!(__tmp_1 = (S::operator_sub_2(&raw const a, &b,)));
                &mut __tmp_1
            })
            .v) == (5))
        )
    };
    {
        temporary!(__tmp_2: S );
        assert!(
            (((*{
                temporary!(__tmp_2 = (S::operator_mul(&raw const a, &b,)));
                &mut __tmp_2
            })
            .v) == (14))
        )
    };
    {
        temporary!(__tmp_3: S );
        assert!(
            (((*{
                temporary!(__tmp_3 = (S::operator_div(&raw const a, &b,)));
                &mut __tmp_3
            })
            .v) == (3))
        )
    };
    {
        temporary!(__tmp_4: S );
        assert!(
            (((*{
                temporary!(__tmp_4 = (S::operator_rem(&raw const a, &b,)));
                &mut __tmp_4
            })
            .v) == (1))
        )
    };
    {
        temporary!(__tmp_5: S );
        assert!(
            (((*{
                temporary!(__tmp_5 = (S::operator_pos_6(&raw const a,)));
                &mut __tmp_5
            })
            .v) == (7))
        )
    };
    {
        temporary!(__tmp_6: S );
        assert!(
            (((*{
                temporary!(__tmp_6 = (S::operator_neg_7(&raw const a,)));
                &mut __tmp_6
            })
            .v) == (-7_i32))
        )
    };
    assert!((((*S::operator_inc_8(&raw mut a,)).v) == (8)));
    {
        temporary!(__tmp_7: S );
        assert!(
            (((*{
                temporary!(__tmp_7 = (S::operator_post_inc_9(&raw mut a, 0,)));
                &mut __tmp_7
            })
            .v) == (8))
        )
    };
    assert!(((a.v) == (9)));
    assert!((((*S::operator_dec_10(&raw mut a,)).v) == (8)));
    {
        temporary!(__tmp_8: S );
        assert!(
            (((*{
                temporary!(__tmp_8 = (S::operator_post_dec_11(&raw mut a, 0,)));
                &mut __tmp_8
            })
            .v) == (8))
        )
    };
    assert!(((a.v) == (7)));
    assert!((((*S::operator_inc_8(&raw mut (*S::operator_inc_8(&raw mut a,)),)).v) == (9)));
    {
        temporary!(__tmp_10: S );
        temporary!(__tmp_11: S );
        temporary!(__tmp_9: S );
        assert!(
            (((*{
                temporary!(
                    __tmp_9 = ({
                        temporary!(__tmp_10 = S { v: 4 });
                        S::operator_add_1(
                            &(*{
                                temporary!(__tmp_11 = S { v: 3 });
                                &mut __tmp_11
                            }),
                            &mut __tmp_10,
                        )
                    })
                );
                &mut __tmp_9
            })
            .v) == (7))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
