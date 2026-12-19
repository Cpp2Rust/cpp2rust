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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub n: i32,
    pub step: i32,
}
impl S {
    pub unsafe fn add(this: LvalueRef<Self>, mut k: i32) {
        let this = (this.as_ptr() as *mut S);
        (*this).n += k;
    }
    pub unsafe fn scaled(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).n) * ((*this).step));
    }
    pub unsafe fn bump(this: LvalueRef<Self>, mut by: i32) {
        let this = (this.as_ptr() as *mut S);
        let mut inc: FnPtr<fn(i32)> = lambda!(
            {
                let this_: *mut S = this;
            },
            |mut k: i32| {
                (*this_).n += k;
            }
        );
        inc.call(by);
        inc.call(by);
    }
    pub unsafe fn bump_via_method(this: LvalueRef<Self>, mut by: i32) {
        let this = (this.as_ptr() as *mut S);
        let mut inc: FnPtr<fn(i32)> = lambda!(
            {
                let this_: *mut S = this;
            },
            |mut k: i32| {
                S::add(LvalueRef::bind(&raw mut (*this_)), k);
            }
        );
        inc.call(by);
    }
    pub unsafe fn read_scaled(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const S);
        let mut get: FnPtr<fn() -> i32> = lambda!(
            {
                let this_: *const S = this;
            },
            || -> i32 {
                return S::scaled(LvalueRef::bind(&raw const (*this_)));
            }
        );
        return get.call();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { n: 0, step: 2 };
    S::bump(LvalueRef::bind(&raw mut s), 3);
    assert!(((s.n) == (6)));
    S::bump_via_method(LvalueRef::bind(&raw mut s), 4);
    assert!(((s.n) == (10)));
    assert!(((S::read_scaled(LvalueRef::bind(&raw const s),)) == (20)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
