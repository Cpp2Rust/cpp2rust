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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut path: *const libc::c_char =
        (c"cpp2rust_lseek_ftruncate_test.tmp".as_ptr().cast_mut()).cast_const();
    let mut fd: i32 = libc::open(
        path as *const i8,
        (((::libc::O_RDWR) | (::libc::O_CREAT)) | (::libc::O_TRUNC)) as i32,
        (420),
    );
    assert!(((fd) >= (0)));
    assert!(
        ((libc::write(
            (fd),
            (c"hello world".as_ptr().cast_mut() as *const ::libc::c_void),
            (11_usize)
        )) == (11_isize))
    );
    assert!(
        ((libc::lseek((fd), (0 as ::libc::off_t), (::libc::SEEK_END))) == (11 as ::libc::off_t))
    );
    assert!(
        ((libc::lseek((fd), (6 as ::libc::off_t), (::libc::SEEK_SET))) == (6 as ::libc::off_t))
    );
    let mut buf: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    {
        let mut __tmp_0 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[libc::c_char; 16]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    assert!(
        ((libc::read(
            (fd),
            (buf.as_mut_ptr() as *mut ::libc::c_void),
            (::std::mem::size_of::<[libc::c_char; 16]>())
        )) == (5_isize))
    );
    assert!(
        ((libc::strcmp(
            ((buf.as_mut_ptr()).cast_const()),
            ((c"world".as_ptr().cast_mut()).cast_const())
        )) == (0))
    );
    assert!(((libc::ftruncate((fd), (5 as ::libc::off_t))) == (0)));
    assert!(
        ((libc::lseek((fd), (0 as ::libc::off_t), (::libc::SEEK_END))) == (5 as ::libc::off_t))
    );
    assert!(((libc::close((fd))) == (0)));
    assert!(((libc::unlink((path))) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
