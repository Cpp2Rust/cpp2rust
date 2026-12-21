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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub n: i32,
    pub step: i32,
}
impl S {
    pub unsafe fn add(self: LvalueRef<Self>, mut k: i32) {
        let this = (self.as_ptr() as *mut S);
        (*this).n += k;
    }
    pub unsafe fn scaled(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).n) * ((*this).step));
    }
    pub unsafe fn bump(self: LvalueRef<Self>, mut by: i32) {
        let this = (self.as_ptr() as *mut S);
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
    pub unsafe fn bump_via_method(self: LvalueRef<Self>, mut by: i32) {
        let this = (self.as_ptr() as *mut S);
        let mut inc: FnPtr<fn(i32)> = lambda!(
            {
                let this_: *mut S = this;
            },
            |mut k: i32| {
                (&raw mut (*this_)).bind_lvalue().add(k);
            }
        );
        inc.call(by);
    }
    pub unsafe fn read_scaled(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        let mut get: FnPtr<fn() -> i32> = lambda!(
            {
                let this_: *const S = this;
            },
            || -> i32 {
                return (&raw const (*this_)).bind_lvalue_const().scaled();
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
    (&raw mut s).bind_lvalue().bump(3);
    assert!(((s.n) == (6)));
    (&raw mut s).bind_lvalue().bump_via_method(4);
    assert!(((s.n) == (10)));
    assert!((((&raw const s).bind_lvalue_const().read_scaled()) == (20)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
