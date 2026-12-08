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
    object!(v, std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int____, |v| DefaultConstructible::default_constructor(v) );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (temporary!(std_vector_int__std_allocator_int__, |__this| {
            Constructor::constructor(__this, (10_usize,))
        }))
        .bind_rvalue(),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
