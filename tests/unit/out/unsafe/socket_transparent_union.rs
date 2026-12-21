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
    let mut fd: i32 = 0;
    let mut ssloc: libc::sockaddr_storage = std::mem::zeroed();
    let mut slen: libc::socklen_t =
        (::std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t);
    assert!(
        ((libc::getsockname(
            (fd),
            ((&mut ssloc as *mut libc::sockaddr_storage) as *mut libc::sockaddr),
            (&mut slen as *mut libc::socklen_t)
        )) == (-1_i32))
    );
    let mut sin: ::libc::sockaddr_in = std::mem::zeroed();
    let mut inlen: libc::socklen_t =
        (::std::mem::size_of::<::libc::sockaddr_in>() as libc::socklen_t);
    assert!(
        ((libc::getsockname(
            (fd),
            ((&mut sin as *mut ::libc::sockaddr_in) as *mut libc::sockaddr),
            (&mut inlen as *mut libc::socklen_t)
        )) == (-1_i32))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
