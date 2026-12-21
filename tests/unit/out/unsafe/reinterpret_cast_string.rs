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
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"ABCD".as_ptr()),
        (0..)
            .take_while(|&i| *(c"ABCD".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut bytes: *const u8 = (((s).as_ptr()) as *const u8);
    assert!((((*bytes.offset((0) as isize)) as i32) == (('A' as libc::c_char) as i32)));
    assert!((((*bytes.offset((1) as isize)) as i32) == (('B' as libc::c_char) as i32)));
    assert!((((*bytes.offset((2) as isize)) as i32) == (('C' as libc::c_char) as i32)));
    assert!((((*bytes.offset((3) as isize)) as i32) == (('D' as libc::c_char) as i32)));
    assert!((((*bytes.offset((4) as isize)) as i32) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
