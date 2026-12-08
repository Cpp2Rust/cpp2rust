#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn get(this: *const Self) -> i32 {
        return (*this).v;
    }
}
impl IsNothrowMoveConstructible for S {
    type Type = TrueType;
}
impl IsCopyConstructible for S {
    type Type = TrueType;
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable)]
pub struct M {
    pub v: i32,
}
impl M {}
impl IsNothrowMoveConstructible for M {
    type Type = FalseType;
}
impl IsCopyConstructible for M {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
pub struct D {
    pub n: i32,
    pub p: *mut i32,
}
impl D {}
impl IsNothrowMoveConstructible for D {
    type Type = TrueType;
}
impl IsCopyConstructible for D {
    type Type = TrueType;
}
pub unsafe trait Base {
    unsafe fn apply(&mut self, x: i32) -> i32;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultInitializable, Copyable)]
pub struct Derived {
    pub factor: i32,
}
impl Derived {}
impl IsNothrowMoveConstructible for Derived {
    type Type = TrueType;
}
impl IsCopyConstructible for Derived {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
impl IsNothrowMoveConstructible for Pair {
    type Type = TrueType;
}
impl IsCopyConstructible for Pair {
    type Type = TrueType;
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
    object!(s, S::constructor_1(1));
    assert!(((S::get(&raw const s,)) == (1)));
    S::set(&raw mut s, 4);
    assert!(((S::get(&raw const s,)) == (4)));
    assert!(((S::add(&raw mut s, 2,)) == (6)));
    object!(m, M::constructor_1(2));
    object!(n, M::constructor_2(RvalueRef::bind(&mut m)));
    assert!(((n.v) == (2)));
    object!(c, M::constructor_3(LvalueRef::bind(&n)));
    assert!(((c.v) == (3)));
    assert!(((move_m_1(5,)) == (5)));
    object!(d, D::constructor_1());
    assert!(((d.n) == (0)) && ((d.p).is_null()));
    object!(derived, Derived::constructor_1(3));
    let mut base: *mut dyn Base = (&mut derived as *mut Derived);
    assert!((((*base).apply(5,)) == (15)));
    let mut pair: Pair = Pair {
        first: 7,
        second: 3,
    };
    assert!(((pair_sum_2((&mut pair as *mut Pair).cast_const(),)) == (10)));
    assert!(((pair_diff_0((&mut pair as *mut Pair).cast_const(),)) == (4)));
    return 0;
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
    }
}
impl M {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<M>) {
        let _a0 = (_a0.as_ptr() as *mut M);
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<M>>) {
        let o = (o.as_ptr() as *const M);
        (&raw mut (*this).v).write((((*o).v) + (1)));
    }
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(0);
        (&raw mut (*this).p).write(std::ptr::null_mut());
    }
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self, mut factor: i32) {
        (&raw mut (*this).factor).write(factor);
    }
}
impl S {}
impl Destructible for S {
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
impl M {}
impl M {}
impl D {}
impl Destructible for D {
    unsafe fn destroy(this: *mut Self) {}
}
pub unsafe fn move_m_1(mut x: i32) -> i32 {
    object!(m, M::constructor_1(x));
    object!(n, M::constructor_2(RvalueRef::bind(&mut m)));
    return n.v;
}
impl Derived {}
pub unsafe fn pair_sum_2(mut p: *const Pair) -> i32 {
    return (((*p).first) + ((*p).second));
}
impl Constructor<()> for D {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unreachable!("D::default_constructor is never defined")
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for M {
    unsafe fn constructor(this: *mut Self, _: (LvalueRef<Const<Self>>,)) {
        unreachable!("M::copy_constructor is never defined")
    }
}
impl Constructor<(RvalueRef<Self>,)> for M {
    unsafe fn constructor(this: *mut Self, _: (RvalueRef<Self>,)) {
        unreachable!("M::move_constructor is never defined")
    }
}
unsafe impl Base for Derived {
    unsafe fn apply(&mut self, x: i32) -> i32 {
        return ((self.factor) * (x));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
