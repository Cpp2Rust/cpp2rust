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
    pub unsafe fn get(this: *const Self) -> i32 {
        return (*this).v;
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct M {
    pub v: i32,
}
impl M {}
pub unsafe trait Base {
    unsafe fn apply(&mut self, x: i32) -> i32;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct Derived {
    pub factor: i32,
}
impl Derived {}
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
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn pair_diff_0(mut p: *const Pair) -> i32 {
    return (((*p).first) - ((*p).second));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(s, S(1));
    assert!(((unsafe { S::get(&raw const s,) }) == (1)));
    (unsafe { S::set(&raw mut s, 4) });
    assert!(((unsafe { S::get(&raw const s,) }) == (4)));
    assert!(((unsafe { S::add(&raw mut s, 2,) }) == (6)));
    object_unsafe!(m, M(2));
    object_unsafe!(n, M, RvalueRefUnsafe::bind(&mut m));
    assert!(((n.v) == (2)));
    object_unsafe!(c, M, LvalueRefUnsafe::bind(&n));
    assert!(((c.v) == (3)));
    assert!(((unsafe { move_m_1(5,) }) == (5)));
    object_unsafe!(derived, Derived(3));
    let mut base: *mut dyn Base = (&mut derived as *mut Derived);
    assert!(((unsafe { (*base).apply(5,) }) == (15)));
    let mut pair: Pair = Pair {
        first: 7,
        second: 3,
    };
    assert!(((unsafe { pair_sum_2((&mut pair as *mut Pair).cast_const(),) }) == (10)));
    assert!(((unsafe { pair_diff_0((&mut pair as *mut Pair).cast_const(),) }) == (4)));
    return 0;
}
impl S {
    pub unsafe fn construct(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
    }
}
impl M {
    pub unsafe fn construct(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for M {
    unsafe fn constructor(&mut self, (_a0,): (RvalueRefUnsafe<M>,)) {
        let _a0 = (_a0.as_ptr() as *mut M);
        (&raw mut self.v).write((*_a0).v);
    }
}
impl MoveConstructibleUnsafe for M {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for M {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<M>>,)) {
        let o = (o.as_ptr() as *const M);
        (&raw mut self.v).write((((*o).v) + (1)));
    }
}
impl CopyConstructibleUnsafe for M {}
impl Derived {
    pub unsafe fn construct(this: *mut Self, mut factor: i32) {
        (&raw mut (*this).factor).write(factor);
    }
}
impl S {}
impl DestructibleUnsafe for S {
    unsafe fn destroy(this: *mut Self) {}
}
impl S {
    pub unsafe fn set(this: *mut Self, mut x: i32) {
        (*this).v = x;
    }
}
impl S {
    pub unsafe fn add(this: *mut Self, mut x: i32) -> i32 {
        (*this).v += x;
        return (*this).v;
    }
}
impl M {}
pub unsafe fn move_m_1(mut x: i32) -> i32 {
    object_unsafe!(m, M(x));
    object_unsafe!(n, M, RvalueRefUnsafe::bind(&mut m));
    return n.v;
}
impl Derived {}
pub unsafe fn pair_sum_2(mut p: *const Pair) -> i32 {
    return (((*p).first) + ((*p).second));
}
unsafe impl Base for Derived {
    unsafe fn apply(&mut self, x: i32) -> i32 {
        return ((self.factor) * (x));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
