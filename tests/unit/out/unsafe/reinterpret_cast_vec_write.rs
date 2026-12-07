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
    let mut vec_: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> = {
        let mut __v: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
        (&mut 67305985_u32).bind::<RvalueRef<u32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
        (&mut 134678021_u32).bind::<RvalueRef<u32>>(),
    );
    let mut bytes: *mut u8 = ((UnsafeCxxVector::data(
        (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
    )) as *mut u8);
    assert!((((*bytes.offset((0) as isize)) as i32) == (1)));
    assert!((((*bytes.offset((1) as isize)) as i32) == (2)));
    assert!((((*bytes.offset((2) as isize)) as i32) == (3)));
    assert!((((*bytes.offset((3) as isize)) as i32) == (4)));
    assert!((((*bytes.offset((4) as isize)) as i32) == (5)));
    assert!((((*bytes.offset((7) as isize)) as i32) == (8)));
    (*bytes.offset((4) as isize)) = 255_u8;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut vec_).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
            1_usize
        )) == (134678271_u32))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
