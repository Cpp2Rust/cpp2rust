#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut source: (Option<Box<i32>>, i32) =
        (Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))), 2);
    let mut pairs: UnsafeCxxVector<
        (Option<Box<i32>>, i32),
        UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
    > = {
        let mut __v: UnsafeCxxVector<
            (Option<Box<i32>>, i32),
            UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::insert(
        (&mut pairs
            as LvalueRef<
                UnsafeCxxVector<
                    (Option<Box<i32>>, i32),
                    UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
                >,
            >)
            .bind(),
        <UnsafeRandomAccessIterator<(Option<Box<i32>>, i32)>>::from(UnsafeCxxVector::end(
            (&mut pairs
                as LvalueRef<
                    UnsafeCxxVector<
                        (Option<Box<i32>>, i32),
                        UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
                    >,
                >)
                .bind(),
        )),
        (&mut source).bind(),
    );
    assert!(
        ((**UnsafeCxxVector::element(
            (&mut pairs
                as LvalueRef<
                    UnsafeCxxVector<
                        (Option<Box<i32>>, i32),
                        UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
                    >,
                >)
                .bind(),
            0_usize
        )
        .0
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (1))
    );
    assert!(source.0.is_none());
    assert!(((source.1) == (2)));
}
pub unsafe fn test_1() {
    let mut source: (Option<Box<i32>>, i32) =
        (Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))), 2);
    let mut pairs: UnsafeCxxVector<
        (Option<Box<i32>>, i32),
        UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
    > = {
        let mut __v: UnsafeCxxVector<
            (Option<Box<i32>>, i32),
            UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut pairs
            as LvalueRef<
                UnsafeCxxVector<
                    (Option<Box<i32>>, i32),
                    UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
                >,
            >)
            .bind(),
        (&mut source).bind(),
    );
    assert!(
        ((**UnsafeCxxVector::element(
            (&mut pairs
                as LvalueRef<
                    UnsafeCxxVector<
                        (Option<Box<i32>>, i32),
                        UnsafeCxxStdAllocator<(Option<Box<i32>>, i32)>,
                    >,
                >)
                .bind(),
            0_usize
        )
        .0
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (1))
    );
    assert!(source.0.is_none());
    assert!(((source.1) == (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
