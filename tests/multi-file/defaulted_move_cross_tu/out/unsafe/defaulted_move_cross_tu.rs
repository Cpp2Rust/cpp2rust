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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct S {
    pub v: Vec<i32>,
    pub n: [i32; 2],
}
impl ConstructibleFromUnsafe<(i32,)> for S {
    unsafe fn constructor(this: *mut Self, (mut x,): (i32,)) {
        (&raw mut (*this).v).write(Vec::from_fn((x as usize), |_| {
            copy_constructed_unsafe(&mut x)
        }));
        (&raw mut (*this).n).write([x, ((x) + (1))]);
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
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct T {
    pub v: Vec<i32>,
}
impl T {
    pub unsafe fn size(this: *const Self) -> i32 {
        return (((*this).v.len()) as i32);
    }
}
impl ConstructibleFromUnsafe<()> for T {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).v).write(Vec::new());
    }
}
pub unsafe fn sum_0(s: *const S) -> i32 {
    return (((((*s).v.len()) as i32) + ((*s).n[(0) as usize])) + ((*s).n[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(s, S, (i32,), (2,));
    assert!(((unsafe { sum_0(&s,) }) == (7)));
    assert!(((unsafe { shuffle_1(3,) }) == (10)));
    let mut t: T = T {
        v: Vec::from([1, 2]),
    };
    assert!(((unsafe { T::size(&raw const t,) }) == (2)));
    return 0;
}
pub unsafe fn shuffle_1(mut x: i32) -> i32 {
    object_unsafe!(a, S, (i32,), (x,));
    object_unsafe!(b, S, RvalueRefUnsafe::bind(&mut a));
    assert!(a.v.is_empty());
    object_unsafe!(c, S, (i32,), (1,));
    assign_unsafe!(c = RvalueRefUnsafe(b));
    assert!(b.v.is_empty());
    let mut t: T = T { v: Vec::from([1]) };
    object_unsafe!(u, T, RvalueRefUnsafe::bind(&mut t));
    object_unsafe!(w, T);
    assign_unsafe!(w = RvalueRefUnsafe(u));
    assert!(
        (((unsafe { T::size(&raw const t,) }) == (0))
            && ((unsafe { T::size(&raw const u,) }) == (0)))
            && ((unsafe { T::size(&raw const w,) }) == (1))
    );
    return (unsafe { sum_0(&c) });
}
pub unsafe fn __cpp2rust_init_globals() {}
