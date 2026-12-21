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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct point {
    pub x: i32,
    pub y: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut src: point = point { x: 3, y: 7 };
    let mut buf: [u8; 8] = [0_u8; 8];
    {
        let mut __tmp_0 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_1 = { ((&mut src as *mut point) as *const ::libc::c_void) };
        if (::std::mem::size_of::<[u8; 8]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_1),
                (__tmp_0),
                (::std::mem::size_of::<[u8; 8]>()),
            )
        }
        (__tmp_0)
    };
    let mut dst: point = <point>::default();
    {
        let mut __tmp_2 = { ((&mut dst as *mut point) as *mut ::libc::c_void) };
        let mut __tmp_3 = { (buf.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<point>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_3), (__tmp_2), (::std::mem::size_of::<point>()))
        }
        (__tmp_2)
    };
    assert!(((dst.x) == (3)));
    assert!(((dst.y) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
