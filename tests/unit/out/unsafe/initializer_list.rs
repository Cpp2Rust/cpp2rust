#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(mut bytes: UnsafeCxxInitializerList<i32>) -> usize {
    let mut buf: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = (Box::leak(Box::new({
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (&mut bytes.clone()).bind().as_const_ptr().cast_mut(),
            ),),
        );
        __v
    }))
        as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
    let mut n: usize = UnsafeCxxInitializerList::size(
        (&mut bytes as LvalueRef<Const<UnsafeCxxInitializerList<i32>>>).bind(),
    );
    {
        let __p = buf;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((f_0(UnsafeCxxInitializerList::new([1, 2, 3,]),)) == (3_usize)));
    let mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([4, 5, 6]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (3_usize))
    );
    assert!(
        ((((*UnsafeCxxVector::element(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) + (*UnsafeCxxVector::element(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        ))) + (*UnsafeCxxVector::element(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            2_usize
        ))) == (15))
    );
    let mut l: UnsafeCxxInitializerList<i32> = UnsafeCxxInitializerList::new([7, 8]);
    assert!(
        ((UnsafeCxxInitializerList::size(
            (&mut l as LvalueRef<Const<UnsafeCxxInitializerList<i32>>>).bind()
        )) == (2_usize))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
