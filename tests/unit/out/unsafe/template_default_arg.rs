extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, CppFromUnsafe)]
#[cpp_from(i32, new_1, value)]
pub struct A {
    pub v: i32,
}
impl A {
    pub unsafe fn new_2(&mut self) {
        (self as *mut Self).write(A { v: 1 });
    }
    pub unsafe fn new_1(&mut self, mut v: i32) {
        (self as *mut Self).write(A { v: v });
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<A>::uninit();
                A::new_2(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg)]
pub struct B {
    pub v: i32,
}
impl B {
    pub unsafe fn new(&mut self) {
        (self as *mut Self).write(B { v: 2 });
    }
}
impl Default for B {
    fn default() -> Self {
        unsafe {
            {
                let mut __v = ::std::mem::MaybeUninit::<B>::uninit();
                B::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct NoDefault {
    pub v: i32,
}
impl NoDefault {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(NoDefault { v: v });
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
#[derive(Copy, Clone, VaArg, FnPtrArg, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct S_NoDefault_ {
    pub v: i32,
}
impl S_NoDefault_ {
    pub unsafe fn new(&mut self, mut v: i32) {
        (self as *mut Self).write(S_NoDefault_ { v: v });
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
                let mut __v = ::std::mem::MaybeUninit::<A>::uninit();
                A::new_2(&mut *__v.as_mut_ptr());
                __v.assume_init()
            })
        }) == (1))
    );
    assert!(
        ((unsafe {
            used_0({
                let mut __v = ::std::mem::MaybeUninit::<A>::uninit();
                A::new_1(&mut *__v.as_mut_ptr(), { 5 });
                __v.assume_init()
            })
        }) == (5))
    );
    assert!(
        ((unsafe {
            used_1({
                let mut __v = ::std::mem::MaybeUninit::<B>::uninit();
                B::new(&mut *__v.as_mut_ptr());
                __v.assume_init()
            })
        }) == (2))
    );
    assert!(
        ((unsafe {
            scaled_2(
                {
                    let mut __v = ::std::mem::MaybeUninit::<A>::uninit();
                    A::new_1(&mut *__v.as_mut_ptr(), { 3 });
                    __v.assume_init()
                },
                (::std::mem::size_of::<A>() as i32),
            )
        }) == ((3) * (::std::mem::size_of::<A>() as i32)))
    );
    assert!(
        ((unsafe {
            scaled_2(
                {
                    let mut __v = ::std::mem::MaybeUninit::<A>::uninit();
                    A::new_1(&mut *__v.as_mut_ptr(), { 3 });
                    __v.assume_init()
                },
                2,
            )
        }) == (6))
    );
    assert!(
        ((unsafe {
            always_given_3({
                let mut __v = ::std::mem::MaybeUninit::<NoDefault>::uninit();
                NoDefault::new(&mut *__v.as_mut_ptr(), { 3 });
                __v.assume_init()
            })
        }) == (3))
    );
    let mut s: S_NoDefault_ = {
        let mut __v = ::std::mem::MaybeUninit::<S_NoDefault_>::uninit();
        S_NoDefault_::new(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    assert!(
        ((unsafe {
            S_NoDefault_::get(&s, {
                let mut __v = ::std::mem::MaybeUninit::<NoDefault>::uninit();
                NoDefault::new(&mut *__v.as_mut_ptr(), { 4 });
                __v.assume_init()
            })
        }) == (5))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
