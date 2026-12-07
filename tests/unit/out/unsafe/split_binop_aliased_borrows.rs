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
    let mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([1, 2]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let mut p: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    let r: *const i32 = &*UnsafeCxxVector::element(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        1_usize,
    );
    (*p.iter_deref()) = (*r);
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (2))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
