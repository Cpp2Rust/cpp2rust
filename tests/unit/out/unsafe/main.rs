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
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut argv: *mut *mut libc::c_char) -> i32 {
    let mut s: Vec<libc::c_char> = {
        let mut __tmp_0 = { (*argv.offset((0) as isize)).cast_const() };
        std::slice::from_raw_parts(
            (__tmp_0),
            (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
        )
        .to_vec()
    };
    let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(((argc) == (1)));
    assert!((((s).len() - 1) > (0_usize)));
    assert!((((argc) + ((((s).len() - 1) > (0_usize)) as i32)) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
