extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut total_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn const_method(&self) -> i32 {
        return ((self.v) * (2));
    }
    pub unsafe fn mut_method(&mut self) {
        self.v += 1;
    }
    pub unsafe fn construct(&mut self, mut init: i32) {
        (&raw mut self.v).write(init);
        (unsafe { S::mut_method(self) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            (unsafe { S::const_method(self) });
    }
    pub unsafe fn destructor(&mut self) {
        (unsafe { S::mut_method(self) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            (unsafe { S::const_method(self) });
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
)]
#[cpp_from(i32, construct_1, value)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn construct_2(&mut self, mut x: i32, mut y: i32) {
        (&raw mut self.x).write(x);
        (&raw mut self.y).write(y);
    }
    pub unsafe fn construct_1(&mut self, mut v: i32) {
        (self as *mut Self).write({
            let mut __v: Point = <Point>::zero_init();
            Point::construct_2(&mut __v, { v }, { ((v) + (1)) });
            __v
        });
        self.y *= 10;
    }
    pub unsafe fn construct_3(&mut self) {
        (self as *mut Self).write({
            let mut __v: Point = <Point>::zero_init();
            Point::construct_1(&mut __v, { 4 });
            __v
        });
        self.x += 100;
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Point = <Point>::zero_init();
                Point::construct_3(&mut __v);
                __v
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut s: S = {
            let mut __v: S = <S>::zero_init();
            S::construct(&mut __v, { 3 });
            __v
        };
        let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        assert!(((s.v) == (4)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (8)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (18)));
    let mut p: Point = {
        let mut __v: Point = <Point>::zero_init();
        Point::construct_3(&mut __v);
        __v
    };
    assert!(((p.x) == (104)));
    assert!(((p.y) == (50)));
    let mut q: Point = {
        let mut __v: Point = <Point>::zero_init();
        Point::construct_1(&mut __v, { 7 });
        __v
    };
    assert!(((q.x) == (7)));
    assert!(((q.y) == (80)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const total_0);
}
