extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
pub struct S {
    pub v: Vec<i32>,
    pub n: [i32; 2],
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(Vec::from_fn((x as usize), |_| copy_constructed(&mut x)));
        (&raw mut (*this).n).write([x, ((x) + (1))]);
    }
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct T {
    pub v: Vec<i32>,
}
impl T {
    pub unsafe fn size(this: *const Self) -> i32 {
        return (((*this).v.len()) as i32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for T {
    fn default() -> Self {
        unsafe { T { v: Vec::new() } }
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
    object!(s, S::constructor_1(2));
    assert!(((unsafe { sum_0(&s,) }) == (7)));
    assert!(((unsafe { shuffle_1(3,) }) == (10)));
    let mut t: T = T {
        v: Vec::from([1, 2]),
    };
    assert!(((unsafe { T::size(&raw const t,) }) == (2)));
    return 0;
}
impl S {}
impl T {}
pub unsafe fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, S, |b| <S as MoveConstructible>::move_constructor(
        b,
        RvalueRef::bind(&mut a)
    ));
    assert!(a.v.is_empty());
    object!(c, S::constructor_1(1));
    assign!(c = RvalueRef(b));
    assert!(b.v.is_empty());
    let mut t: T = T { v: Vec::from([1]) };
    object!(u, T, |u| <T as MoveConstructible>::move_constructor(
        u,
        RvalueRef::bind(&mut t)
    ));
    let mut w: T = <T>::default();
    assign!(w = RvalueRef(u));
    assert!(
        (((unsafe { T::size(&raw const t,) }) == (0))
            && ((unsafe { T::size(&raw const u,) }) == (0)))
            && ((unsafe { T::size(&raw const w,) }) == (1))
    );
    return (unsafe { sum_0(&c) });
}
pub unsafe fn __cpp2rust_init_globals() {}
