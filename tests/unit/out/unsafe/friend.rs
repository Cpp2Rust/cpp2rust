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
impl WeaklyEqualityComparableWithUnsafe for V {
    unsafe fn equal(&self, __rhs: *const Self) -> bool {
        let a: *const V = self as *const V;
        let b: *const V = (&*__rhs) as *const V;
        return (((*a).x) == ((*b).x));
    }
}
pub unsafe fn scaled_1(v: *const V, mut k: i32) -> i32 {
    return (((*v).x) * (k));
}
pub unsafe fn scaled_2(v: *const V, mut k: f64) -> f64 {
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
)]
pub struct V {
    pub x: i32,
}
impl std::cmp::PartialEq for V {
    fn eq(&self, other: &Self) -> bool {
        unsafe { WeaklyEqualityComparableWithUnsafe::equal(self, other as *const V) }
    }
}
impl std::cmp::Eq for V {}
pub unsafe fn get_3(w: *const W_int_) -> i32 {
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
)]
pub struct W_int_ {
    pub x: i32,
}
pub unsafe fn get_4(w: *const W_long_) -> i64 {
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
)]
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
)]
pub struct D {
    pub x: i32,
}
pub unsafe fn declared_then_defined_5(d: *const D) -> i32 {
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
            WeaklyEqualityComparableWithUnsafe::equal(&*(_a), &b)
        })
    );
    assert!(
        !(unsafe {
            let _a: *const V = &a;
            WeaklyEqualityComparableWithUnsafe::equal(&*(_a), &c)
        })
    );
    assert!(((unsafe { scaled_1(&c, 2,) }) == (8)));
    assert!(((unsafe { scaled_2(&c, 1.5_f64,) }) == (6_f64)));
    let mut wi: W_int_ = W_int_ { x: 5 };
    let mut wl: W_long_ = W_long_ { x: 6_i64 };
    assert!(((unsafe { get_3(&wi,) }) == (5)));
    assert!(((unsafe { get_4(&wl,) }) == (6_i64)));
    let mut d: D = D { x: 7 };
    assert!(((unsafe { declared_then_defined_5(&d,) }) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
