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
    let mut fp: *mut ::libc::FILE =
        (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE));
    let mut p: *mut ::libc::c_void = (fp as *mut ::libc::c_void);
    let mut fp2: *mut ::libc::FILE = (p as *mut ::libc::FILE);
    assert!(((fp) == (fp2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
