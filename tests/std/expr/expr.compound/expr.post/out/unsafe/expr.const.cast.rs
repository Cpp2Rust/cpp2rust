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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct p4_reference_const_cast_Pair {
    pub x: i32,
}
pub unsafe fn take_0(r: *mut i32) {
    (*r) = 8;
}
pub unsafe fn test_1() {
    let mut v: i32 = 1;
    let cr: *const i32 = &v;
    (*(&raw const (*cr)).cast_mut()) = 2;
    assert!(((v) == (2)));
    take_0((cr).cast_mut());
    assert!(((v) == (8)));
    let mut pair: p4_reference_const_cast_Pair = p4_reference_const_cast_Pair { x: 1 };
    let cpair: *const p4_reference_const_cast_Pair = &pair;
    (*(&raw const (*cpair)).cast_mut()).x = 2;
    assert!(((pair.x) == (2)));
    let mut vec_: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([1]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let cvec: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &vec_;
    UnsafeCxxVector::push_back(
        ((cvec).cast_mut() as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 2).bind(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut vec_ as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) == (2_usize))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
