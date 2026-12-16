#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut x: i32 = 1;
    let read_only: *const i32 = &raw const x;
    let unstable: *mut i32 = &raw mut x;
    let read_only_unstable: *const i32 = &raw const x;
    (*unstable) = 2;
    assert!(((*read_only) == (2)));
    assert!(((*read_only_unstable) == (2)));
    assert!(((read_only) == ((&raw mut x as *mut i32).cast_const())));
    assert!(((unstable) == (&raw mut x as *mut i32)));
    assert!(((read_only_unstable) == ((&raw mut x as *mut i32).cast_const())));
}
pub unsafe fn which_1(_a0: *mut i32) -> i32 {
    return 1;
}
pub unsafe fn which_2(_a0: *const i32) -> i32 {
    return 2;
}
pub unsafe fn which_3(_a0: *mut i32) -> i32 {
    return 3;
}
pub unsafe fn which_4(_a0: *const i32) -> i32 {
    return 4;
}
pub unsafe fn test_5() {
    let mut plain: i32 = 0;
    let read_only: i32 = 0;
    let mut unstable: i32 = 0;
    let read_only_unstable: i32 = 0;
    assert!(((which_1(&raw mut plain,)) == (1)));
    assert!(((which_2(&raw const read_only,)) == (2)));
    assert!(((which_3(&raw mut unstable,)) == (3)));
    assert!(((which_4(&raw const read_only_unstable,)) == (4)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
