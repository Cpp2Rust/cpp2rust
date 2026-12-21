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
    pub unsafe fn operator_eq_1(self: LvalueRef<Const<Self>>, mut o: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return if (((*this).v) == (o)) { 1 } else { 0 };
    }
    pub unsafe fn operator_eq_2(self: LvalueRef<Const<Self>>, mut o: i64) -> i32 {
        let this = (self.as_ptr() as *const S);
        return if (((*this).v as i64) == (o)) { 2 } else { 0 };
    }
    pub unsafe fn operator_eq_3(self: LvalueRef<Const<Self>>, mut o: f64) -> i32 {
        let this = (self.as_ptr() as *const S);
        return if (((*this).v as f64) == (o)) { 3 } else { 0 };
    }
    pub unsafe fn operator_add(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) + ((*o).v));
    }
    pub unsafe fn operator_sub(self: LvalueRef<Const<Self>>, mut o: S) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) - (o.v));
    }
    pub unsafe fn operator_mul_6(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) * ((*o).v));
    }
    pub unsafe fn operator_mul_7(self: LvalueRef<Const<Self>>, mut o: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return ((((*this).v) * (o)) + (1));
    }
}
pub unsafe fn operator_div_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> i32 {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return (((*a).v) / ((*b).v));
}
pub unsafe fn operator_div_1(mut a: S, mut b: i32) -> i32 {
    return (((a.v) / (b)) + (1));
}
pub unsafe fn operator_rem_2(mut a: S, mut b: S) -> i32 {
    return ((a.v) % (b.v));
}
pub unsafe fn operator_rem_3(a: LvalueRef<Const<S>>, mut b: i32) -> i32 {
    let a = (a.as_ptr() as *const S);
    return ((((*a).v) % (b)) + (1));
}
pub unsafe fn operator_eq_4(mut a: i32, mut b: S) -> i32 {
    return if ((a) == (b.v)) { 4 } else { 0 };
}
pub unsafe fn operator_eq_5(mut a: i64, b: LvalueRef<Const<S>>) -> i32 {
    let b = (b.as_ptr() as *const S);
    return if ((a) == ((*b).v as i64)) { 5 } else { 0 };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 6 };
    let mut t: S = S { v: 4 };
    assert!((((&raw const s).bind_lvalue_const().operator_eq_1(6,)) == (1)));
    assert!((((&raw const s).bind_lvalue_const().operator_eq_2(6_i64,)) == (2)));
    assert!((((&raw const s).bind_lvalue_const().operator_eq_3(6_f64,)) == (3)));
    assert!((((&raw const s).bind_lvalue_const().operator_eq_1(7,)) == (0)));
    assert!(
        (((&raw const s)
            .bind_lvalue_const()
            .operator_add(LvalueRef::bind(&t),))
            == (10))
    );
    assert!((((&raw const s).bind_lvalue_const().operator_sub(t,)) == (2)));
    assert!(
        (((&raw const s)
            .bind_lvalue_const()
            .operator_mul_6(LvalueRef::bind(&t),))
            == (24))
    );
    assert!((((&raw const s).bind_lvalue_const().operator_mul_7(2,)) == (13)));
    assert!(
        (({
            let _a: *const S = &s;
            operator_div_0(LvalueRef::bind(_a), LvalueRef::bind(&t))
        }) == (1))
    );
    assert!(
        (({
            let _a: S = s;
            operator_div_1(_a, 4)
        }) == (2))
    );
    assert!(
        (({
            let _a: S = s;
            operator_rem_2(_a, t)
        }) == (2))
    );
    assert!(
        (({
            let _a: *const S = &s;
            operator_rem_3(LvalueRef::bind(_a), 4)
        }) == (3))
    );
    assert!(((operator_eq_4(6, s,)) == (4)));
    assert!(((operator_eq_5(6_i64, LvalueRef::bind(&s),)) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
