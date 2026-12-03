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
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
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
}
impl ConstructibleFromUnsafe<(i32,)> for S {
    unsafe fn constructor(this: *mut Self, (mut init,): (i32,)) {
        (&raw mut (*this).v).write(init);
        (unsafe { S::mut_method(this) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            (unsafe { S::const_method((this).cast_const()) });
    }
}
impl ConvertibleToUnsafe<S> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for S {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <S as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<S> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for S {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <S as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<S> for RvalueRefUnsafe<i32> {}
impl DestructibleUnsafe for S {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { S::mut_method(this) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) +=
            (unsafe { S::const_method((this).cast_const()) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl ConstructibleFromUnsafe<(i32, i32)> for Point {
    unsafe fn constructor(this: *mut Self, (mut x, mut y): (i32, i32)) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl ConstructibleFromUnsafe<(i32,)> for Point {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        <Point as ConstructibleFromUnsafe<(i32, i32)>>::constructor(this, (v, ((v) + (1))));
        (*this).y *= 10;
    }
}
impl ConvertibleToUnsafe<Point> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Point {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Point as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Point> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Point {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Point as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Point> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<()> for Point {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <Point as ConstructibleFromUnsafe<(i32,)>>::constructor(this, (4,));
        (*this).x += 100;
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Point = <Point>::zero_init();
                <Point as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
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
        object_unsafe!(s, S, (i32,), (3,));
        assert!(((s.v) == (4)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (8)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_0)) == (18)));
    object_unsafe!(p, Point);
    assert!(((p.x) == (104)));
    assert!(((p.y) == (50)));
    object_unsafe!(q, Point, (i32,), (7,));
    assert!(((q.x) == (7)));
    assert!(((q.y) == (80)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const total_0);
}
