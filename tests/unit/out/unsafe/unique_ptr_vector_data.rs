#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn first_0(u: LvalueRef<Const<Option<Box<CxxVector<u8>>>>>) -> *mut u8 {
    let u = (u.as_ptr() as *const Option<Box<CxxVector<u8>>>);
    return CxxVector::data(
        ((*u).as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const CxxVector<u8> as *mut CxxVector<u8>
        }))
        .bind_lvalue(),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Option<Box<CxxVector<u8>>> = Some(Box::from_raw(
        ({
            let __p: *mut CxxVector<u8> = Box::leak(Box::new(<CxxVector<u8>>::zero_init()));
            Constructor::construct((__p), ((3_usize),));
            __p
        }),
    ));
    let _dtor_v = std::mem::DropGuard::new(&raw mut v, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut p: *mut u8 = CxxVector::data(
        ((v).as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const CxxVector<u8> as *mut CxxVector<u8>
        }))
        .bind_lvalue(),
    );
    (*p.offset((2) as isize)) = 1_u8;
    (*first_0(LvalueRef::bind(&v)).offset((0) as isize)) = 5_u8;
    assert!((((*p.offset((0) as isize)) as i32) == (5)));
    assert!((((*first_0(LvalueRef::bind(&v),).offset((2) as isize)) as i32) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
