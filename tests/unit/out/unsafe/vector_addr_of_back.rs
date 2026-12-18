#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(outer, (CxxVector<CxxVector<i32>>), |outer| {
        DefaultConstructible::default_constructor((outer))
    });
    object!(inner, (CxxVector<i32>), |inner| {
        DefaultConstructible::default_constructor((inner))
    });
    CxxVector::push_back((&mut outer).bind_lvalue(), (&mut inner).bind_lvalue_const());
    let mut sink: *mut CxxVector<i32> = ((CxxVector::back((&mut outer).bind_lvalue()).bind_lvalue())
        .as_ptr() as *mut CxxVector<i32>);
    assert!(((CxxVector::size(((sink).cast_const()).bind_lvalue_const())) == (0_usize)));
    let mut p: *mut CxxVector<CxxVector<i32>> = (&mut outer as *mut CxxVector<CxxVector<i32>>);
    sink = ((CxxVector::back((p).bind_lvalue()).bind_lvalue()).as_ptr() as *mut CxxVector<i32>);
    assert!(((CxxVector::size(((sink).cast_const()).bind_lvalue_const())) == (0_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
