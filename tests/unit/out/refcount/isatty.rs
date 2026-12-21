#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_isatty_test.tmp");
    let mut fd: i32 = {
        let __mode = match Box::<[VaArg]>::from([(420).into()]).first() {
            Some(__m) => nix::sys::stat::Mode::from_bits_truncate(i32::get(__m) as ::libc::mode_t),
            None => nix::sys::stat::Mode::empty(),
        };
        match (path).with_c_bytes(|__path| {
            nix::fcntl::open(
                __path,
                nix::fcntl::OFlag::from_bits_retain(
                    ((::libc::O_RDWR | ::libc::O_CREAT) | ::libc::O_TRUNC),
                ),
                __mode,
            )
        }) {
            Ok(__ofd) => FdRegistry::register(__ofd),
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    assert!((fd >= 0));
    assert!(
        (match FdRegistry::with_fd((fd), |__fd| nix::unistd::isatty(__fd)) {
            Ok(__tty) => __tty as i32,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                0
            }
        } == 0)
    );
    assert!((FdRegistry::close((fd)) == 0));
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
