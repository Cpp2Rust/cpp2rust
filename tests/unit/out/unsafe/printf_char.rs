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
    let mut c: libc::c_char = (('a' as i32) as libc::c_char);
    let mut n: i32 = 3;
    (unsafe {
        libc::printf(
            (c"%c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c as i32),
        )
    });
    (unsafe {
        libc::printf(
            (c"%d %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (n),
            (c as i32),
        )
    });
    (unsafe {
        libc::printf(
            (c"100%% %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c as i32),
        )
    });
    (unsafe {
        libc::printf(
            (c"%c%c%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c as i32),
            ((c as i32) + (1)),
            (n),
        )
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
