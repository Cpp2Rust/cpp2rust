#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(a: *const i32) -> *const i32 {
    return a;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, std_vector_int__std_allocator_int__, |v| {
        Constructor::constructor(
            v,
            ((&mut { UnsafeCxxInitializerList::new([1, 2]) }).bind_parameter_object(),),
        )
    });
    let b: *const i32 = foo_0(&(*UnsafeCxxVector::begin((&mut v).bind_lvalue()).iter_deref()));
    UnsafeCxxVector::clear((&mut v).bind_lvalue());
    return (*b);
}
pub unsafe fn __cpp2rust_init_globals() {}
