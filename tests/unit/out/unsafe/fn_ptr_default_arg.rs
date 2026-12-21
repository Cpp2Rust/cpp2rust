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
pub unsafe fn identity_0(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn apply_1(mut x: i32, mut fn_: Option<unsafe fn(i32) -> i32>) -> i32 {
    if !(fn_).is_none() {
        return (fn_).unwrap()(x);
    }
    return x;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((apply_1(5, None,)) == (5)));
    assert!(((apply_1(5, None,)) == (5)));
    assert!(((apply_1(5, Some(identity_0),)) == (5)));
    let mut negate: Option<unsafe fn(i32) -> i32> = Some(|mut x: i32| -> i32 {
        unsafe {
            return -x;
        }
    });
    assert!(((apply_1(5, negate,)) == (-5_i32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
