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
pub unsafe fn strlen_0(mut s: *const libc::c_char) -> usize {
    let mut begin: *const libc::c_char = s;
    'loop_: while ((*s) != 0) {
        s.prefix_inc();
    }
    return ((((s as usize).wrapping_sub(begin as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let s: [libc::c_char; 7] = [
        ('s' as libc::c_char),
        ('t' as libc::c_char),
        ('r' as libc::c_char),
        ('i' as libc::c_char),
        ('n' as libc::c_char),
        ('g' as libc::c_char),
        ('\0' as libc::c_char),
    ];
    assert!(((strlen_0((&s[(0) as usize] as *const libc::c_char),)) == (6_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
