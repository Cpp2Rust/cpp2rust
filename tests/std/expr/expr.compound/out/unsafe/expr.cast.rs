#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn set_0(r: *mut i32) {
    (*r) = 7;
}
pub unsafe fn take_1(r: *mut i32) {
    (*r) = 8;
}
pub unsafe fn test_2() {
    let mut v: i32 = 1;
    let cr: *const i32 = &v;
    set_0((cr).cast_mut());
    assert!(((v) == (7)));
    take_1((cr).cast_mut());
    assert!(((v) == (8)));
    let mut vec_: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([1]) })
                .bind::<ParameterObject<UnsafeCxxInitializerList<i32>>>(),),
        );
        __v
    };
    let cvec: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &vec_;
    UnsafeCxxVector::push_back_rvalue(
        ((cvec).cast_mut()).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 2).bind::<RvalueRef<i32>>(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut vec_)
                .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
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
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
