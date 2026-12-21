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
    pub v: u32,
}
impl S {
    pub unsafe fn operator_assign_1(self: LvalueRef<Self>, mut n: u32) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        (*this).v = n;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign(
        self: LvalueRef<Self>,
        o: LvalueRef<Const<S>>,
    ) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        let o = (o.as_ptr() as *const S);
        (*this).v = ((*this).v).wrapping_add((*o).v);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        self: LvalueRef<Self>,
        o: LvalueRef<Const<S>>,
    ) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        let o = (o.as_ptr() as *const S);
        (*this).v = ((*this).v).wrapping_sub((*o).v);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_mul_assign(
        self: LvalueRef<Self>,
        o: LvalueRef<Const<S>>,
    ) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        let o = (o.as_ptr() as *const S);
        (*this).v = ((*this).v).wrapping_mul((*o).v);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_div_assign(
        self: LvalueRef<Self>,
        o: LvalueRef<Const<S>>,
    ) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        let o = (o.as_ptr() as *const S);
        (*this).v = ((*this).v).wrapping_div((*o).v);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_rem_assign(
        self: LvalueRef<Self>,
        o: LvalueRef<Const<S>>,
    ) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        let o = (o.as_ptr() as *const S);
        (*this).v = ((*this).v).wrapping_rem((*o).v);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_bitand_assign(
        self: LvalueRef<Self>,
        o: LvalueRef<Const<S>>,
    ) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        let o = (o.as_ptr() as *const S);
        (*this).v &= (*o).v;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_bitor_assign(
        self: LvalueRef<Self>,
        o: LvalueRef<Const<S>>,
    ) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        let o = (o.as_ptr() as *const S);
        (*this).v |= (*o).v;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_bitxor_assign(
        self: LvalueRef<Self>,
        o: LvalueRef<Const<S>>,
    ) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        let o = (o.as_ptr() as *const S);
        (*this).v ^= (*o).v;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_assign(self: LvalueRef<Self>, mut n: i32) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        (*this).v <<= n;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shr_assign(self: LvalueRef<Self>, mut n: i32) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        (*this).v >>= n;
        return LvalueRef::bind(&mut (*this));
    }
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
    (&raw mut a)
        .bind_lvalue()
        .operator_add_assign(LvalueRef::bind(&b));
    assert!(((a.v) == (10_u32)));
    (&raw mut a)
        .bind_lvalue()
        .operator_sub_assign(LvalueRef::bind(&b));
    assert!(((a.v) == (6_u32)));
    (&raw mut a)
        .bind_lvalue()
        .operator_mul_assign(LvalueRef::bind(&b));
    assert!(((a.v) == (24_u32)));
    (&raw mut a)
        .bind_lvalue()
        .operator_div_assign(LvalueRef::bind(&b));
    assert!(((a.v) == (6_u32)));
    (&raw mut a)
        .bind_lvalue()
        .operator_rem_assign(LvalueRef::bind(&b));
    assert!(((a.v) == (2_u32)));
    (&raw mut a)
        .bind_lvalue()
        .operator_bitor_assign(LvalueRef::bind(&b));
    assert!(((a.v) == (6_u32)));
    (&raw mut a)
        .bind_lvalue()
        .operator_bitand_assign(LvalueRef::bind(&b));
    assert!(((a.v) == (4_u32)));
    (&raw mut a)
        .bind_lvalue()
        .operator_bitxor_assign(LvalueRef::bind(&b));
    assert!(((a.v) == (0_u32)));
    (&raw mut a).bind_lvalue().operator_assign_1(3_u32);
    assert!(((a.v) == (3_u32)));
    (&raw mut a).bind_lvalue().operator_shl_assign(2);
    assert!(((a.v) == (12_u32)));
    (&raw mut a).bind_lvalue().operator_shr_assign(1);
    assert!(((a.v) == (6_u32)));
    ({
        let _o: *const S = &b;
        (&raw mut (*(((&raw mut a)
            .bind_lvalue()
            .operator_add_assign(LvalueRef::bind(&b)))
        .as_ptr() as *mut S)))
            .bind_lvalue()
            .operator_add_assign(LvalueRef::bind(_o))
    });
    assert!(((a.v) == (14_u32)));
    let mut c: S = S { v: 0_u32 };
    c = (*(((&raw mut a).bind_lvalue().operator_assign_1(1_u32)).as_ptr() as *mut S));
    assert!(((a.v) == (1_u32)));
    assert!(((c.v) == (1_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
