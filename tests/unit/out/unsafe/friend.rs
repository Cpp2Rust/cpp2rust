#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn get_0(v: LvalueRef<Const<V>>) -> i32 {
    let v = (v.as_ptr() as *const V);
    return (*v).x;
}
pub unsafe fn operator_eq_1(a: LvalueRef<Const<V>>, b: LvalueRef<Const<V>>) -> bool {
    let a = (a.as_ptr() as *const V);
    let b = (b.as_ptr() as *const V);
    return (((*a).x) == ((*b).x));
}
pub unsafe fn scaled_2(v: LvalueRef<Const<V>>, mut k: i32) -> i32 {
    let v = (v.as_ptr() as *const V);
    return (((*v).x) * (k));
}
pub unsafe fn scaled_3(v: LvalueRef<Const<V>>, mut k: f64) -> f64 {
    let v = (v.as_ptr() as *const V);
    return (((*v).x as f64) * (k));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct V {
    pub x: i32,
}
operators!(
    V,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const V = __lhs;
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(__rhs))
        })
    },
);
pub unsafe fn get_4(w: LvalueRef<Const<W_int_>>) -> i32 {
    let w = (w.as_ptr() as *const W_int_);
    return (*w).x;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct W_int_ {
    pub x: i32,
}
pub unsafe fn get_5(w: LvalueRef<Const<W_long_>>) -> i64 {
    let w = (w.as_ptr() as *const W_long_);
    return (*w).x;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct W_long_ {
    pub x: i64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D {
    pub x: i32,
}
pub unsafe fn declared_then_defined_6(d: LvalueRef<Const<D>>) -> i32 {
    let d = (d.as_ptr() as *const D);
    return (((*d).x) + (1));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: V = V { x: 3 };
    let mut b: V = V { x: 3 };
    let mut c: V = V { x: 4 };
    assert!(((get_0(LvalueRef::bind(&a),)) == (3)));
    assert!(
        ({
            let _a: *const V = &a;
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
    );
    assert!(
        (!({
            let _a: *const V = &a;
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&c))
        }))
    );
    assert!(((scaled_2(LvalueRef::bind(&c), 2,)) == (8)));
    assert!(((scaled_3(LvalueRef::bind(&c), 1.5_f64,)) == (6_f64)));
    let mut wi: W_int_ = W_int_ { x: 5 };
    let mut wl: W_long_ = W_long_ { x: 6_i64 };
    assert!(((get_4(LvalueRef::bind(&wi),)) == (5)));
    assert!(((get_5(LvalueRef::bind(&wl),)) == (6_i64)));
    let mut d: D = D { x: 7 };
    assert!(((declared_then_defined_6(LvalueRef::bind(&d),)) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
