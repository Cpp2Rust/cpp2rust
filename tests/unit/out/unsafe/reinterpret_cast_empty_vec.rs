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
    object!(
        v,
        std_vector_unsigned_int__std_allocator_unsigned_int__,
        |v| DefaultConstructible::default_constructor(v)
    );
    let mut bytes: *mut u16 = ((UnsafeCxxVector::data((&mut v).bind_lvalue())) as *mut u16);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
