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
    object!(outer, std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int____, |outer| DefaultConstructible::default_constructor(outer) );
    object!(inner, std_vector_int__std_allocator_int__, |inner| {
        DefaultConstructible::default_constructor(inner)
    });
    UnsafeCxxVector::push_back((&mut outer).bind_lvalue(), (&mut inner).bind_lvalue_const());
    let mut sink: *mut UnsafeCxxVector<i32> =
        (&mut *UnsafeCxxVector::back((&mut outer).bind_lvalue()));
    assert!(((UnsafeCxxVector::size(((sink).cast_const()).bind_lvalue_const())) == (0_usize)));
    let mut p: *mut UnsafeCxxVector<UnsafeCxxVector<i32>> =
        (&mut outer as *mut UnsafeCxxVector<UnsafeCxxVector<i32>>);
    sink = (&mut *UnsafeCxxVector::back((p).bind_lvalue()));
    assert!(((UnsafeCxxVector::size(((sink).cast_const()).bind_lvalue_const())) == (0_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
