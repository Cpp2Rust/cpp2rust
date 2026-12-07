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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct S {
    pub tag: i32,
    pub v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).tag).write(0_i32);
        (&raw mut (*this).v).write({
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        });
    }
}
pub unsafe fn add_0(mut v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>, mut k: i32) {
    UnsafeCxxVector::push_back((v).bind_lvalue(), (&mut k).bind_lvalue_const());
}
pub unsafe fn run_1(mut h: *mut S) {
    ({
        let _v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            (&mut (*h).v as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
        let _k: i32 = (*h).tag;
        add_0(_v, _k)
    });
    let mut pv: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
        (&mut (*h).v as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
    UnsafeCxxVector::push_back_rvalue(
        (pv).bind_lvalue(),
        (&mut { ((UnsafeCxxVector::size(((pv).cast_const()).bind_lvalue_const())) as i32) })
            .bind_rvalue(),
    );
    assert!(
        (((UnsafeCxxVector::size((&mut (*h).v).bind_lvalue_const())) == (2_usize))
            && ((*UnsafeCxxVector::element((&mut (*h).v).bind_lvalue(), 0_usize)) == (7)))
            && ((*UnsafeCxxVector::element((&mut (*h).v).bind_lvalue(), 1_usize)) == (1))
    );
    assert!((((*h).tag) == (7)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(local, S::constructor_1());
    local.tag = 7;
    run_1((&mut local as *mut S));
    let mut heap: *mut S = {
        let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
        S::constructor_1(__p);
        __p
    };
    (*heap).tag = 7;
    run_1(heap);
    {
        let __p = heap;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
