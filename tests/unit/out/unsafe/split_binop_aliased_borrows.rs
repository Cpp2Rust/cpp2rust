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
    let mut v: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([1, 2]) }).bind_parameter_object(),),
        );
        __v
    };
    let mut p: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin((&mut v).bind_lvalue());
    let r: *const i32 = &(*UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize));
    (*Indirection::indirection((&mut p).bind_lvalue_const()).as_ptr()) = (*r);
    assert!(((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
