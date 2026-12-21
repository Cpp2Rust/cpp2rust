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
}
impl S {
    pub unsafe fn twice(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).n) * (2));
    }
    pub unsafe fn modify_copy(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut S);
        let mut f: FnPtr<fn() -> i32> = lambda!(
            {
                let this_: S = (*this);
            },
            || -> i32 {
                (*(&raw mut this_)).n += 10;
                return (*(&raw mut this_)).n;
            }
        );
        let mut r: i32 = f.call();
        return (((r) * (100)) + ((*this).n));
    }
    pub unsafe fn snapshot(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut S);
        let mut f: FnPtr<fn() -> i32> = lambda!(
            {
                let this_: S = (*this);
            },
            || -> i32 {
                return (&raw const (*(&raw mut this_))).bind_lvalue_const().twice();
            }
        );
        (*this).n = 99;
        return f.call();
    }
    pub unsafe fn mixed(self: LvalueRef<Self>, mut k: i32) -> i32 {
        let this = (self.as_ptr() as *mut S);
        let mut f: FnPtr<fn() -> i32> = lambda!(
            {
                let this_: S = (*this);
                let k: i32 = k;
            },
            || -> i32 {
                return (((*(&raw mut this_)).n) + (k));
            }
        );
        (*this).n = 0;
        return f.call();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { n: 1 };
    assert!((((&raw mut s).bind_lvalue().modify_copy()) == (1101)));
    assert!(((s.n) == (1)));
    assert!((((&raw mut s).bind_lvalue().snapshot()) == (2)));
    assert!(((s.n) == (99)));
    assert!((((&raw mut s).bind_lvalue().mixed(1,)) == (100)));
    assert!(((s.n) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
