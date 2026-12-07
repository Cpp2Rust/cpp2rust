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
    let mut v: UnsafeCxxVector<bool, UnsafeCxxStdAllocator<bool>> = {
        let mut __v: UnsafeCxxVector<bool, UnsafeCxxStdAllocator<bool>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([true]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    assert!(*UnsafeCxxVector::element(
        (&mut v as LvalueRef<UnsafeCxxVector<bool, UnsafeCxxStdAllocator<bool>>>).bind(),
        0_usize
    ));
    let mut r: *mut bool = UnsafeCxxVector::element(
        (&mut v as LvalueRef<UnsafeCxxVector<bool, UnsafeCxxStdAllocator<bool>>>).bind(),
        0_usize,
    );
    let mut copy: *mut bool = r;
    assert!(*copy);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
