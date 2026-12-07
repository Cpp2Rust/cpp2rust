#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn first_0(
    u: *const Option<Box<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>,
) -> *mut u8 {
    return UnsafeCxxVector::data(
        ((*u).as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>
                as *mut UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>
        }) as LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>)
            .bind(),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Option<Box<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>> = Some(Box::from_raw(
        (Box::leak(Box::new({
            let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(&raw mut __v, (3_usize,));
            __v
        })) as *mut UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>),
    ));
    let mut p: *mut u8 = UnsafeCxxVector::data(
        (v.as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>
                as *mut UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>
        }) as LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>)
            .bind(),
    );
    (*p.offset((2) as isize)) = 1_u8;
    (*first_0(&v).offset((0) as isize)) = 5_u8;
    assert!((((*p.offset((0) as isize)) as i32) == (5)));
    assert!((((*first_0(&v,).offset((2) as isize)) as i32) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
