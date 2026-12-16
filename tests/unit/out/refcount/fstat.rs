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
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_fstat_test.tmp")
        .cast_mut()
        .decay();
    let mut fd: i32 = {
        let __mode = match Box::<[VaArg]>::from([(420).into()]).first() {
            Some(__m) => nix::sys::stat::Mode::from_bits_truncate(i32::get(__m) as ::libc::mode_t),
            None => nix::sys::stat::Mode::empty(),
        };
        match path.with_c_bytes(|__path| {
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
        (match FdRegistry::with_fd(fd, |__fd| {
            (Ptr::<i8>::from_string_literal(b"hello").cast_mut().decay())
                .to_any()
                .reinterpret_cast::<u8>()
                .with_slice(5_usize, |__buf| nix::unistd::write(__fd, __buf))
        }) {
            Ok(__n) => __n as isize,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 5_isize)
    );
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    assert!(
        ({
            let mut __tmp_0 = { (st.as_pointer()) };
            match FdRegistry::with_fd(fd, |__fd| nix::sys::stat::fstat(__fd)) {
                Ok(__s) => {
                    __tmp_0.with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    assert!(({ (*st.borrow()).st_size } == (5 as ::libc::off_t)));
    assert!((FdRegistry::close(fd) == 0));
    assert!(
        (match path.with_c_bytes(|__path| nix::unistd::unlink(__path)) {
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
