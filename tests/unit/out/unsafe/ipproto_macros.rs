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
    let mut tcp: i32 = libc::IPPROTO_TCP;
    let mut udp: i32 = libc::IPPROTO_UDP;
    let mut ip: i32 = libc::IPPROTO_IP;
    let mut ip6: i32 = libc::IPPROTO_IPV6;
    assert!((((((tcp) + (udp)) + (ip)) + (ip6)) == (64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
