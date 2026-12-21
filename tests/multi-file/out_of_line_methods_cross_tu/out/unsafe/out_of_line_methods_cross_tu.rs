#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn get(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (*this).v;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct M {
    pub v: i32,
}
impl M {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct D {
    pub n: i32,
    pub p: *mut i32,
}
impl D {}
pub unsafe trait Base {
    unsafe fn apply(&mut self, x: i32) -> i32;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct Derived {
    pub factor: i32,
}
impl Derived {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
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
    object!(s, S::constructor_1(1));
    assert!((((&raw const s).bind_lvalue_const().get()) == (1)));
    (&raw mut s).bind_lvalue().set(4);
    assert!((((&raw const s).bind_lvalue_const().get()) == (4)));
    assert!((((&raw mut s).bind_lvalue().add(2,)) == (6)));
    object!(m, M::constructor_1(2));
    object!(n, M::constructor_2(RvalueRef::bind(&mut m)));
    assert!(((n.v) == (2)));
    object!(c, M::constructor_3(LvalueRef::bind(&n)));
    assert!(((c.v) == (3)));
    assert!(((move_m_1(5,)) == (5)));
    object!(d, D::constructor_1());
    assert!((((d.n) == (0)) && ((d.p).is_null())));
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
    pub unsafe fn constructor_1(self: *mut Self, mut x: i32) {
        (&raw mut (*self).v).write(x);
    }
}
impl M {
    pub unsafe fn constructor_1(self: *mut Self, mut x: i32) {
        (&raw mut (*self).v).write(x);
    }
    pub unsafe fn constructor_2(self: *mut Self, _a0: RvalueRef<M>) {
        let _a0 = (_a0.as_ptr() as *mut M);
        (&raw mut (*self).v).write((*_a0).v);
    }
    pub unsafe fn constructor_3(self: *mut Self, o: LvalueRef<Const<M>>) {
        let o = (o.as_ptr() as *const M);
        (&raw mut (*self).v).write((((*o).v) + (1)));
    }
}
impl D {
    pub unsafe fn constructor_1(self: *mut Self) {
        (&raw mut (*self).n).write(0);
        (&raw mut (*self).p).write(std::ptr::null_mut());
    }
}
impl Derived {
    pub unsafe fn constructor_1(self: *mut Self, mut factor: i32) {
        (&raw mut (*self).factor).write(factor);
    }
}
impl S {}
impl Destructible for S {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut S);
    }
}
impl S {
    pub unsafe fn set(self: LvalueRef<Self>, mut x: i32) {
        let this = (self.as_ptr() as *mut S);
        (*this).v = x;
    }
}
impl S {
    pub unsafe fn add(self: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (self.as_ptr() as *mut S);
        (*this).v += x;
        return (*this).v;
    }
}
impl M {}
impl M {}
impl M {}
impl D {}
impl Destructible for D {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut D);
    }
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
unsafe impl Base for Derived {
    unsafe fn apply(&mut self, x: i32) -> i32 {
        return ((self.factor) * (x));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
