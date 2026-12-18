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
    pub unsafe fn operator_add_1(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) + ((*o).v)),
        };
    }
    pub unsafe fn operator_sub_2(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) - ((*o).v)),
        };
    }
    pub unsafe fn operator_mul(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) * ((*o).v)),
        };
    }
    pub unsafe fn operator_div(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) / ((*o).v)),
        };
    }
    pub unsafe fn operator_rem(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) % ((*o).v)),
        };
    }
    pub unsafe fn operator_pos_6(this: LvalueRef<Const<Self>>) -> S {
        let this = (this.as_ptr() as *const S);
        return S { v: (*this).v };
    }
    pub unsafe fn operator_neg_7(this: LvalueRef<Const<Self>>) -> S {
        let this = (this.as_ptr() as *const S);
        return S { v: -(*this).v };
    }
    pub unsafe fn operator_inc_8(this: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (this.as_ptr() as *mut S);
        (*this).v.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(this: LvalueRef<Self>, mut _a0: i32) -> S {
        let this = (this.as_ptr() as *mut S);
        let mut old: S = (*this);
        (*this).v.prefix_inc();
        return old;
    }
    pub unsafe fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (this.as_ptr() as *mut S);
        (*this).v.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_11(this: LvalueRef<Self>, mut _a0: i32) -> S {
        let this = (this.as_ptr() as *mut S);
        let mut old: S = (*this);
        (*this).v.prefix_dec();
        return old;
    }
}
operators!(
    S,
    unary_plus = |__return, __lhs| -> S {
        __return.write(S::operator_pos_6(LvalueRef::bind(&raw const (*__lhs))));
    },
    unary_minus = |__return, __lhs| -> S {
        __return.write(S::operator_neg_7(LvalueRef::bind(&raw const (*__lhs))));
    },
    prefix_increment = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*((S::operator_inc_8(LvalueRef::bind(&raw mut (*__lhs)))).as_ptr() as *mut S)),
        ))
    },
    postfix_increment = |__return, __lhs| -> S {
        __return.write(S::operator_post_inc_9(
            LvalueRef::bind(&raw mut (*__lhs)),
            0,
        ));
    },
    prefix_decrement = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            &mut (*((S::operator_dec_10(LvalueRef::bind(&raw mut (*__lhs)))).as_ptr() as *mut S)),
        ))
    },
    postfix_decrement = |__return, __lhs| -> S {
        __return.write(S::operator_post_dec_11(
            LvalueRef::bind(&raw mut (*__lhs)),
            0,
        ));
    },
    multiplication = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_mul(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
    division = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_div(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
    remainder = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_rem(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_add_1(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
    subtraction = |__return, __lhs, __rhs| -> S {
        __return.write(S::operator_sub_2(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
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
    let mut a: S = S { v: 7 };
    let mut b: S = S { v: 2 };
    assert!((((S::operator_add_1(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),)).v) == (9)));
    assert!((((S::operator_sub_2(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),)).v) == (5)));
    assert!((((S::operator_mul(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),)).v) == (14)));
    assert!((((S::operator_div(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),)).v) == (3)));
    assert!((((S::operator_rem(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),)).v) == (1)));
    assert!((((S::operator_pos_6(LvalueRef::bind(&raw const a),)).v) == (7)));
    assert!((((S::operator_neg_7(LvalueRef::bind(&raw const a),)).v) == (-7_i32)));
    assert!((((*((S::operator_inc_8(LvalueRef::bind(&raw mut a),)).as_ptr() as *mut S)).v) == (8)));
    assert!((((S::operator_post_inc_9(LvalueRef::bind(&raw mut a), 0,)).v) == (8)));
    assert!(((a.v) == (9)));
    assert!(
        (((*((S::operator_dec_10(LvalueRef::bind(&raw mut a),)).as_ptr() as *mut S)).v) == (8))
    );
    assert!((((S::operator_post_dec_11(LvalueRef::bind(&raw mut a), 0,)).v) == (8)));
    assert!(((a.v) == (7)));
    assert!(
        (((*((S::operator_inc_8(LvalueRef::bind(
            &raw mut (*((S::operator_inc_8(LvalueRef::bind(&raw mut a),)).as_ptr() as *mut S))
        ),))
        .as_ptr() as *mut S))
            .v)
            == (9))
    );
    {
        temporary!(__tmp_0: S = ZeroInitialization::zero_init());
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_0 = S { v: 4 });
                S::operator_add_1(
                    LvalueRef::bind(&(*(temporary!(__tmp_1 = S { v: 3 })))),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
            .v) == (7))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
