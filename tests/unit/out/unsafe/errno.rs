#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_errno_0() {
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (0)));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 42;
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (42)));
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    assert!(((saved) == (42)));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
}
pub unsafe fn test_errno_preserved_across_strdup_1() {
    (*libcc2rs::cpp2rust_errno_unsafe()) = 99;
    let mut d: *mut libc::c_char = c_strdup(((c"hello".as_ptr().cast_mut()).cast_const()));
    assert!((!((d).is_null())));
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (99)));
    c_free((d as *mut ::libc::c_void));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
}
pub unsafe fn test_errno_from_fseek_2() {
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut r: i32 = libc::fseek(
        (*((c_stdin_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)),
        (0_i64) as ::libc::c_long,
        (::libc::SEEK_SET),
    );
    assert!(((r) == (-1_i32)));
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ESPIPE)));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_errno_0();
    test_errno_preserved_across_strdup_1();
    test_errno_from_fseek_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
