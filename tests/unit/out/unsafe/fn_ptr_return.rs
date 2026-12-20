#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn inc_0(mut x: i32) -> i32 {
    return ((x) + (1));
}
pub unsafe fn dec_1(mut x: i32) -> i32 {
    return ((x) - (1));
}
pub unsafe fn pick_2(mut choose_inc: i32) -> Option<unsafe fn(i32) -> i32> {
    if (choose_inc != 0) {
        return Some(inc_0 as unsafe fn(i32) -> i32);
    }
    return Some(dec_1 as unsafe fn(i32) -> i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: Option<unsafe fn(i32) -> i32> = pick_2(1);
    assert!((!((f).is_none())));
    assert!(((f) == (Some(inc_0 as unsafe fn(i32) -> i32))));
    assert!((((f).unwrap()(10,)) == (11)));
    let mut g: Option<unsafe fn(i32) -> i32> = pick_2(0);
    assert!(((g) == (Some(dec_1 as unsafe fn(i32) -> i32))));
    assert!((((g).unwrap()(10,)) == (9)));
    assert!(((f) != (g)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
