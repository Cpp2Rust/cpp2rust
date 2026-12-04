extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move, default = constructor_1)]
#[constructor(constructor_2, value(i32))]
pub struct A {
    pub v: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(1);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: A = ZeroInitializationUnsafe::zero_init();
                A::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move, default = constructor_1)]
pub struct B {
    pub v: i32,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(2);
    }
}
impl Default for B {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: B = ZeroInitializationUnsafe::zero_init();
                B::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
pub struct NoDefault {
    pub v: i32,
}
impl NoDefault {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
pub unsafe fn used_0(mut x: A) -> i32 {
    return x.v;
}
pub unsafe fn used_1(mut x: B) -> i32 {
    return x.v;
}
pub unsafe fn scaled_2(mut x: A, mut n: i32) -> i32 {
    return ((x.v) * (n));
}
pub unsafe fn always_given_3(mut x: NoDefault) -> i32 {
    return x.v;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
pub struct S_NoDefault_ {
    pub v: i32,
}
impl S_NoDefault_ {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn get(this: *const Self, mut t: NoDefault) -> i32 {
        return (((*this).v) + (t.v));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        ((unsafe {
            used_0({
                let mut __v: A = ZeroInitializationUnsafe::zero_init();
                A::constructor_1(&raw mut __v);
                __v
            })
        }) == (1))
    );
    assert!(
        ((unsafe {
            used_0({
                let mut __v: A = ZeroInitializationUnsafe::zero_init();
                A::constructor_2(&raw mut __v, 5);
                __v
            })
        }) == (5))
    );
    assert!(
        ((unsafe {
            used_1({
                let mut __v: B = ZeroInitializationUnsafe::zero_init();
                B::constructor_1(&raw mut __v);
                __v
            })
        }) == (2))
    );
    assert!(
        ((unsafe {
            scaled_2(
                {
                    let mut __v: A = ZeroInitializationUnsafe::zero_init();
                    A::constructor_2(&raw mut __v, 3);
                    __v
                },
                (::std::mem::size_of::<A>() as i32),
            )
        }) == ((3) * (::std::mem::size_of::<A>() as i32)))
    );
    assert!(
        ((unsafe {
            scaled_2(
                {
                    let mut __v: A = ZeroInitializationUnsafe::zero_init();
                    A::constructor_2(&raw mut __v, 3);
                    __v
                },
                2,
            )
        }) == (6))
    );
    assert!(
        ((unsafe {
            always_given_3({
                let mut __v: NoDefault = ZeroInitializationUnsafe::zero_init();
                NoDefault::constructor_1(&raw mut __v, 3);
                __v
            })
        }) == (3))
    );
    object_unsafe!(s, S_NoDefault_::constructor_1(1));
    assert!(
        ((unsafe {
            S_NoDefault_::get(&raw const s, {
                let mut __v: NoDefault = ZeroInitializationUnsafe::zero_init();
                NoDefault::constructor_1(&raw mut __v, 4);
                __v
            })
        }) == (5))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
