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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Holder {
    pub v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        unsafe {
            Holder {
                v: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
pub unsafe fn write_through_0(mut p: *mut i32) {
    (*p) = 42;
}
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
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 10).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 20).bind::<RvalueRef<i32>>(),
    );
    let mut p: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
        (&mut v as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
    let mut a: i32 = (*UnsafeCxxVector::element(
        (p).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        0_usize,
    ));
    (*UnsafeCxxVector::element(
        (p).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        1_usize,
    )) = 30;
    let mut h: Holder = <Holder>::default();
    UnsafeCxxVector::push_back_rvalue(
        (&mut h.v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 40).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut h.v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 50).bind::<RvalueRef<i32>>(),
    );
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    let mut b: i32 = (*UnsafeCxxVector::element(
        (&mut (*hp).v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        0_usize,
    ));
    (*UnsafeCxxVector::element(
        (&mut (*hp).v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        1_usize,
    )) = 60;
    assert!(((a) == (10)));
    assert!(
        ((*UnsafeCxxVector::element(
            (p).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            1_usize
        )) == (30))
    );
    assert!(((b) == (40)));
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut (*hp).v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            1_usize
        )) == (60))
    );
    write_through_0(
        (&mut *UnsafeCxxVector::at(
            (p).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize,
        )),
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (p).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize
        )) == (42))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
