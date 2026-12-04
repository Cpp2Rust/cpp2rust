extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn get_0(v: *const V) -> i32 {
    return (*v).x;
}
pub unsafe fn operator_eq_1(a: *const V, b: *const V) -> bool {
    return (((*a).x) == ((*b).x));
}
pub unsafe fn scaled_2(v: *const V, mut k: i32) -> i32 {
    return (((*v).x) * (k));
}
pub unsafe fn scaled_3(v: *const V, mut k: f64) -> f64 {
    return (((*v).x as f64) * (k));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct V {
    pub x: i32,
}
impl Cpp17EqualityComparableUnsafe for V {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<V>>,
        __rhs: LvalueRefUnsafe<Const<V>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const V);
        let __rhs = (__rhs.as_ptr() as *const V);
        __return.write(
            (unsafe {
                let _a: *const V = __lhs;
                operator_eq_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(__lhs: LvalueRefUnsafe<Const<V>>, __rhs: LvalueRefUnsafe<Const<V>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const V);
        let __rhs = (__rhs.as_ptr() as *const V);
        return (unsafe {
            let _a: *const V = __lhs;
            operator_eq_1(_a, __rhs)
        });
    }
}
pub unsafe fn get_4(w: *const W_int_) -> i32 {
    return (*w).x;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct W_int_ {
    pub x: i32,
}
pub unsafe fn get_5(w: *const W_long_) -> i64 {
    return (*w).x;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct W_long_ {
    pub x: i64,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct D {
    pub x: i32,
}
pub unsafe fn declared_then_defined_6(d: *const D) -> i32 {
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
    assert!(((unsafe { get_0(&a,) }) == (3)));
    assert!(
        (unsafe {
            let _a: *const V = &a;
            operator_eq_1(_a, &b)
        })
    );
    assert!(
        !(unsafe {
            let _a: *const V = &a;
            operator_eq_1(_a, &c)
        })
    );
    assert!(((unsafe { scaled_2(&c, 2,) }) == (8)));
    assert!(((unsafe { scaled_3(&c, 1.5_f64,) }) == (6_f64)));
    let mut wi: W_int_ = W_int_ { x: 5 };
    let mut wl: W_long_ = W_long_ { x: 6_i64 };
    assert!(((unsafe { get_4(&wi,) }) == (5)));
    assert!(((unsafe { get_5(&wl,) }) == (6_i64)));
    let mut d: D = D { x: 7 };
    assert!(((unsafe { declared_then_defined_6(&d,) }) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
