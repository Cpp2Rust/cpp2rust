#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_add_1(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) + ((*o).v)),
        };
    }
    pub unsafe fn operator_sub_2(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) - ((*o).v)),
        };
    }
    pub unsafe fn operator_mul(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) * ((*o).v)),
        };
    }
    pub unsafe fn operator_div(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) / ((*o).v)),
        };
    }
    pub unsafe fn operator_rem(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) % ((*o).v)),
        };
    }
    pub unsafe fn operator_pos_6(self: LvalueRef<Const<Self>>) -> S {
        let this = (self.as_ptr() as *const S);
        return S { v: (*this).v };
    }
    pub unsafe fn operator_neg_7(self: LvalueRef<Const<Self>>) -> S {
        let this = (self.as_ptr() as *const S);
        return S { v: -(*this).v };
    }
    pub unsafe fn operator_inc_8(self: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        (*this).v.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(self: LvalueRef<Self>, mut _a0: i32) -> S {
        let this = (self.as_ptr() as *mut S);
        let mut old: S = (*this);
        (*this).v.prefix_inc();
        return old;
    }
    pub unsafe fn operator_dec_10(self: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        (*this).v.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_11(self: LvalueRef<Self>, mut _a0: i32) -> S {
        let this = (self.as_ptr() as *mut S);
        let mut old: S = (*this);
        (*this).v.prefix_dec();
        return old;
    }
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
    assert!(
        ((((&raw const a)
            .bind_lvalue_const()
            .operator_add_1(LvalueRef::bind(&b),))
        .v) == (9))
    );
    assert!(
        ((((&raw const a)
            .bind_lvalue_const()
            .operator_sub_2(LvalueRef::bind(&b),))
        .v) == (5))
    );
    assert!(
        ((((&raw const a)
            .bind_lvalue_const()
            .operator_mul(LvalueRef::bind(&b),))
        .v) == (14))
    );
    assert!(
        ((((&raw const a)
            .bind_lvalue_const()
            .operator_div(LvalueRef::bind(&b),))
        .v) == (3))
    );
    assert!(
        ((((&raw const a)
            .bind_lvalue_const()
            .operator_rem(LvalueRef::bind(&b),))
        .v) == (1))
    );
    assert!(((((&raw const a).bind_lvalue_const().operator_pos_6()).v) == (7)));
    assert!(((((&raw const a).bind_lvalue_const().operator_neg_7()).v) == (-7_i32)));
    assert!((((*(((&raw mut a).bind_lvalue().operator_inc_8()).as_ptr() as *mut S)).v) == (8)));
    assert!(((((&raw mut a).bind_lvalue().operator_post_inc_9(0,)).v) == (8)));
    assert!(((a.v) == (9)));
    assert!((((*(((&raw mut a).bind_lvalue().operator_dec_10()).as_ptr() as *mut S)).v) == (8)));
    assert!(((((&raw mut a).bind_lvalue().operator_post_dec_11(0,)).v) == (8)));
    assert!(((a.v) == (7)));
    assert!(
        (((*(((&raw mut (*(((&raw mut a).bind_lvalue().operator_inc_8()).as_ptr() as *mut S)))
            .bind_lvalue()
            .operator_inc_8())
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
                (&(*(temporary!(__tmp_1 = S { v: 3 }))))
                    .bind_lvalue_const()
                    .operator_add_1(LvalueRef::bind(&mut __tmp_0))
            })
            .v) == (7))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
