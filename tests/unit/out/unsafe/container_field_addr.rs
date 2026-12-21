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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S {
    pub tag: i32,
    pub v: CxxVector<i32>,
}
impl S {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = (_a0.as_ptr() as *mut S);
        (&raw mut (*self).tag).write((*_a0).tag);
        Constructor::construct((&raw mut (*self).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        (&raw mut (*self).tag).write(0_i32);
        Constructor::construct((&raw mut (*self).v), ());
    }
}
pub unsafe fn add_0(mut v: *mut CxxVector<i32>, mut k: i32) {
    CxxVector::push_back((v).bind_lvalue(), (&mut k).bind_lvalue_const());
}
pub unsafe fn run_1(mut h: *mut S) {
    ({
        let _v: *mut CxxVector<i32> = (&mut (*h).v as *mut CxxVector<i32>);
        let _k: i32 = (*h).tag;
        add_0(_v, _k)
    });
    let mut pv: *mut CxxVector<i32> = (&mut (*h).v as *mut CxxVector<i32>);
    CxxVector::push_back_rvalue(
        (pv).bind_lvalue(),
        (&mut ((CxxVector::size(((pv).cast_const()).bind_lvalue_const())) as i32)).bind_rvalue(),
    );
    assert!(
        ((((CxxVector::size((&mut (*h).v).bind_lvalue_const())) == (2_usize))
            && ((*CxxVector::element((&mut (*h).v).bind_lvalue(), (0_usize))) == (7)))
            && ((*CxxVector::element((&mut (*h).v).bind_lvalue(), (1_usize))) == (1)))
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
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
