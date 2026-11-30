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
    CppFromUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct A {
    pub v: i32,
}
impl A {
    pub unsafe fn construct_2(&mut self) {
        (&raw mut self.v).write(1);
    }
    pub unsafe fn construct_1(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: A = <A>::zero_init();
                A::construct_2(&mut __v);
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
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub struct B {
    pub v: i32,
}
impl B {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.v).write(2);
    }
}
impl Default for B {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: B = <B>::zero_init();
                B::construct(&mut __v);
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
    CppFromUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct NoDefault {
    pub v: i32,
}
impl NoDefault {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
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
    CppFromUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct S_NoDefault_ {
    pub v: i32,
}
impl S_NoDefault_ {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
    pub unsafe fn get(&self, mut t: NoDefault) -> i32 {
        return ((self.v) + (t.v));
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
                let mut __v: A = <A>::zero_init();
                A::construct_2(&mut __v);
                __v
            })
        }) == (1))
    );
    assert!(
        ((unsafe {
            used_0({
                let mut __v: A = <A>::zero_init();
                A::construct_1(&mut __v, { 5 });
                __v
            })
        }) == (5))
    );
    assert!(
        ((unsafe {
            used_1({
                let mut __v: B = <B>::zero_init();
                B::construct(&mut __v);
                __v
            })
        }) == (2))
    );
    assert!(
        ((unsafe {
            scaled_2(
                {
                    let mut __v: A = <A>::zero_init();
                    A::construct_1(&mut __v, { 3 });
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
                    let mut __v: A = <A>::zero_init();
                    A::construct_1(&mut __v, { 3 });
                    __v
                },
                2,
            )
        }) == (6))
    );
    assert!(
        ((unsafe {
            always_given_3({
                let mut __v: NoDefault = <NoDefault>::zero_init();
                NoDefault::construct(&mut __v, { 3 });
                __v
            })
        }) == (3))
    );
    let mut s: S_NoDefault_ = {
        let mut __v: S_NoDefault_ = <S_NoDefault_>::zero_init();
        S_NoDefault_::construct(&mut __v, { 1 });
        __v
    };
    assert!(
        ((unsafe {
            S_NoDefault_::get(&s, {
                let mut __v: NoDefault = <NoDefault>::zero_init();
                NoDefault::construct(&mut __v, { 4 });
                __v
            })
        }) == (5))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
