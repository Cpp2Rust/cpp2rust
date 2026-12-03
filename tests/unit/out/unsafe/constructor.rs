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
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct, value)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn const_method(this: *const Self) -> i32 {
        return (((*this).v) * (2));
    }
    pub unsafe fn mut_method(this: *mut Self) {
        (*this).v += 1;
    }
    pub unsafe fn construct(this: *mut Self, mut init: i32) {
        (&raw mut (*this).v).write(init);
        (unsafe { S::mut_method(this) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            (unsafe { S::const_method((this).cast_const()) });
    }
}
impl DestructibleUnsafe for S {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { S::mut_method(this) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            (unsafe { S::const_method((this).cast_const()) });
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn construct_2(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
    pub unsafe fn construct_1(this: *mut Self, mut v: i32) {
        Point::construct_2(this, v, ((v) + (1)));
        (*this).y *= 10;
    }
}
impl DefaultConstructibleUnsafe for Point {
    unsafe fn default_constructor(this: *mut Self) {
        Point::construct_1(this, 4);
        (*this).x += 100;
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Point = <Point>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
        object_unsafe!(s, S(3));
        assert!(((s.v) == (4)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (8)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (18)));
    object_unsafe!(p, Point);
    assert!(((p.x) == (104)));
    assert!(((p.y) == (50)));
    object_unsafe!(q, Point::construct_1(7));
    assert!(((q.x) == (7)));
    assert!(((q.y) == (80)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const total_0);
}
