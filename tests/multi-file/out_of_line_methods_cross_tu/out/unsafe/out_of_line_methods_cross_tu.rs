extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe, Default)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn get(&self) -> i32 {
        return self.v;
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, Default)]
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
    DestructibleUnsafe,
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
    DestructibleUnsafe,
    CopyableUnsafe,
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
    let mut s: S = {
        let mut __v: S = <S>::zero_init();
        S::construct(&mut __v, { 1 });
        __v
    };
    assert!(((unsafe { S::get(&s,) }) == (1)));
    (unsafe { S::set(&mut s, 4) });
    assert!(((unsafe { S::get(&s,) }) == (4)));
    assert!(((unsafe { S::add(&mut s, 2,) }) == (6)));
    let mut m: M = {
        let mut __v: M = <M>::zero_init();
        M::construct(&mut __v, { 2 });
        __v
    };
    let mut n: M = {
        let mut __v: M = <M>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut m });
        __v
    };
    assert!(((n.v) == (2)));
    let mut c: M = {
        let mut __v: M = <M>::zero_init();
        CopyConstructibleUnsafe::copy_constructor(&mut __v, { &n });
        __v
    };
    assert!(((c.v) == (3)));
    assert!(((unsafe { move_m_1(5,) }) == (5)));
    let mut derived: Derived = {
        let mut __v: Derived = <Derived>::zero_init();
        Derived::construct(&mut __v, { 3 });
        __v
    };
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
    pub unsafe fn construct(&mut self, mut x: i32) {
        (&raw mut self.v).write(x);
    }
}
impl M {
    pub unsafe fn construct(&mut self, mut x: i32) {
        (&raw mut self.v).write(x);
    }
}
impl MoveConstructibleUnsafe for M {
    unsafe fn move_constructor(&mut self, _a0: *mut M) {
        (&raw mut self.v).write((*_a0).v);
    }
}
impl CopyConstructibleUnsafe for M {
    unsafe fn copy_constructor(&mut self, o: *const M) {
        (&raw mut self.v).write((((*o).v) + (1)));
    }
}
impl Derived {
    pub unsafe fn construct(&mut self, mut factor: i32) {
        (&raw mut self.factor).write(factor);
    }
}
impl S {}
impl DestructibleUnsafe for S {
    unsafe fn destroy(&mut self) {}
}
impl S {
    pub unsafe fn set(&mut self, mut x: i32) {
        self.v = x;
    }
}
impl S {
    pub unsafe fn add(&mut self, mut x: i32) -> i32 {
        self.v += x;
        return self.v;
    }
}
impl M {}
pub unsafe fn move_m_1(mut x: i32) -> i32 {
    let mut m: M = {
        let mut __v: M = <M>::zero_init();
        M::construct(&mut __v, { x });
        __v
    };
    let mut n: M = {
        let mut __v: M = <M>::zero_init();
        MoveConstructibleUnsafe::move_constructor(&mut __v, { &mut m });
        __v
    };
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
