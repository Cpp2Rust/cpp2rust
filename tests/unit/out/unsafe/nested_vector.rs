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
    let mut v1: UnsafeCxxVector<
        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    > = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([1]) })
                .bind::<ParameterObject<UnsafeCxxInitializerList<i32>>>(),),
        );
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut v1).bind::<LvalueRef<
            UnsafeCxxVector<
                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
            >,
        >>(),
        ((&mut v2 as *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>)
            .cast::<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>())
        .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>(),
    );
    assert!(
        ((*UnsafeCxxVector::at(
            (&mut *UnsafeCxxVector::back((&mut v1).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >>()))
                .bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize
        )) == (1))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
