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
    let mut pw: *mut ::libc::passwd = libc::getpwuid((libc::geteuid()));
    if !(!(pw).is_null()) {
        return 0;
    }
    let mut home: *mut libc::c_char = (*pw).pw_dir;
    let mut d: *mut ::libc::dirent =
        libc::readdir((libc::opendir(((c"/tmp".as_ptr().cast_mut()).cast_const()))));
    let mut dname: *mut libc::c_char = (*d).d_name.as_mut_ptr();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
